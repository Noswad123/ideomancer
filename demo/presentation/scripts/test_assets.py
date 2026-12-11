"""Synthetic contract/signal tests; never import or execute the demo app."""

from copy import deepcopy
from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time
import unittest
from unittest.mock import patch

import assets
import offline_illustrative_agent as agent


def request():
    return {
        "protocolVersion": "agent-execution.v1", "requestId": "actual-test-request",
        "model": agent.MODEL,
        "input": {
            "schemaVersion": "ideomancer.interpretation-packet.v2",
            "baselineSha256": "a" * 64,
            "entities": [{"entityId": "service-id", "kind": "class",
                          "symbol": "orderdesk.service.OrderService",
                          "evidenceIds": ["service-proof", "not-delivered"]}],
            "groups": [], "deliveredEntityIds": ["service-id"],
            "deliveredGroupIds": [],
            "evidence": [{"factId": "service-proof", "source": None}],
        },
    }


def aggregate(label="Curated label", identity="b"):
    return {
        "schemaVersion": "ideomancer.interpretation-batches.v1",
        "baselineSha256": identity * 64, "planSha256": identity * 64,
        "batches": [{"status": "draft", "requestSha256": identity * 64,
                     "manifest": {"entityOverrides": [
                         {"entityId": "service-id", "label": label}],
                         "groupOverrides": [], "uncertainties": ["No AI"]}}],
    }


# Trusted synthetic parent/child code only. The real capture, source reader and
# publisher are replaced before main is called; no target application is touched.
SIGNAL_PARENT = r'''
import json
import os
from pathlib import Path
import signal
import sys

sys.path.insert(0, sys.argv[1])
import assets

outer = Path(sys.argv[2])
mode = sys.argv[3]
ready = outer / "child.json"
checked = outer / "cleanup.json"
restored = outer / "restored.json"
child_code = r"""
import json
import os
from pathlib import Path
import sys
import time

ready = Path(sys.argv[1])
temporary = ready.with_suffix(".pending")
temporary.write_text(json.dumps({"pid": os.getpid(), "pgid": os.getpgrp(),
                                 "run": str(Path.cwd())}))
temporary.replace(ready)
if sys.argv[2] != "cleanup-first":
    time.sleep(60)
print("{}")
"""

original_rmtree = assets.shutil.rmtree

def guarded_rmtree(path, *args, **kwargs):
    info = json.loads(ready.read_text())
    assert Path(path) == Path(info["run"])
    assert info["pid"] == info["pgid"]
    try:
        os.killpg(info["pgid"], 0)
    except ProcessLookupError:
        pass
    else:
        raise assets.CleanupBlocked("synthetic child still running before deletion")
    result = {"groupStoppedBeforeDelete": True, "existedBeforeDelete": Path(path).is_dir()}
    # Repeated signals must not break teardown; in cleanup-first mode this is
    # also the first termination request, received while cleanup is active.
    os.kill(os.getpid(), signal.SIGTERM)
    os.kill(os.getpid(), signal.SIGINT)
    original_rmtree(path, *args, **kwargs)
    result["deletedAfterShutdown"] = not Path(path).exists()
    checked.write_text(json.dumps(result))

def synthetic_capture(binary, run, sources):
    try:
        return assets.run_json(sys.executable,
                               ["-I", "-S", "-B", "-c", child_code, ready, mode],
                               run, timeout=60)
    except assets.CleanupBlocked:
        import traceback
        traceback.print_exc()
        raise

assets.source_bytes = lambda: {}
assets.capture = synthetic_capture
assets.publish = lambda files: None
assets.shutil.rmtree = guarded_rmtree
previous = {sig: signal.getsignal(sig) for sig in (signal.SIGTERM, signal.SIGINT)}
code = assets.main(["--write", "--binary", str(Path(sys.executable).resolve())])
restored.write_text(json.dumps({"handlersRestored": all(
    signal.getsignal(sig) == handler for sig, handler in previous.items())}))
sys.exit(code)
'''


