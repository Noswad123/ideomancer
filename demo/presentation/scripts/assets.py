"""Bounded OrderDesk presentation capture/check tool; never execute the app.

Default --validate checks retained bytes, references and the reviewed source
closure without subprocesses. --write/--check use ONLY the explicitly supplied
trusted Ideomancer binary and the local deterministic fixture adapter.
"""

import argparse
import ast
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import selectors
import shlex
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time


HERE = Path(__file__).resolve().parent
PRESENTATION = HERE.parent
APP = PRESENTATION / "app" / "orderdesk_demo"
ASSETS = PRESENTATION / "assets"
SOURCES = tuple("orderdesk/" + name + ".py" for name in (
    "__init__", "__main__", "models", "repository", "inventory", "payments",
    "service", "api", "http"))
NAMES = ("baseline.json", "interpreted.json", "evidence.json",
         "catalog.portable.json", "ast.json", "interpretation-packet.json",
         "interpretation-manifest.json", "focus.json", "provenance.json")
TOOLS = ("assets.py", "offline_illustrative_agent.py")
FOCUS = {"orderService": "orderdesk.service.OrderService",
         "orderController": "orderdesk.api.OrderController",
         "repository": "orderdesk.repository.SQLiteOrderRepository"}
MAX_FILE = 2 * 1024 * 1024
MAX_TOTAL = 8 * 1024 * 1024
NORMALIZATION = "orderdesk-presentation-normalization-1"


class CleanupBlocked(RuntimeError):
    """An owned child group could not be confirmed stopped; retain its run."""


class Interrupted(BaseException):
    """A catchable termination request, propagated only after owned cleanup."""

    def __init__(self, signum):
        self.signum = signum
        super().__init__("presentation tooling interrupted")


class _SignalScope:
    def __init__(self):
        self.signum = None
        self.closing = 0

    def __call__(self, signum, frame):
        if self.signum is not None:
            return
        self.signum = signum
        if not self.closing:
            raise Interrupted(signum)

    def check(self):
        if self.signum is not None:
            raise Interrupted(self.signum)


@contextmanager
def _signal_scope():
    scope = _SignalScope()
    previous = {sig: signal.getsignal(sig) for sig in (signal.SIGTERM, signal.SIGINT)}
    try:
        for sig in previous:
            signal.signal(sig, scope)
        yield scope
    finally:
        scope.closing += 1
        for sig, handler in previous.items():
            signal.signal(sig, handler)


@contextmanager
def _cleanup_signals():
    """Defer even the first signal during cleanup; never interrupt teardown."""
    scope = signal.getsignal(signal.SIGTERM)
    if not isinstance(scope, _SignalScope):
        yield
        return
    scope.closing += 1
    try:
        yield
    finally:
        scope.closing -= 1
    # On an existing exception, propagation skips this check. In particular,
    # CleanupBlocked must reach owned_run so its scratch is retained/reported.
    if not scope.closing:
        scope.check()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"),
                      ensure_ascii=True, allow_nan=False).encode()


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, "duplicate JSON key")
        result[key] = value
    return result


def decode(data):
    require(len(data) <= MAX_FILE, "JSON exceeds presentation file bound")
    value = json.loads(data, object_pairs_hook=unique,
                       parse_constant=lambda _: require(False, "nonfinite JSON"))
    pending = [(value, 0)]
    count = 0
    while pending:
        item, depth = pending.pop()
        count += 1
        require(depth <= 64 and count <= 200000, "JSON structure exceeds bound")
        if isinstance(item, dict):
            pending.extend((child, depth + 1) for child in item.values())
        elif isinstance(item, list):
            pending.extend((child, depth + 1) for child in item)
    return value


def safe_path(path):
    """No symlink ancestor, including a caller-supplied cache or binary path."""
    path = Path(os.path.abspath(path))
    for component in reversed((path, *path.parents)):
        if component.exists() or component.is_symlink():
            require(not component.is_symlink(), "symlink path is not permitted")
    return path


def read_bytes(path):
    path = safe_path(path)
    flags = os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW
    with os.fdopen(os.open(path, flags), "rb") as stream:
        require(stat.S_ISREG(os.fstat(stream.fileno()).st_mode), "expected regular file")
        data = stream.read(MAX_FILE + 1)
    require(len(data) <= MAX_FILE, "file exceeds presentation bound")
    return data


def read_json(path):
    return decode(read_bytes(path))


