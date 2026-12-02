#!/usr/bin/env python3
"""Static, read-only target gate, not a Python/native parity oracle.

No exact interpreter version, application imports, dependencies, network, codec
registry lookup or subprocesses are needed. Anchors below are independently
reviewed constants, not values learned from the contract being checked. Changing
the target requires reviewing these anchors too. Progress is a separate input.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import stat
import sys

ROOT = Path(__file__).resolve().parent.parent
TARGET = "ideomancer-native-python-312-v1"
CONTRACT = "docs/python-native-target-312-v1.json"
OBLIGATIONS = "docs/python-native-g4-obligations.json"
CODECS = "src/analysis/python_ruff/codecs312/"
JSON_LIMIT = 128 * 1024
PINS = {
    "aliases.tsv": (43610, 445, 98, "9c7f6617eea816ee0ec104455c667da8fa0799137b5b596475c7671d3d249e43"),
    "tables.tsv": (109480, 70, 1564, "de9d711ea15bbca0cd3ab1af19d591a275946532c3e4ac5d4c3c31bf22296c43"),
}
ASCII_TABLES = """
cp1006 cp1125 cp1250 cp1251 cp1252 cp1253 cp1254 cp1255 cp1256 cp1257 cp1258
cp437 cp720 cp737 cp775 cp850 cp852 cp855 cp856 cp857 cp858 cp860 cp861 cp862
cp863 cp865 cp866 cp869 cp874 hp_roman8 iso8859_1 iso8859_10 iso8859_11
iso8859_13 iso8859_14 iso8859_15 iso8859_16 iso8859_2 iso8859_3 iso8859_4
iso8859_5 iso8859_6 iso8859_7 iso8859_8 iso8859_9 koi8_r koi8_t koi8_u kz1048
mac_arabic mac_croatian mac_cyrillic mac_farsi mac_greek mac_iceland mac_latin2
mac_roman mac_romanian mac_turkish palmos ptcp154 tis_620
""".split()
UNSUPPORTED_TEXT = """
big5 big5hkscs charmap cp037 cp1026 cp1140 cp273 cp424 cp500 cp864 cp875
cp932 cp949 cp950 euc_jis_2004 euc_jisx0213 euc_jp euc_kr gb18030 gb2312 gbk
hz idna iso2022_jp iso2022_jp_1 iso2022_jp_2 iso2022_jp_2004 iso2022_jp_3
iso2022_jp_ext iso2022_kr johab punycode raw_unicode_escape shift_jis
shift_jis_2004 shift_jisx0213 unicode_escape utf_16 utf_16_be utf_16_le
utf_32 utf_32_be utf_32_le utf_7
""".split()
NON_TEXT_KEYS = """
base64 base64_codec base_64 bz2 bz2_codec hex hex_codec quopri quopri_codec
quoted_printable quotedprintable rot13 rot_13 uu uu_codec zip zlib zlib_codec
""".split()
RESOURCES = {
    "capture": dict(files=5000, rawBytesPerFile=1048576,
                    rawBytesPerInvocation=16777216, preparedBytesPerFile=2097152,
                    preparedBytesPerInvocation=33554432),
    "lexer": dict(work=33554432, tokens=200000, depth=256, checkpoints=1024,
                  diagnostics=10000, chargedBytes=33554432),
    "parser": dict(work=200000, depth=256, constructionDepth=256,
                   diagnostics=4096, chargedBytes=33554432),
    "compatibility": dict(chargedBytes=33554432, reportBytes=1048576),
    "context": dict(nodes=200000, depth=256),
    "semantic": dict(nodes=200000, edges=400000, depth=256, workingBytes=33554432),
    "sink": dict(facts=100000, warnings=100000, workingBytes=33554432,
                 outputBytes=33554432),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def exact(actual, expected, location):
    """Compare types too: JSON true and 1.0 must not pass integer anchors."""
    require(type(actual) is type(expected), location + ": wrong type")
    if isinstance(expected, dict):
        require(actual.keys() == expected.keys(), location + ": unknown or missing keys")
        for key in expected:
            exact(actual[key], expected[key], location + "." + key)
    elif isinstance(expected, list):
        require(len(actual) == len(expected), location + ": inventory length mismatch")
        for index, (left, right) in enumerate(zip(actual, expected)):
            exact(left, right, location + "[" + str(index) + "]")
    else:
        require(actual == expected, location + ": reviewed anchor mismatch")


def expected_contract():
    """Normative anchors; do not populate these from a loaded target document."""
    aliases = dict(path=CODECS + "aliases.tsv", sha256=PINS["aliases.tsv"][3],
                   bytes=43610, records=445, recordBytes=98,
                   reference="verbatim content-addressed inventory; all five fields including alias origin are normative")
    tables = dict(path=CODECS + "tables.tsv", sha256=PINS["tables.tsv"][3],
                  bytes=109480, records=70, recordBytes=1564,
                  undefinedScalar="FFFE is a strict decode failure, not a replacement character")
    return {
        "schema": "ideomancer.native-python-target.v1", "targetId": TARGET,
        "lifecycle": dict(contract="ADOPTED", visibility="PRIVATE",
                          g5Authorized=False, g6Authorized=False, publicDefaultSwitchAuthorized=False),
        "reference": {
            "implementation": "CPython", "version": "3.12.11", "unicodeVersion": "15.0.0",
            "mode": "Module", "input": "original captured bytes",
            "operation": "ast.parse(bytes, mode='exec', type_comments=True), then existing src/python_extract.py extractor",
            "compileOrExecute": False, "legacyHelperRequirement": ">=3.12",
            "versionMeaning": "referenceVersion is a compatibility reference, never pythonVersion actual execution metadata",
        },
        "revisions": dict(codecs="cpython-3.12.11-codecs-stream-v2", unicode="ucd-15.0.0-v1",
                          resources="ideomancer-native-python-resources-v1"),
        "domain": {
            "grammar": "FULL Python 3.12 file-reachable grammar and failure behavior within declared encodings and native resources",
            "unsupportedSyntax": [], "malformedPayloadWaivers": [], "unprovedInTarget": "BLOCKS_G4",
            "sourceSpecificSyntaxBlacklist": False,
            "typeComments": "all slots and nonslots, including malformed payloads and competing failures; no 45-exclusion waiver",
            "outsideTarget": "unknown target is typed unsupported before source analysis; unsupported/unknown codec is typed unsupported only after earlier source-initialization failures (NUL/BOM) have been checked; no fallback or fabricated CPython exception",
            "parseFailure": "baseline-only incomplete; exact first actual helper-observable exception class and line, including IndentationError and TabError; not full human error text",
        },
        "codecs": {
            "membership": "immutable-by-value snapshots, not whatever the private resolver currently accepts",
            "aliases": aliases, "tables": tables,
            "supported": {
                "utf8": "default/canonical plus finite snapshot aliases; preserve tokenizer normal_name and source-selection origin precedence",
                "utf8Sig": "not generic UTF-8 equivalence: only after captured-source BOM/history admission on the remaining signature-free buffer; tokenizer canonicalization precedes registry lookup",
                "ascii": "strict ASCII; bytes >=128 fail",
                "latin1": "strict Latin-1; iso8859_1 resolves to latin_1 (L), not an S row",
                "singleByteProperty": "all and only the 62 frozen table canonical names with ASCII-identity flag 1; strict decode with at most three UTF-8 bytes per defined scalar",
                "asciiIdentityTables": list(ASCII_TABLES),
            },
            "unsupportedText": list(UNSUPPORTED_TEXT),
            "unsupportedReasons": {
                "knownText": "UnsupportedText",
                "platform": "PlatformCodec: mbcs/oem and their frozen aliases",
                "unknownOrCustom": "UnknownCodec: absent snapshot membership; no registry hooks",
                "nonText": "18 frozen N keys are source-initialization failure obligations, not admitted text",
                "undefined": "frozen F key undefined always fails; source-initialization failure obligation, not admitted text",
            },
            "normalizer": {
                "revision": "stream-v2", "rawSpellingByteLimit": None,
                "normalizedKeyBytes": 64, "pollEveryRawBytes": 256,
                "algorithm": "ASCII only, reject NUL/non-ASCII; lowercase ASCII alphanumerics, preserve dots, collapse intervening punctuation runs to underscore, discard leading/trailing punctuation; normalized overflow is nonmembership",
                "precedence": "tokenizer normal_name/source origin first; exact normalized snapshot key next; only on miss replace dots with underscores and search alias-origin=1 records only",
                "longSpellings": "stream full raw spelling under source quotas, no raw 64-byte cap; bounded normalized key buffer",
                "unreachableKey": "csHPRoman8 remains unreachable; never lowercase or repair snapshot records",
                "hooksImportsProbesFallback": False,
            },
        },
        "resources": RESOURCES,
        "resourcePolicy": {
            "status": "ADOPTED_REQUIREMENTS_NOT_IMPLEMENTATION_CLAIM",
            "accounting": "separate lexer/parser/compatibility cumulative conservative charges; debit before work/allocation, no rollback refunds; enumerate every counter/debit/poll in G4",
            "fileLocalQuota": "actual native file-local quota => typed quota with stage, baseline-only incomplete; may continue siblings",
            "hardInvocationError": ["capture count", "raw caps", "invocation aggregates", "report capacity", "output capacity", "sink capacity", "internal recoverable allocation failure"],
            "hardErrorDisposition": "typed terminal invocation error; no successful partial result or Evidence; internal allocation handling covers recoverable checked failures only",
            "processFailure": "no recovery guarantee for OS/process termination or unrecoverable allocator abort; never a successful analysis response",
            "cancellation": "native cooperative sticky cancellation; typed terminal invocation error; no published Evidence",
            "notEquivalentToCPython": ["wall time", "RSS", "MemoryError"],
        },
    }


# Fixed category IDs and ownership, not a list of test cases or a grammar count.
# Source paths are relative to the pinned CPython tag, never the host stdlib.
OBLIGATION_ROWS = [
    ("G4-GRAMMAR",
     "all file-reachable productions and alternatives, including lookahead, cuts and invalid rules; no guessed full grammar count",
     "Grammar/python.gram Parser/parser.c Parser/pegen.c",
     "vendor/ruff/crates/ruff_python_parser/src/parser",
     "docs/python-g4-admission-boundaries.md"),
    ("G4-ACTIONS",
     "all fallible tokenizer/parser/action sites and temporal precedence, both parser passes and exceptions before AST construction",
     "Parser/tokenizer.c Parser/pegen.c Parser/pegen.h Parser/action_helpers.c Parser/string_parser.c Python/ast.c",
     "src/analysis/python_ruff/failures.rs src/analysis/python_ruff/byte_facts.rs",
     "docs/python-g4-admission-boundaries.md"),
    ("G4-AST-PROJECTION",
     "reconcile existing 108 Module-domain classes and 147 node-bearing fields with full grammar/action outcomes, spans, scalars, projection and existing extractor outputs; G2/G3 closure is not G4 proof",
     "Parser/Python.asdl Lib/ast.py Python/ast.c",
     "src/analysis/python_ruff/facts.rs src/analysis/python_ruff/expressions.rs src/analysis/python_native/projection.rs src/python_extract.py",
     "docs/python-visitor-contract.json docs/python-visitor-witnesses.json"),
    ("G4-SOURCE-RESOLVER",
     "source initialization success, exact content-addressed codec membership, source BOM/history/cookie precedence, long raw spellings and stream-v2 normalization; no dynamic codec resolution",
     "Parser/tokenizer.c Lib/encodings/__init__.py Lib/encodings/aliases.py Lib/encodings/utf_8_sig.py",
     "src/analysis/python_ruff/source.rs src/analysis/python_ruff/codecs312.rs",
     "docs/python-native-target-312-v1.json src/analysis/python_ruff/codecs312/manifest.json"),
    ("G4-TYPE-COMMENTS",
     "all slots and nonslots, contextual attachment, malformed payloads, deferred ignores and earlier competing actions; the 45 historical exclusions cannot narrow the target",
     "Grammar/python.gram Parser/tokenizer.c Parser/action_helpers.c",
     "src/analysis/python_ruff/type_comments.rs src/analysis/python_ruff/byte_type_comment_failure.rs src/analysis/python_ruff/byte_type_ignore_failure.rs",
     "docs/python-g4-admission-boundaries.md"),
    ("G4-DIAGNOSTICS",
     "first actual helper-observable failure class and line including IndentationError/TabError; mixed grammar/tokenizer/action/decode precedence, not earliest byte offset or full human text",
     "Parser/pegen_errors.c Parser/pegen.c Python/pythonrun.c Objects/exceptions.c",
     "src/analysis/python_ruff/failures.rs src/python_extract.py",
     "docs/python-g4-admission-boundaries.md"),
    ("G4-RESOURCES",
     "bounded Native control/resource batch progress, not whole G4 closure or a complete counter/debit/poll audit: new private Native v1 typed terminal entrypoint with strict separate target/policy identity preserves legacy historical byte-facts-22/text-facts-7; known file-local prepared/compatibility/semantic quotas are baseline-only incomplete and may continue siblings, while aggregate/report/output/sink capacity and sticky cancellation are fatal invocation errors with no successful partial result or Evidence; SourceResource and SinkFailureDetail are observed at the guard; opaque vendor parser ResourceLimit is terminal UnclassifiedNativeBound without a fictitious counter; checked recoverable internal allocation failures are typed, but internal allocations/infallible allocations/OS or allocator aborts are not all caught; independent Native semantic file-working live reservation adapter implemented in facts.rs under private-controls-2: NativeLimits.semantic_working defaults to 32 MiB, stack NativeWorking Cell checks reservations before allocation with semantic ownership separate from the shared sink; actual SemanticWorking debits at Semantic/Context are file-local baseline-only incomplete and may continue siblings; lifetime releases and regions restore live budget, not a cumulative quota; lexer/parser/compatibility cumulative accounting is unchanged; full counter/debit/poll audit still not enumerated; all native counters, debits, polls and adopted typed dispositions still require inventory and closure evidence; no CPython wall-time/RSS/MemoryError equivalence",
     "Parser/pegen.c Parser/tokenizer.c",
     "src/analysis/python_ruff/native_target.rs src/analysis/python_ruff/byte_facts.rs src/analysis/python_ruff/facts.rs src/analysis/python_ruff/expressions.rs src/analysis/python_ruff/metadata.rs src/analysis/python_ruff/source.rs src/analysis/python_facts.rs vendor/ruff/crates/ruff_python_parser/src",
     "docs/python-native-target-312-v1.json docs/python-analysis.md src/analysis/python_ruff/native_target.rs src/analysis/python_ruff/byte_facts.rs src/analysis/python_ruff/facts.rs src/analysis/python_ruff/expressions.rs src/analysis/python_ruff/metadata.rs src/analysis/python_ruff/source.rs src/analysis/python_facts.rs src/analysis/python_ruff/native_control_tests.rs"),
    ("G4-SOURCE-INIT-FAILURES",
     "prior frozen finite F3e initialization failure-policy batch only; no reopening initialization substages or claim of full initialization success/grammar/resource parity",
     "Parser/tokenizer.c Python/pythonrun.c",
     "src/analysis/python_ruff/source.rs src/analysis/python_ruff/byte_facts.rs",
     "docs/python-analysis.md#f3e-initialization-failure-policy-batch-closure"),
]


def expected_obligations():
    rows = []
    for identifier, scope, sources, owners, evidence in OBLIGATION_ROWS:
        frozen = identifier == "G4-SOURCE-INIT-FAILURES"
        status = "CLOSED" if frozen else "IN_PROGRESS" if identifier == "G4-RESOURCES" else "OPEN"
        rows.append(dict(id=identifier, status=status,
                         inventory="FROZEN_F3E" if frozen else "NOT_ENUMERATED",
                         fullCount=None, scope=scope, sources=sources.split(),
                         owners=owners.split(), evidencePaths=evidence.split(),
                         closureEvidence=evidence.split() if frozen else []))
    return dict(schema="ideomancer.native-python-g4-obligations.v1", targetId=TARGET,
                overall="OPEN",
                purpose="progress ledger, not a fixture-defined specification domain or case-coverage percentage",
                regressionControls=dict(count=72, role="REGRESSION_NOT_REQUIREMENTS_INVENTORY",
                                        path="docs/python-g4-admission-boundaries.md"),
                sourceBase="https://github.com/python/cpython/blob/v3.12.11/",
                obligations=rows)


def pairs(items):
    result = {}
    for key, value in items:
        require(key not in result, "duplicate JSON key: " + key)
        result[key] = value
    return result


def reject_number(value):
    raise ValueError("non-integer/nonfinite JSON number: " + value[:32])


def bounded_integer(value):
    require(len(value) <= 10, "overlong JSON integer")
    return int(value)


def decode_json(raw):
    require(type(raw) is bytes and len(raw) <= JSON_LIMIT and b"\0" not in raw,
            "JSON bounded text required")
    # Bound nesting before the stdlib decoder allocates a recursive structure.
    depth, quoted, escaped = 0, False, False
    for byte in raw:
        if quoted:
            if escaped:
                escaped = False
            elif byte == 92:
                escaped = True
            elif byte == 34:
                quoted = False
        elif byte == 34:
            quoted = True
        elif byte in (91, 123):
            depth += 1
            require(depth <= 24, "JSON nesting limit")
        elif byte in (93, 125):
            depth -= 1
    try:
        return json.loads(raw.decode("utf-8"), object_pairs_hook=pairs,
                          parse_constant=reject_number, parse_float=reject_number,
                          parse_int=bounded_integer)
    except (UnicodeError, RecursionError) as error:
        raise ValueError("invalid bounded JSON") from error


def read_bounded(path, limit):
    """Refuse symlinks in every component and special files, including fixtures.

    This is a static checkout check, not a sandbox against concurrent hostile
    renames of parent directories by another process with the same account.
    """
    path = Path(os.path.abspath(path))
    for component in (*reversed(path.parents), path):
        info = component.lstat()
        require(not stat.S_ISLNK(info.st_mode), "symlink refused: " + str(component))
    require(stat.S_ISREG(info.st_mode), "regular file required: " + str(path))
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(descriptor, "rb") as stream:
        info = os.fstat(stream.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_size <= limit,
                "bounded regular file required: " + str(path))
        raw = stream.read(limit + 1)
    require(len(raw) <= limit, "bounded file required: " + str(path))
    return raw


def validate_frozen_data(blobs):
    exact(sorted(blobs), sorted(PINS), "frozen inventory files")
    records = {}
    for name, (size, count, width, digest) in PINS.items():
        raw = blobs[name]
        require(type(raw) is bytes and len(raw) == size, name + ": byte count mismatch")
        require(hashlib.sha256(raw).hexdigest() == digest, name + ": SHA-256 mismatch")
        rows = raw.splitlines(keepends=True)
        require(len(rows) == count and all(len(row) == width and row.endswith(b"\n") for row in rows),
                name + ": record layout mismatch")
        records[name] = [row.decode("ascii").rstrip("\n").split("\t") for row in rows]
    tables = []
    for name, flag, scalars in records["tables.tsv"]:
        name = name.rstrip()
        points = [int(scalars[index:index + 6], 16) for index in range(0, 1536, 6)]
        require(flag in ("0", "1"), "table flag")
        require((flag == "1") == (points[:128] == list(range(128))), "ASCII-identity property")
        if flag == "1":
            require(all(point == 0xFFFE or (point <= 0xFFFF and not 0xD800 <= point <= 0xDFFF)
                        for point in points), "single-byte scalar/expansion property")
            tables.append(name)
    exact(tables, ASCII_TABLES, "62 ASCII-identity canonical names")
    aliases = {}
    for key, canonical, status, index, origin in records["aliases.tsv"]:
        key, canonical = key.rstrip(), canonical.rstrip()
        require(key not in aliases and status in "ULASTNFR" and origin in ("0", "1"),
                "alias status/origin/key")
        aliases[key] = (canonical, status, int(index), origin)
    require(list(aliases) == sorted(aliases), "alias key ordering")
    exact(sorted({row[0] for row in aliases.values() if row[1] == "T"}),
          UNSUPPORTED_TEXT, "44 UnsupportedText canonical modules")
    exact(sorted(key for key, row in aliases.items() if row[1] == "N"),
          NON_TEXT_KEYS, "18 nontext keys")
    exact([key for key, row in aliases.items() if row[1] == "F"], ["undefined"], "undefined key")
    exact(sorted({row[0] for row in aliases.values() if row[1] == "R"}), ["mbcs", "oem"], "platform codecs")
    single = sorted({row[0] for row in aliases.values() if row[1] == "S"})
    exact(single, [name for name in ASCII_TABLES if name != "iso8859_1"], "61 S canonical names")
    exact(aliases["iso8859_1"], ("latin_1", "L", 999, "1"), "Latin-1 alias precedence")
    exact(aliases["csHPRoman8"], ("hp_roman8", "S", 37, "1"), "unreachable verbatim key")
    require("cshproman8" not in aliases, "unreachable alias repaired")
    for canonical, status, index, origin in aliases.values():
        if status == "S":
            require(records["tables.tsv"][index][0].rstrip() == canonical,
                    "single-byte table index")
    return aliases


def validate(contract, obligations, blobs):
    exact(contract, expected_contract(), "contract")
    # Reviewed bounded progress cannot self-certify inventory or closure.
    # New enumerated inventories and closure evidence need a reviewed checker edit.
    require(isinstance(obligations, dict), "obligations object required")
    require(obligations.get("overall") in ("OPEN", "COMPLETE"), "overall status enum")
    rows = obligations.get("obligations")
    require(isinstance(rows, list) and all(isinstance(row, dict) for row in rows),
            "obligation rows required")
    for row in rows:
        require(row.get("status") in ("OPEN", "IN_PROGRESS", "CLOSED"), "obligation status enum")
        require(row.get("inventory") in ("NOT_ENUMERATED", "ENUMERATED", "FROZEN_F3E"),
                "obligation inventory enum")
    require(obligations["overall"] != "COMPLETE" or
            (len(rows) == 8 and all(row["status"] == "CLOSED" for row in rows)),
            "G4 cannot complete with open obligations")
    exact(obligations, expected_obligations(), "obligations")
    validate_frozen_data(blobs)
    opened = sum(row["status"] == "OPEN" for row in rows)
    in_progress = sum(row["status"] == "IN_PROGRESS" for row in rows)
    closed = sum(row["status"] == "CLOSED" for row in rows)
    # openObligations includes both OPEN and IN_PROGRESS unresolved categories.
    unresolved = opened + in_progress
    return dict(targetId=TARGET, contract="ADOPTED",
                implementation="PENDING" if unresolved else "COMPLETE",
                g4="OPEN" if unresolved else "COMPLETE", obligations=len(rows),
                openObligations=unresolved, inProgressObligations=in_progress,
                closedObligations=closed,
                aliasRecords=445, asciiIdentityTables=62, unsupportedTextModules=44,
                validation="STATIC_ONLY_NOT_PARITY")


def check(root=ROOT, contract=None, obligations=None):
    """Optional JSON paths support small unittest fixtures; data paths stay fixed."""
    root = Path(root)
    contract_path = root / (CONTRACT if contract is None else contract)
    obligations_path = root / (OBLIGATIONS if obligations is None else obligations)
    data = {name: read_bounded(root / CODECS / name, pin[0]) for name, pin in PINS.items()}
    return validate(decode_json(read_bounded(contract_path, JSON_LIMIT)),
                    decode_json(read_bounded(obligations_path, JSON_LIMIT)), data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--contract", type=Path)
    parser.add_argument("--obligations", type=Path)
    args = parser.parse_args()
    try:
        result = check(args.root, args.contract, args.obligations)
    except (OSError, ValueError) as error:
        print("native Python target check failed: " + str(error), file=sys.stderr)
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