@unittest.skipUnless(os.name == "posix", "owned process groups require POSIX")
class InterruptionTests(unittest.TestCase):
    def interruption_case(self, signum, mode="running"):
        with assets.owned_run() as outer:
            env = dict(os.environ, TMPDIR=str(outer / "tmp"), PYTHONDONTWRITEBYTECODE="1")
            parent = subprocess.Popen(
                [sys.executable, "-I", "-S", "-B", "-c", SIGNAL_PARENT,
                 str(assets.HERE), str(outer), mode], cwd=outer, env=env,
                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                stderr=subprocess.PIPE, start_new_session=True)
            ready = outer / "child.json"
            try:
                deadline = time.monotonic() + 10
                while not ready.exists() and parent.poll() is None and time.monotonic() < deadline:
                    time.sleep(0.02)
                self.assertTrue(ready.exists(), "synthetic child did not become ready")
                info = json.loads(ready.read_text())
                self.assertEqual(info["pid"], info["pgid"])
                if mode != "cleanup-first":
                    # Signal only this owned parent PID, never the test runner or
                    # a shared terminal/process group.
                    parent.send_signal(signum)
                stdout, stderr = parent.communicate(timeout=15)
                self.assertLessEqual(len(stdout), assets.MAX_FILE)
                self.assertLessEqual(len(stderr), 65536)
                self.assertEqual(parent.returncode, 128 + signum, stderr.decode())
                report = assets.decode(stdout)
                self.assertEqual(report["status"], "interrupted")
                self.assertEqual(report["signal"], signum)
                self.assertEqual(report["exitCode"], 128 + signum)
                self.assertNotIn(b'"status": "passed"', stdout)
                if Path(info["run"]).exists():
                    sys.stderr.write("Synthetic parent stderr before scratch assertion:\n" +
                                     stderr.decode("utf-8", errors="replace"))
                self.assertFalse(Path(info["run"]).exists())
                with self.assertRaises(ProcessLookupError):
                    os.killpg(info["pgid"], 0)
                self.assertEqual(json.loads((outer / "cleanup.json").read_text()), {
                    "groupStoppedBeforeDelete": True, "existedBeforeDelete": True,
                    "deletedAfterShutdown": True})
                self.assertTrue(json.loads((outer / "restored.json").read_text())["handlersRestored"])
            finally:
                # Test failures still stop/reap only our parent and known child.
                # If shutdown cannot be proved, owned_run retains this exact run.
                forced = False
                try:
                    if parent.poll() is None:
                        parent.send_signal(signal.SIGTERM)
                        try:
                            parent.communicate(timeout=10)
                        except subprocess.TimeoutExpired:
                            forced = True
                            os.killpg(parent.pid, signal.SIGKILL)
                            parent.communicate(timeout=5)
                    if ready.exists():
                        info = json.loads(ready.read_text())
                        if info["pid"] != info["pgid"] or info["pgid"] <= 1:
                            raise assets.CleanupBlocked("invalid synthetic owned child identity")
                        try:
                            os.killpg(info["pgid"], signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                        stopped = False
                        for _ in range(30):
                            try:
                                os.killpg(info["pgid"], 0)
                            except ProcessLookupError:
                                stopped = True
                                break
                            time.sleep(0.1)
                        if not stopped or Path(info["run"]).exists():
                            sys.stderr.write("Synthetic owned child run needs reconciliation: " + info["run"] + "\n")
                            raise assets.CleanupBlocked("synthetic child shutdown/cleanup unverified")
                    if forced:
                        raise assets.CleanupBlocked("synthetic parent required forced shutdown")
                except (OSError, subprocess.SubprocessError) as error:
                    raise assets.CleanupBlocked("synthetic process cleanup failed") from error
                finally:
                    parent.stdout.close()
                    parent.stderr.close()

    def test_sigterm_unwinds_child_then_scratch_and_restores_handlers(self):
        self.interruption_case(signal.SIGTERM)

    def test_sigint_unwinds_child_then_scratch_and_restores_handlers(self):
        self.interruption_case(signal.SIGINT)

    def test_first_sigterm_during_cleanup_is_deferred_and_not_success(self):
        self.interruption_case(signal.SIGTERM, mode="cleanup-first")


class FixtureTests(unittest.TestCase):
    def test_actual_request_identity_and_delivered_citation(self):
        result = agent.response(request())
        self.assertEqual(result["requestId"], "actual-test-request")
        self.assertEqual(result["model"], "presentation-offline-fixture")
        manifest = result["output"]
        self.assertEqual(manifest["baselineSha256"], "a" * 64)
        self.assertEqual(manifest["entityOverrides"][0]["evidenceIds"], ["service-proof"])
        self.assertEqual(manifest["groupOverrides"], [])

    def test_unknown_symbol_is_not_annotated(self):
        value = request()
        value["input"]["entities"][0]["symbol"] = "other.OrderService"
        self.assertEqual(agent.response(value)["output"]["entityOverrides"], [])

    def test_undelivered_target_rejected(self):
        value = request()
        value["input"]["deliveredEntityIds"] = []
        with self.assertRaises(ValueError):
            agent.response(value)

    def test_missing_citation_rejected(self):
        value = request()
        value["input"]["evidence"] = []
        with self.assertRaises(ValueError):
            agent.response(value)

    def test_real_provider_model_rejected(self):
        value = request()
        value["model"] = "not-the-offline-fixture"
        with self.assertRaises(ValueError):
            agent.response(value)

    def test_fixture_is_in_memory_without_file_or_process_access(self):
        with patch("pathlib.Path.open", side_effect=AssertionError("unexpected file access")), \
                patch("subprocess.Popen", side_effect=AssertionError("unexpected execution")):
            self.assertEqual(agent.response(request())["status"], "completed")


class ContractTests(unittest.TestCase):
    def test_duplicate_keys_and_nonfinite_json_rejected(self):
        for data in (b'{"x":1,"x":2}', b'{"x":NaN}', b'{"x":Infinity}'):
            with self.assertRaises(ValueError):
                assets.decode(data)

    def test_json_bound(self):
        with self.assertRaises(ValueError):
            assets.decode(b" " * (assets.MAX_FILE + 1))

    def test_ui_asset_bounds_and_aggregate_rejection(self):
        self.assertEqual(assets.MAX_FILE, 2 * 1024 * 1024)
        self.assertEqual(assets.MAX_TOTAL, 8 * 1024 * 1024)
        with patch.object(assets, "MAX_TOTAL", 4):
            with self.assertRaisesRegex(ValueError, "asset set exceeds bound"):
                assets.verify({name: b"{}" for name in assets.NAMES}, {})

    def test_privacy_permits_routes_not_filesystem_paths(self):
        assets.privacy({"routePath": "/orders/{order_id}", "label": "Order request"})
        for value in ({"sourceRoot": "omitted"}, {"path": "/Users/example/source.py"},
                      {"label": "file:///private/source"}, {"path": "C:\\source.py"},
                      {"description": "privatefixtures/example"}):
            with self.assertRaises(ValueError):
                assets.privacy(value)

    def test_catalog_projection_omits_only_root_and_has_distinct_schema(self):
        original = {"schemaVersion": "ideomancer.catalog.v1", "sourceRoot": "/synthetic/orderdesk_demo",
                    "snapshotId": "snapshot", "extractorVersion": "extractor",
                    "complete": True, "items": [], "warnings": ["experimental"]}
        before = deepcopy(original)
        projected = assets.catalog_projection(original)
        self.assertEqual(original, before)
        expected = {key: value for key, value in original.items() if key != "sourceRoot"}
        self.assertEqual(projected["catalog"], expected)
        self.assertEqual(projected["schemaVersion"], "ideomancer.presentation-catalog.v1")

    def test_projection_rejects_silent_new_catalog_fields(self):
        with self.assertRaises(ValueError):
            assets.catalog_projection({"unexpected": "field"})

    def test_normalization_does_not_modify_original_or_waive_other_identity(self):
        model = {"input": {"catalogSha256": "a" * 64, "evidenceSha256": "b" * 64},
                 "interpretation": None, "bundle": {"projectName": "orderdesk_demo"}}
        before = deepcopy(model)
        first = assets.normalized({"baseline.json": assets.encoded(model)})
        model["input"]["catalogSha256"] = "c" * 64
        self.assertEqual(first, assets.normalized({"baseline.json": assets.encoded(model)}))
        model["input"]["evidenceSha256"] = "d" * 64
        self.assertNotEqual(first, assets.normalized({"baseline.json": assets.encoded(model)}))
        self.assertEqual(before["input"]["catalogSha256"], "a" * 64)

    def test_model_normalization_does_not_mutate_decoded_input(self):
        model = {"input": {"catalogSha256": "a" * 64}, "interpretation": None}
        raw = assets.encoded(model)
        assets.normalized({"baseline.json": raw})
        self.assertEqual(assets.decode(raw), model)

    def test_draft_projection_waives_receipts_not_annotations(self):
        first = assets.normalized({"interpretation-manifest.json": assets.encoded(aggregate())})
        other_root = assets.normalized({"interpretation-manifest.json": assets.encoded(aggregate(identity="c"))})
        changed = assets.normalized({"interpretation-manifest.json": assets.encoded(aggregate(label="Different"))})
        self.assertEqual(first, other_root)
        self.assertNotEqual(first, changed)

    def test_unfinished_draft_is_not_normalized_as_success(self):
        value = aggregate()
        value["batches"][0]["status"] = "pending"
        with self.assertRaises(ValueError):
            assets.annotations(value)

    def test_exact_source_allowlist_and_public_asset_names(self):
        self.assertEqual(len(assets.SOURCES), 9)
        self.assertEqual(len(set(assets.NAMES)), 9)
        self.assertEqual(set(assets.FOCUS.values()), set(agent.RULES))
        self.assertTrue(all(name.startswith("orderdesk/") and name.endswith(".py")
                            for name in assets.SOURCES))

    def test_portable_check_uses_explicit_binary_and_actual_hash(self):
        report = {"complete": True, "viewModelSha256": assets.digest(b"{}"),
                  "catalogDirectory": None, "viewReceipt": None}
        with patch.object(assets, "run_json", return_value=report) as command, \
                patch.object(assets, "read_bytes", return_value=b"{}"):
            assets.portable_check(Path("trusted-binary"), Path("model.json"), Path("owned-run"))
        self.assertEqual(command.call_args.args,
                         (Path("trusted-binary"), ["explore", Path("model.json"), "--export"], Path("owned-run")))
        report["viewModelSha256"] = "0" * 64
        with patch.object(assets, "run_json", return_value=report), \
                patch.object(assets, "read_bytes", return_value=b"{}"):
            with self.assertRaises(ValueError):
                assets.portable_check(Path("trusted-binary"), Path("model.json"), Path("owned-run"))

    def test_citation_grounding_and_foreign_endpoint_rejection(self):
        source = {"factId": "proof", "path": "orderdesk/service.py", "line": 1, "endLine": 2}
        model = {
            "bundle": {"entities": [{"id": "service", "ownerId": None,
                                       "members": [], "source": source}],
                       "calls": [], "relationships": []},
            "relationshipObservations": [], "propertyTypeEvidence": [],
            "presentation": {"entities": [{"entityId": "service"}], "members": [],
                             "groups": [], "properties": [],
                             "navigation": {"rootId": "root", "nodes": [
                                 {"id": "root", "parentId": None, "entityId": None}]}},
        }
        serialized_fact = assets.decode(
            b'{"id":"proof","kind":"class","path":"orderdesk/service.py",'
            b'"line":1,"endLine":2,"symbol":"orderdesk.service.OrderService",'
            b'"value":""}'
        )
        facts = {serialized_fact["id"]: serialized_fact}
        assets.references(model, facts)
        source["line"] = 2
        with self.assertRaises(ValueError):
            assets.references(model, facts)
        source["line"] = 1
        model["relationshipObservations"] = [
            {"id": "relationship", "sourceId": "service", "targetId": "foreign"}]
        with self.assertRaises(ValueError):
            assets.references(model, facts)

    def test_missing_field_diagnostic_allows_only_known_protocol_names(self):
        for key, expected in (
                ("endLine", "missing required protocol field: endLine"),
                ("/Users/private/source body", "presentation validation/capture failed; no success claimed")):
            output = io.StringIO()
            with patch.object(assets.sys, "version_info", (3, 12, 0)), \
                    patch.object(assets, "source_bytes", side_effect=KeyError(key)), \
                    redirect_stdout(output):
                self.assertEqual(assets.main(["--validate"]), 1)
            report = assets.decode(output.getvalue().encode())
            self.assertEqual(report["error"], "KeyError")
            self.assertEqual(report["detail"], expected)


if __name__ == "__main__":
    unittest.main()