def source_bytes():
    package = safe_path(APP / "orderdesk")
    require(package.is_dir(), "reviewed OrderDesk package is not available yet")
    require({p.name for p in package.iterdir()} ==
            {PurePosixPath(name).name for name in SOURCES},
            "OrderDesk package differs from explicit nine-file source closure")
    result = {name: read_bytes(APP / name) for name in SOURCES}
    require(sum(map(len, result.values())) <= 256 * 1024,
            "demo source exceeds 256 KiB")
    for data in result.values():
        require(b"\0" not in data, "NUL in demo source")
        data.decode("utf-8")
    return result


def records(files):
    return {name: {"sha256": digest(data), "bytes": len(data)}
            for name, data in sorted(files.items())}


def privacy(value):
    """Deny filesystem-path leakage, not HTTP route strings such as /orders."""
    pending = [value]
    while pending:
        item = pending.pop()
        if isinstance(item, dict):
            require("sourceRoot" not in item, "absolute-root field in public asset")
            pending.extend(item.keys())
            pending.extend(item.values())
        elif isinstance(item, list):
            pending.extend(item)
        elif isinstance(item, str):
            require(not re.search(
                r"(?:/(?:Users|home|private|tmp|var|Volumes|opt|mnt|root)/|[A-Za-z]:[\\/]|file://|privatefixtures|-----BEGIN .*PRIVATE KEY|\b(?:sk-[A-Za-z0-9]{20,}|AKIA[A-Z0-9]{16})\b)",
                item), "possible private path or credential in public asset")
            require(str(PRESENTATION) not in item and str(Path.home()) not in item,
                    "local checkout/home path in public asset")


@contextmanager
def owned_run():
    parent = safe_path(Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
                       / "agent-test-runs")
    require(parent.is_dir(), "pre-existing disk-backed agent-test-runs cache parent required")
    require(shutil.disk_usage(parent).free >= 128 * 1024 * 1024,
            "less than 128 MiB free in disk-backed cache")
    # macOS cache must share this disk-backed checkout's device, rather than an
    # arbitrary XDG override on a RAM volume. Linux additionally exposes FS type.
    if sys.platform == "darwin":
        require(parent.stat().st_dev == HERE.stat().st_dev,
                "macOS cache must share the disk-backed checkout device")
    if sys.platform.startswith("linux"):
        mounts = Path("/proc/mounts").read_text().splitlines()
        applicable = [line.split() for line in mounts
                      if len(line.split()) >= 3 and
                      (str(parent) == line.split()[1] or
                       str(parent).startswith(line.split()[1].rstrip("/") + "/"))]
        require(applicable, "cannot verify cache filesystem")
        mount = max(applicable, key=lambda row: len(row[1]))
        require(mount[2] not in {"tmpfs", "ramfs", "devtmpfs"},
                "cache must be disk-backed")
    run = None
    cleanup = True
    try:
        with _cleanup_signals():
            run = Path(tempfile.mkdtemp(prefix="orderdesk-assets-", dir=parent))
        (run / "tmp").mkdir()
        yield run
    except CleanupBlocked:
        cleanup = False
        raise
    finally:
        with _cleanup_signals():
            if run is not None and not cleanup:
                sys.stderr.write("Owned run retained because child shutdown is unverified: " +
                                 str(run) + "; verify owned processes stopped before removing this exact directory.\n")
            elif run is not None:
                try:
                    shutil.rmtree(run)
                except OSError:
                    sys.stderr.write("Owned run cleanup failed; inspect this exact directory: " +
                                     str(run) + "\n")
                    raise


def run_json(binary, args, run, timeout=180):
    """Bound both pipes while reading; terminate only our own process group."""
    env = dict(os.environ)
    for key in tuple(env):
        if key.startswith("IDEOMANCER_") or key in {"PYTHONPATH", "PYTHONHOME"}:
            env.pop(key)
    env.update(TMPDIR=str(run / "tmp"), PYTHONDONTWRITEBYTECODE="1",
               RUSTUP_AUTO_INSTALL="0")
    proc = None
    try:
        # Assign the owned child before a deferred signal can unwind the stack.
        with _cleanup_signals():
            proc = subprocess.Popen([str(binary), *map(str, args)], cwd=run, env=env,
                                    stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                    stderr=subprocess.PIPE, start_new_session=True)
        output = {"stdout": bytearray(), "stderr": bytearray()}
        deadline = time.monotonic() + timeout
        with selectors.DefaultSelector() as selector:
            selector.register(proc.stdout, selectors.EVENT_READ, "stdout")
            selector.register(proc.stderr, selectors.EVENT_READ, "stderr")
            while selector.get_map():
                require(time.monotonic() < deadline, "trusted command timed out")
                for key, _ in selector.select(timeout=0.1):
                    chunk = os.read(key.fileobj.fileno(), 8192)
                    if not chunk:
                        selector.unregister(key.fileobj)
                        continue
                    output[key.data].extend(chunk)
                    cap = MAX_FILE if key.data == "stdout" else 65536
                    require(len(output[key.data]) <= cap, "trusted command output exceeds bound")
        status = proc.wait(timeout=max(0.1, deadline - time.monotonic()))
        require(status == 0, "trusted " + str(args[0]) + " command failed with exit " +
                str(status) + "; no assets published")
        return decode(bytes(output["stdout"]))
    finally:
        # A timed-out controller may have an adapter child. Never leave it running
        # while owned_run removes its request and working directory.
        with _cleanup_signals():
            try:
                for sig in (signal.SIGTERM, signal.SIGKILL) if proc is not None else ():
                    # Reap an exited leader before probing/signalling its group.
                    # Darwin can report EPERM for an otherwise dead zombie group.
                    proc.poll()
                    try:
                        os.killpg(proc.pid, sig)
                    except ProcessLookupError:
                        break
                    except PermissionError:
                        proc.poll()
                        try:
                            os.killpg(proc.pid, 0)
                        except ProcessLookupError:
                            break
                        raise
                    if sig == signal.SIGTERM:
                        time.sleep(0.1)
                if proc is not None:
                    proc.wait(timeout=5)
                    stopped = False
                    for _ in range(30):
                        try:
                            os.killpg(proc.pid, 0)
                        except ProcessLookupError:
                            stopped = True
                            break
                        time.sleep(0.1)
                    if not stopped:
                        raise CleanupBlocked("owned process group shutdown could not be verified")
            except (OSError, subprocess.TimeoutExpired) as error:
                raise CleanupBlocked("owned process group shutdown failed") from error
            finally:
                if proc is not None:
                    proc.stdout.close()
                    proc.stderr.close()


def portable_check(binary, path, run):
    report = run_json(binary, ["explore", path, "--export"], run)
    require(report["complete"] is True and report["viewModelSha256"] ==
            digest(read_bytes(path)), "Rust portable validation did not bind exact file")
    require(report["catalogDirectory"] is None and report["viewReceipt"] is None,
            "expected portable-file export, not managed-directory publication")


def catalog_projection(catalog):
    require(set(catalog) == {"schemaVersion", "sourceRoot", "snapshotId",
                            "extractorVersion", "complete", "items", "warnings"},
            "catalog contract changed; review projection")
    require(catalog["schemaVersion"] == "ideomancer.catalog.v1",
            "unsupported generated catalog schema")
    require(Path(catalog["sourceRoot"]).is_absolute(), "expected actual captured root")
    result = {key: value for key, value in catalog.items() if key != "sourceRoot"}
    return {"schemaVersion": "ideomancer.presentation-catalog.v1",
            "origin": "Generated catalog projection; sourceRoot omitted; not a managed catalog",
            "catalog": result}


def annotations(manifest):
    require(manifest["schemaVersion"] == "ideomancer.interpretation-batches.v1",
            "expected actual controller aggregate manifest")
    result = {"entityOverrides": [], "groupOverrides": [], "uncertainties": []}
    for batch in manifest["batches"]:
        require(batch["status"] == "draft" and batch["manifest"] is not None,
                "interpretation contains unfinished batches")
        for key in result:
            result[key].extend(batch["manifest"][key])
    result["entityOverrides"].sort(key=lambda row: row["entityId"])
    result["groupOverrides"].sort(key=lambda row: row["groupId"])
    result["uncertainties"] = sorted(set(result["uncertainties"]))
    return result


def normalized(files):
    """Comparison projections ONLY. Never write these over actual artifacts."""
    result = {}
    for name, data in files.items():
        if name == "provenance.json":
            continue
        value = decode(data)
        if name in {"baseline.json", "interpreted.json"}:
            value["input"].pop("catalogSha256")
            if name == "interpreted.json":
                value["interpretation"] = annotations(value["interpretation"]["manifest"])
        elif name in {"focus.json", "interpretation-packet.json"}:
            value.pop("baselineSha256")
        elif name == "interpretation-manifest.json":
            value = annotations(value)
        result[name] = digest(encoded(value))
    return result


def focus_and_ast(baseline, sources):
    entities = baseline["bundle"]["entities"]
    selected = {}
    for key, symbol in FOCUS.items():
        matches = [row for row in entities
                   if row["symbol"] == symbol and row["kind"] == "class"]
        require(len(matches) == 1, "curated focus symbol is absent or ambiguous: " + symbol)
        row = matches[0]
        selected[key] = {"entityId": row["id"], "symbol": symbol,
                         "source": row["source"]}
    path = "orderdesk/service.py"
    tree = ast.parse(sources[path].decode("utf-8"), filename=path)
    classes = [node for node in tree.body if isinstance(node, ast.ClassDef)
               and node.name == "OrderService"]
    require(len(classes) == 1, "expected unique OrderService syntax declaration")
    methods = [node for node in classes[0].body
               if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))
               and not node.name.startswith("_")]
    require(methods, "OrderService needs a public method for syntax illustration")
    method = next((node for node in methods if node.name == "place_order"), methods[0])
    count = 0

    def outline(node, depth=0):
        nonlocal count
        count += 1
        require(count <= 2000 and depth <= 32, "AST illustration exceeds bound")
        result = {"kind": type(node).__name__}
        for field in ("lineno", "end_lineno"):
            if hasattr(node, field):
                result[field] = getattr(node, field)
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            result["name"] = node.name
        elif isinstance(node, ast.Name):
            result["name"] = node.id
        elif isinstance(node, ast.Attribute):
            result["name"] = node.attr
        # No literal values, source excerpts, executable objects or native AST claim.
        result["children"] = [outline(child, depth + 1)
                              for child in ast.iter_child_nodes(node)
                              if not isinstance(child, (ast.expr_context, ast.operator,
                                                        ast.unaryop, ast.boolop, ast.cmpop))]
        return result

    syntax = {"schemaVersion": "ideomancer.presentation-ast.v1",
              "parser": "CPython 3.12 ast.parse", "sourcePath": path,
              "symbol": "orderdesk.service.OrderService." + method.name,
              "sourceSha256": digest(sources[path]),
              "scope": "Pruned standard-library static syntax illustration, not native Ruff AST export, CPython parity or runtime proof. Literals and operator/context nodes omitted.",
              "tree": outline(method)}
    focus = {"schemaVersion": "ideomancer.presentation-focus.v1",
             "baselineSha256": digest(encoded(baseline)), "entities": selected,
             "astFunction": {key: syntax[key] for key in ("sourcePath", "symbol")},
             "assetBaseUrl": "/presentation-assets/"}
    return focus, syntax


def references(model, facts):
    """Demo-only grounding cross-check; Rust owns full portable validation."""
    bundle = model["bundle"]
    entities = {row["id"]: row for row in bundle["entities"]}
    require(len(entities) == len(bundle["entities"]), "duplicate entity identity")
    relations = bundle["relationships"] + model["relationshipObservations"]
    relation_ids = {row["id"] for row in relations}
    require(len(relation_ids) == len(relations), "duplicate relationship identity")
    for row in bundle["entities"] + bundle["calls"]:
        require(row["ownerId"] is None or row["ownerId"] in entities,
                "unknown lexical/call owner")
    for row in relations:
        require(row["sourceId"] in entities and
                (row["targetId"] is None or row["targetId"] in entities),
                "unknown relationship endpoint")
    presentation = model["presentation"]
    for row in presentation["entities"]:
        require(row["entityId"] in entities, "unknown presentation entity")
    for row in presentation["members"]:
        require(row["entityId"] in entities and
                0 <= row["memberIndex"] < len(entities[row["entityId"]]["members"]),
                "unknown presentation member")
    for row in presentation["groups"]:
        require(set(row["entityIds"]) <= entities.keys(), "unknown group member")
    navigation = presentation["navigation"]
    node_ids = {row["id"] for row in navigation["nodes"]}
    require(len(node_ids) == len(navigation["nodes"]) and
            navigation["rootId"] in node_ids, "invalid navigation identity")
    for row in navigation["nodes"]:
        require((row["parentId"] is None or row["parentId"] in node_ids) and
                (row["entityId"] is None or row["entityId"] in entities),
                "unknown navigation reference")
    properties = model["propertyTypeEvidence"]
    for row in properties:
        require(row["entityId"] in entities and
                set(row["candidateRelationshipIds"]) <= relation_ids,
                "unknown property owner/candidate")
        index = row["memberIndex"]
        require(index is None or 0 <= index < len(entities[row["entityId"]]["members"]),
                "unknown property member")
    for row in presentation["properties"]:
        require(0 <= row["evidenceIndex"] < len(properties), "unknown property evidence index")
    pending = [model]
    while pending:
        item = pending.pop()
        if isinstance(item, dict):
            if "factId" in item and "path" in item:
                fact = facts.get(item["factId"])
                require(fact is not None and
                        (item["path"], item["line"], item["endLine"]) ==
                        (fact["path"], fact["line"], fact["endLine"]),
                        "citation does not match retained evidence range")
            pending.extend(item.values())
        elif isinstance(item, list):
            pending.extend(item)


def verify(files, sources):
    require(set(files) == set(NAMES), "asset filename closure mismatch")
    require(sum(map(len, files.values())) <= MAX_TOTAL, "asset set exceeds bound")
    docs = {name: decode(data) for name, data in files.items()}
    for value in docs.values():
        privacy(value)
    provenance = docs["provenance.json"]
    require(provenance["schemaVersion"] == "ideomancer.presentation-provenance.v1"
            and provenance["providerInvoked"] is False,
            "invalid provenance/provider boundary")
    require(provenance["sources"] == records(sources), "checked-in demo source drift")
    require(provenance["tools"] == records({name: read_bytes(HERE / name) for name in TOOLS}),
            "trusted presentation tooling drift; regenerate assets")
    require(provenance["artifacts"] == records({name: data for name, data in files.items()
                                              if name != "provenance.json"}),
            "exact retained artifact hashes differ")
    require(provenance["normalization"]["policy"] == NORMALIZATION and
            provenance["normalization"]["sha256"] == normalized(files),
            "normalized comparison hashes differ")
    base, interpreted = docs["baseline.json"], docs["interpreted.json"]
    for model in (base, interpreted):
        require(model["schemaVersion"] == "ideomancer.view-model.v4" and
                model["producerVersion"] == "view-model-4", "not a real v4 contract")
        require(model["bundle"]["complete"] is True, "incomplete demo model")
    require(base["interpretation"] is None, "baseline has been annotated")
    for key in ("input", "bundle", "relationshipObservations", "propertyTypeEvidence"):
        require(base[key] == interpreted[key], "interpretation changed static evidence")
    evidence = docs["evidence.json"]
    require(evidence["schemaVersion"] == "ideomancer.evidence.v2" and
            evidence["complete"] is True and
            evidence["extractorVersion"] == "python-native-ruff-experimental-1" and
            "pythonVersion" not in evidence and
            evidence["language"]["name"] == "python" and
            evidence["language"]["runtime"] == "native" and
            evidence["language"]["parser"] == "ruff" and
            evidence["language"]["parserVersion"] == "0.12.0" and
            evidence["language"]["scanPolicy"] == "python-scope-2-nofollow" and
            bool(evidence["language"]["runtimeVersion"]) and
            re.fullmatch(r"[0-9a-f]{64}", evidence["language"]["parserSha256"]) is not None,
            "not complete native evidence")
    require(base["input"]["evidenceSha256"] == digest(files["evidence.json"])
            and base["input"]["snapshotId"] == evidence["snapshotId"],
            "baseline does not bind retained evidence")
    expected_sources = {name: digest(data) for name, data in sources.items()}
    for inventory in (evidence["files"], base["bundle"]["files"]):
        require(len(inventory) == len(expected_sources) and
                {row["path"]: row["sha256"] for row in inventory} == expected_sources,
                "source inventory/hash disagreement")
    facts = {row["id"]: row for row in evidence["facts"]}
    require(len(facts) == len(evidence["facts"]), "duplicate evidence identity")
    for fact in facts.values():
        require(fact["path"] in sources, "foreign fact source path")
        require(0 <= fact["line"] <= fact["endLine"] <=
                len(sources[fact["path"]].splitlines()) + 1,
                "fact source range outside captured file")
    references(base, facts)
    references(interpreted, facts)
    catalog = docs["catalog.portable.json"]
    require(catalog["schemaVersion"] == "ideomancer.presentation-catalog.v1",
            "catalog projection must not impersonate managed catalog")
    require(catalog["catalog"]["schemaVersion"] == "ideomancer.catalog.v1" and
            catalog["catalog"]["snapshotId"] == evidence["snapshotId"] and
            catalog["catalog"]["extractorVersion"] == evidence["extractorVersion"] and
            catalog["catalog"]["complete"] is True,
            "portable catalog/evidence identity mismatch")
    for item in catalog["catalog"]["items"]:
        require(item["path"] in sources and item["factId"] in facts and
                set(item["evidenceIds"]) <= facts.keys(), "foreign catalog citation")
    manifest = docs["interpretation-manifest.json"]
    require(interpreted["interpretation"]["status"] == "draft" and
            interpreted["interpretation"]["manifest"] == manifest and
            manifest["baselineSha256"] == digest(files["baseline.json"]),
            "actual aggregate draft does not bind baseline")
    flat = annotations(manifest)
    require(flat["entityOverrides"], "fixture produced no curated annotations")
    entity_ids = {row["id"] for row in base["bundle"]["entities"]}
    group_ids = {row["id"] for row in base["presentation"]["groups"]}
    require(len({row["entityId"] for row in flat["entityOverrides"]}) ==
            len(flat["entityOverrides"]), "duplicate fixture annotation")
    for batch in manifest["batches"]:
        require(batch["manifest"]["baselineSha256"] == digest(files["baseline.json"]),
                "batch manifest has foreign baseline")
        for key, identity, allowed in (("entityOverrides", "entityId", entity_ids),
                                       ("groupOverrides", "groupId", group_ids)):
            delivered_key = "entityIds" if key == "entityOverrides" else "groupIds"
            for row in batch["manifest"][key]:
                require(row[identity] in allowed and row[identity] in batch[delivered_key]
                        and row["evidenceIds"] and
                        set(row["evidenceIds"]) <= set(batch["evidenceIds"]),
                        "batch annotation exceeds recorded delivered authority")
    packet = docs["interpretation-packet.json"]
    require(packet["baselineSha256"] == digest(files["baseline.json"]) and
            packet["schemaVersion"] == "ideomancer.interpretation-packet.v2",
            "representative packet baseline mismatch")
    packet_sha = digest(files["interpretation-packet.json"])
    matches = [row for row in manifest["batches"] if row["packetSha256"] == packet_sha]
    require(len(matches) == 1, "representative packet not bound by actual aggregate")
    require(provenance["representativePacket"]["batchId"] == matches[0]["batchId"] and
            provenance["representativePacket"]["totalBatches"] == len(manifest["batches"]),
            "representative packet scope mismatch")
    delivered = set(packet["deliveredEntityIds"])
    citations = {row["factId"] for row in packet["evidence"]}
    require(delivered <= entity_ids and len(delivered) == len(packet["entities"])
            and delivered == {row["entityId"] for row in packet["entities"]},
            "representative packet target mismatch")
    for item in matches[0]["manifest"]["entityOverrides"]:
        require(item["entityId"] in delivered and item["evidenceIds"] and
                set(item["evidenceIds"]) <= citations, "undelivered fixture authority")
    focus, syntax = focus_and_ast(base, sources)
    # The actual baseline bytes, not a re-encoding, are the public integrity root.
    focus["baselineSha256"] = digest(files["baseline.json"])
    require(docs["focus.json"] == focus and docs["ast.json"] == syntax,
            "focus or syntax illustration is stale")
    require(provenance["originalCatalog"]["sha256"] == base["input"]["catalogSha256"]
            and provenance["originalCatalog"]["distributed"] is False,
            "original catalog identity must remain honest")
    return provenance


def capture(binary, run, sources):
    root = run / "orderdesk_demo"
    (root / "orderdesk").mkdir(parents=True)
    for name, data in sources.items():
        (root / name).write_bytes(data)
    report = run_json(binary, ["extract", root, "--python-backend", "native",
                              "--out", run / "catalogs", "--json"], run)
    require(report["complete"] is True, "native extraction incomplete")
    saved = run / "catalogs" / "orderdesk_demo"
    require(Path(report["catalogDirectory"]) == saved, "unexpected extraction destination")
    catalog_bytes = read_bytes(saved / "catalog.json")
    evidence_bytes = read_bytes(saved / "evidence.json")
    receipt = read_json(saved / "receipt.json")
    require(receipt["catalogSha256"] == digest(catalog_bytes) and
            receipt["evidenceSha256"] == digest(evidence_bytes),
            "managed extraction receipt mismatch")
    baseline_path = saved / "views" / "view-model-v4" / "model.json"
    baseline_bytes = read_bytes(baseline_path)
    baseline = decode(baseline_bytes)
    require(baseline["input"]["catalogSha256"] == digest(catalog_bytes),
            "baseline original catalog binding mismatch")
    view_receipt = read_json(baseline_path.parent / "receipt.json")
    require(view_receipt["modelSha256"] == digest(baseline_bytes), "view receipt mismatch")
    portable_check(binary, baseline_path, run)
    # Managed output cannot be inside its input tree. Use a portable exact copy.
    portable = run / "baseline.json"
    portable.write_bytes(baseline_bytes)
    out = run / "interpretation"
    wrapper = run / "offline-agent"
    wrapper.write_text("#!/bin/sh\nexec " + shlex.quote(sys.executable) +
                       " -I -S " + shlex.quote(str(HERE / "offline_illustrative_agent.py")) +
                       ' "$@"\n', encoding="utf-8")
    wrapper.chmod(0o700)
    plan = run_json(binary, ["interpret", portable, "--out", out, "--plan"], run)
    require(plan["success"] is True and plan["complete"] is True and
            plan["status"] == "planned" and 1 <= plan["plannedBatchCount"] <= 4,
            "demo interpretation exceeds four-batch bound")
    interpreted_report = run_json(binary, ["interpret", portable, "--out", out,
                                         "--agent", wrapper, "--model",
                                         "presentation-offline-fixture", "--max-batches", "4",
                                         "--timeout-seconds", "30"], run)
    require(interpreted_report["success"] is True and
            interpreted_report["status"] == "draft" and
            interpreted_report["complete"] is True and
            interpreted_report["coverage"]["sourceComplete"] is True and
            interpreted_report["coverage"]["complete"] is True,
            "offline fixture interpretation unfinished")
    require(read_bytes(out / "baseline.json") == baseline_bytes,
            "controller baseline differs from exact captured model")
    portable_check(binary, out / "view-model.json", run)
    aggregate_bytes = read_bytes(out / "manifest.json")
    aggregate = decode(aggregate_bytes)
    batches = aggregate["batches"]
    require(1 <= len(batches) <= 4, "unexpected aggregate batch count")
    chosen = next((row for row in batches if row["manifest"]["entityOverrides"]), batches[0])
    batch_id = chosen["batchId"]
    require(re.fullmatch(r"[A-Za-z0-9_-]{1,128}", batch_id), "unsafe batch identity")
    packet_bytes = read_bytes(out / "batches" / batch_id / "packet.json")
    focus, syntax = focus_and_ast(baseline, sources)
    focus["baselineSha256"] = digest(baseline_bytes)
    files = {"baseline.json": baseline_bytes,
             "interpreted.json": read_bytes(out / "view-model.json"),
             "evidence.json": evidence_bytes,
             "catalog.portable.json": encoded(catalog_projection(decode(catalog_bytes))),
             "ast.json": encoded(syntax), "focus.json": encoded(focus),
             "interpretation-packet.json": packet_bytes,
             "interpretation-manifest.json": aggregate_bytes}
    provenance = {
        "schemaVersion": "ideomancer.presentation-provenance.v1",
        "providerInvoked": False, "agent": "presentation-offline-fixture",
        "interpretationOrigin": "Actual controller composition using deterministic curated local fixture; not AI inference or runtime verification",
        "sources": records(sources),
        "tools": records({name: read_bytes(HERE / name) for name in TOOLS}),
        "artifacts": records(files),
        "originalCatalog": {"sha256": digest(catalog_bytes), "distributed": False,
                            "reason": "Original generated catalog contains a canonical absolute staging sourceRoot; retained baseline still binds its exact hash"},
        "representativePacket": {"batchId": batch_id, "totalBatches": len(batches),
                                 "scope": "One actual delivered packet; aggregate manifest retains all actual batches"},
        "normalization": {
            "policy": NORMALIZATION, "sha256": normalized(files),
            "catalogRule": "Exact catalog projection omits only sourceRoot and wraps remaining catalog under a demo-specific schema; never a managed catalog or receipt",
            "baselineRule": "Comparison only: omit input.catalogSha256 after portable catalog projections compare equal; retained baseline bytes are unchanged",
            "draftRule": "Comparison only: baseline rule plus replace interpretation envelope with sorted flattened naming overrides and unique uncertainties; request/plan/batch hashes are execution identities, not semantic identities",
            "packetFocusRule": "Comparison only: omit baselineSha256; all other packet/focus data retained",
            "claim": "Normalized comparison hashes, not attested path-independent original artifact bytes or proof of runtime/semantic truth",
        },
    }
    files["provenance.json"] = encoded(provenance)
    verify(files, sources)
    return files


def retained():
    directory = safe_path(ASSETS)
    require(directory.is_dir(), "assets absent; explicitly capture with --write")
    require({path.name for path in directory.iterdir()} == set(NAMES),
            "foreign or missing asset file; refusing implicit publication/repair")
    return {name: read_bytes(directory / name) for name in NAMES}


def publish(files):
    directory = safe_path(ASSETS)
    directory.mkdir(exist_ok=True)
    existing = {path.name for path in directory.iterdir()}
    require(existing in (set(), set(NAMES)), "foreign or partial assets; refusing overwrite")
    for name in existing:
        read_bytes(directory / name)
    # Each replace is atomic; the set is not a transaction. Provenance goes last,
    # so an interrupted publication fails validation rather than appearing valid.
    for name in NAMES:
        with tempfile.NamedTemporaryFile(prefix=".publish-", dir=directory, delete=False) as stream:
            temporary = Path(stream.name)
            try:
                stream.write(files[name])
                stream.flush()
                os.fsync(stream.fileno())
            except BaseException:
                temporary.unlink()
                raise
        try:
            os.replace(temporary, directory / name)
        finally:
            temporary.unlink(missing_ok=True)


def _main(argv, interruption):
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="capture and publish only the nine reviewed asset names")
    mode.add_argument("--check", action="store_true", help="capture in a new root and compare normalized semantics; no asset writes")
    mode.add_argument("--validate", action="store_true", help="default: validate retained assets/source closure")
    parser.add_argument("--binary", type=Path, help="explicit current trusted Ideomancer binary; never built/downloaded")
    args = parser.parse_args(argv)
    try:
        require(sys.version_info[:2] == (3, 12), "trusted CPython 3.12 is required for stable AST illustration")
        sources = source_bytes()
        binary = safe_path(args.binary) if args.binary else None
        if binary:
            require(binary.is_file() and os.access(binary, os.X_OK), "binary is not an executable regular file")
            require(not binary.is_relative_to(APP), "trusted binary must be outside target source")
        require(not (args.write or args.check) or binary is not None,
                "--write/--check requires explicit --binary")
        old = None if args.write else retained()
        if old is not None:
            verify(old, sources)
        if args.write or args.check or binary:
            with owned_run() as run:
                if args.write or args.check:
                    fresh = capture(binary, run, sources)
                    require(source_bytes() == sources, "source changed during capture")
                    if args.check:
                        # Root-dependent model identity is waived ONLY after actual
                        # remaining catalog contents have compared equal.
                        require(decode(old["catalog.portable.json"]) ==
                                decode(fresh["catalog.portable.json"]),
                                "portable catalog semantics changed; no hash waiver")
                        require(normalized(old) == normalized(fresh),
                                "regenerated normalized semantics differ")
                    else:
                        publish(fresh)
                else:
                    portable_check(binary, ASSETS / "baseline.json", run)
                    portable_check(binary, ASSETS / "interpreted.json", run)
        interruption.check()
        print(json.dumps({"status": "passed", "mode": "write" if args.write else "check" if args.check else "validate",
                          "providerInvoked": False, "assetCount": len(NAMES),
                          "cleanup": "owned temporary context exited; no run retained" if binary else "no temporary run created"}, sort_keys=True))
        return 0
    except (OSError, ValueError, KeyError, TypeError, RecursionError, CleanupBlocked,
            SyntaxError, subprocess.SubprocessError) as error:
        # Preserve the initiating signal's exit status even if cleanup also failed.
        interruption.check()
        # Tool failures do not echo raw engine stdout/stderr or absolute run paths.
        detail = "presentation validation/capture failed; no success claimed"
        if isinstance(error, ValueError):
            detail = str(error)
        elif isinstance(error, KeyError) and error.args and isinstance(error.args[0], str):
            # Only known protocol field names are safe to echo. A missing map key
            # may otherwise be an arbitrary private path, symbol or source body.
            if error.args[0] in {
                "schemaVersion", "extractorVersion", "language", "runtime", "parser",
                "parserVersion", "parserSha256", "runtimeVersion", "scanPolicy",
                "line", "endLine", "factId", "entityId", "evidenceIds", "baselineSha256",
                "batches", "manifest", "status", "success", "complete", "coverage",
            }:
                detail = "missing required protocol field: " + error.args[0]
        print(json.dumps({"status": "failed", "error": type(error).__name__,
                          "detail": detail}, sort_keys=True))
        return 1


def main(argv=None):
    try:
        with _signal_scope() as interruption:
            return _main(argv, interruption)
    except Interrupted as error:
        code = 128 + error.signum
        print(json.dumps({"status": "interrupted", "signal": error.signum,
                          "exitCode": code, "providerInvoked": False,
                          "detail": "No success claimed; any retained run or cleanup failure is reported on stderr."}, sort_keys=True))
        return code


if __name__ == "__main__":
    sys.exit(main())
