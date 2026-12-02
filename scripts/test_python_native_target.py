#!/usr/bin/env python3
"""Static target tamper tests; no app imports, oracle or copied data fixtures.

Run with -B. Filesystem cases require TMPDIR to name an existing disk-backed
agent run directory. TemporaryDirectory owns and removes only its own children.
Frozen codec data is read once in place; mutations stay in memory.
"""

import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

SCRIPT = Path(__file__).resolve().with_name("check_python_native_target.py")
SPEC = importlib.util.spec_from_file_location("check_python_native_target", SCRIPT)
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


class NativeTargetTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.original_contract = check.decode_json(check.read_bounded(check.ROOT / check.CONTRACT, check.JSON_LIMIT))
        cls.original_obligations = check.decode_json(check.read_bounded(check.ROOT / check.OBLIGATIONS, check.JSON_LIMIT))
        cls.original_data = {
            name: check.read_bounded(check.ROOT / check.CODECS / name, pin[0])
            for name, pin in check.PINS.items()
        }

    def setUp(self):
        self.contract = copy.deepcopy(self.original_contract)
        self.obligations = copy.deepcopy(self.original_obligations)
        self.data = dict(self.original_data)

    def validate(self):
        return check.validate(self.contract, self.obligations, self.data)

    def scratch(self):
        parent = os.environ.get("TMPDIR")
        if not parent:
            self.fail("filesystem tests require TMPDIR in a verified disk-backed agent run directory")
        parent = Path(parent).resolve()
        if any(forbidden in (parent, *parent.parents)
               for forbidden in (Path("/tmp"), Path("/private/tmp"), Path("/dev/shm"))):
            self.fail("TMPDIR must not be /tmp or /dev/shm")
        self.assertTrue(parent.is_dir(), "TMPDIR parent must already exist")
        return tempfile.TemporaryDirectory(prefix="native-target-", dir=parent)

    def test_adopted_pending_static_baseline(self):
        summary = self.validate()
        self.assertEqual(summary["g4"], "OPEN")
        self.assertEqual(summary["implementation"], "PENDING")
        self.assertEqual(summary["obligations"], 8)
        self.assertEqual(summary["openObligations"], 7)
        self.assertEqual(summary["inProgressObligations"], 1)
        self.assertEqual(summary["closedObligations"], 1)
        statuses = [row["status"] for row in self.obligations["obligations"]]
        self.assertEqual(statuses.count("OPEN"), 6)
        self.assertEqual(statuses.count("IN_PROGRESS"), 1)
        self.assertEqual(statuses.count("CLOSED"), 1)
        self.assertEqual(summary["validation"], "STATIC_ONLY_NOT_PARITY")
        self.assertEqual(check.check(), summary)

    def test_reference_not_legacy_or_execution_version(self):
        for key, value in (("version", "3.12.12"), ("unicodeVersion", "16.0.0"),
                           ("mode", "Expression"), ("legacyHelperRequirement", "==3.12.11"),
                           ("compileOrExecute", True), ("operation", "ast.parse(text)")):
            with self.subTest(key=key):
                self.contract = copy.deepcopy(self.original_contract)
                self.contract["reference"][key] = value
                with self.assertRaises(ValueError):
                    self.validate()
        self.contract = copy.deepcopy(self.original_contract)
        self.contract["reference"]["pythonVersion"] = "3.12.11"
        with self.assertRaisesRegex(ValueError, "unknown or missing keys"):
            self.validate()

    def test_no_syntax_exclusions_or_unproved_unsupported(self):
        for key, value in (("unsupportedSyntax", ["match"]),
                           ("unprovedInTarget", "UNSUPPORTED"),
                           ("sourceSpecificSyntaxBlacklist", True),
                           ("outsideTarget", "all unknown codecs are unsupported before NUL/BOM checks")):
            self.contract = copy.deepcopy(self.original_contract)
            self.contract["domain"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_no_malformed_type_comment_waiver(self):
        for key, value in (("malformedPayloadWaivers", ["45 historical exclusions"]),
                           ("typeComments", "valid UTF-8 payloads only"),
                           ("parseFailure", "SyntaxError only; earliest byte")):
            self.contract = copy.deepcopy(self.original_contract)
            self.contract["domain"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_every_resource_ceiling_is_independent_and_exact(self):
        for stage, counters in check.RESOURCES.items():
            for counter, limit in counters.items():
                for value in (limit - 1, limit + 1, True, float(limit)):
                    self.contract = copy.deepcopy(self.original_contract)
                    self.contract["resources"][stage][counter] = value
                    with self.subTest(stage=stage, counter=counter, value=value), self.assertRaises(ValueError):
                        self.validate()

    def test_private_pending_lifecycle_no_switch(self):
        self.assertNotIn("implementation", self.contract["lifecycle"])
        self.assertNotIn("implementationGap", self.contract["resourcePolicy"])
        self.assertEqual(self.validate()["implementation"], "PENDING")
        for key, value in (("contract", "IMPLEMENTED"), ("implementation", "COMPLETE"),
                           ("visibility", "PUBLIC"),
                           ("g5Authorized", True), ("g6Authorized", True),
                           ("publicDefaultSwitchAuthorized", True)):
            self.contract = copy.deepcopy(self.original_contract)
            self.contract["lifecycle"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_explicit_codec_membership_cannot_shrink_or_expand(self):
        for names in (check.ASCII_TABLES[:-1], check.ASCII_TABLES + ["cp037"],
                      ["latin_1" if name == "iso8859_1" else name for name in check.ASCII_TABLES]):
            self.contract["codecs"]["supported"]["asciiIdentityTables"] = names
            with self.subTest(names=names), self.assertRaises(ValueError):
                self.validate()
        self.contract = copy.deepcopy(self.original_contract)
        self.contract["codecs"]["unsupportedText"].remove("charmap")
        with self.assertRaises(ValueError):
            self.validate()

    def test_content_address_pins_and_fixed_paths(self):
        for section in ("aliases", "tables"):
            for key, value in (("sha256", "0" * 64), ("path", "../../other.tsv"),
                               ("records", 1), ("bytes", 1), ("recordBytes", 1)):
                self.contract = copy.deepcopy(self.original_contract)
                self.contract["codecs"][section][key] = value
                with self.subTest(section=section, key=key), self.assertRaises(ValueError):
                    self.validate()

    def test_utf8_sig_source_preconditions_and_alias_only_precedence(self):
        self.contract["codecs"]["supported"]["utf8Sig"] = "always identical to UTF-8"
        with self.assertRaises(ValueError):
            self.validate()
        for key, value in (("precedence", "dot fallback searches module names too"),
                           ("unreachableKey", "repair csHPRoman8 to cshproman8"),
                           ("hooksImportsProbesFallback", True)):
            self.contract = copy.deepcopy(self.original_contract)
            self.contract["codecs"]["normalizer"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_stream_normalizer_long_raw_spelling_not_64_byte_cap(self):
        for key, value in (("rawSpellingByteLimit", 64), ("normalizedKeyBytes", 65),
                           ("pollEveryRawBytes", 257), ("revision", "v1"),
                           ("longSpellings", "reject raw spellings over 64 bytes")):
            self.contract = copy.deepcopy(self.original_contract)
            self.contract["codecs"]["normalizer"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_resource_dispositions_not_legacy_implementation_claim(self):
        for key, value in (("status", "IMPLEMENTED"), ("fileLocalQuota", "ResourceLimit"),
                           ("hardInvocationError", []), ("hardErrorDisposition", "partial success"),
                           ("cancellation", "publish partial Evidence"),
                           ("processFailure", "OS OOM always returns typed MemoryError"),
                           ("implementationGap", "CLOSED"),
                           ("notEquivalentToCPython", [])):
            self.contract = copy.deepcopy(self.original_contract)
            self.contract["resourcePolicy"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_unknown_keys_rejected_at_every_object_level(self):
        def objects(value):
            if isinstance(value, dict):
                yield value
                for child in value.values():
                    yield from objects(child)
            elif isinstance(value, list):
                for child in value:
                    yield from objects(child)
        for document in (self.contract, self.obligations):
            for obj in list(objects(document)):
                obj["unknownPolicyFallback"] = True
                with self.assertRaises(ValueError):
                    self.validate()
                del obj["unknownPolicyFallback"]

    def test_duplicate_nonfinite_and_malformed_json(self):
        for raw in (b'{"x":1,"x":2}', b'{"x":{"y":1,"y":2}}',
                    b'{"x":NaN}', b'{"x":Infinity}', b'{"x":-Infinity}',
                    b'{"x":1e9999}', b'{"x":1.0}', b'{"x":12345678901}',
                    b'{} trailing', b'"\xff"', b'{}\0'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                check.decode_json(raw)

    def test_missing_duplicate_or_unknown_obligation(self):
        for change in ("missing", "duplicate", "unknown"):
            self.obligations = copy.deepcopy(self.original_obligations)
            rows = self.obligations["obligations"]
            if change == "missing":
                rows.pop(0)
            elif change == "duplicate":
                rows[0] = copy.deepcopy(rows[1])
            else:
                rows[0]["id"] = "G4-GUESSED"
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.validate()

    def test_status_enums_and_no_guessed_grammar_count(self):
        for key, value in (("status", "WAIVED"), ("inventory", "CASES_ARE_DOMAIN"),
                           ("fullCount", 999), ("scope", "only existing controls")):
            self.obligations = copy.deepcopy(self.original_obligations)
            self.obligations["obligations"][0][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_open_g4_cannot_falsely_close(self):
        self.obligations["overall"] = "COMPLETE"
        with self.assertRaisesRegex(ValueError, "cannot complete"):
            self.validate()
        for row in self.obligations["obligations"]:
            row["status"] = "CLOSED"
        with self.assertRaises(ValueError):
            self.validate()
        self.obligations = copy.deepcopy(self.original_obligations)
        self.obligations["regressionControls"]["role"] = "COMPLETE_REQUIREMENTS"
        with self.assertRaises(ValueError):
            self.validate()

    def test_in_progress_blocks_completion_and_is_resource_specific(self):
        self.obligations["overall"] = "COMPLETE"
        for row in self.obligations["obligations"]:
            if row["id"] != "G4-RESOURCES":
                row["status"] = "CLOSED"
        with self.assertRaisesRegex(ValueError, "cannot complete"):
            self.validate()
        for index, original in enumerate(self.original_obligations["obligations"]):
            self.obligations = copy.deepcopy(self.original_obligations)
            self.obligations["obligations"][index]["status"] = (
                "OPEN" if original["id"] == "G4-RESOURCES" else "IN_PROGRESS"
            )
            with self.subTest(identifier=original["id"]), self.assertRaises(ValueError):
                self.validate()

    def test_resource_progress_is_not_counter_audit_or_closure(self):
        resource = next(row for row in self.obligations["obligations"]
                        if row["id"] == "G4-RESOURCES")
        self.assertEqual(resource["inventory"], "NOT_ENUMERATED")
        self.assertIsNone(resource["fullCount"])
        self.assertEqual(resource["closureEvidence"], [])
        for changes in (
            {"status": "CLOSED"},
            {"scope": "complete counter/debit/poll audit; semantic file-working counter CLOSED"},
            {"inventory": "ENUMERATED", "fullCount": 1},
            {"closureEvidence": ["src/analysis/python_ruff/facts.rs"]},
            {"status": "CLOSED", "inventory": "ENUMERATED", "fullCount": 1,
             "closureEvidence": ["src/analysis/python_ruff/native_control_tests.rs"]},
        ):
            self.obligations = copy.deepcopy(self.original_obligations)
            row = next(row for row in self.obligations["obligations"]
                       if row["id"] == "G4-RESOURCES")
            row.update(changes)
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                self.validate()

    def test_semantic_adapter_progress_cannot_rewrite_accounting_or_audit(self):
        for before, after in (
            ("Semantic working is independently live-reserved.",
             "Semantic working is cumulatively charged to the shared sink."),
            ("Actual file-local quota debits preserve module baselines and may continue siblings",
             "Actual file-local quota debits discard sibling results"),
            ("Full guard/allocation/poll/construction coverage is not enumerated",
             "Full guard/allocation/poll/construction coverage is complete"),
        ):
            self.obligations = copy.deepcopy(self.original_obligations)
            row = next(row for row in self.obligations["obligations"]
                       if row["id"] == "G4-RESOURCES")
            self.assertIn(before, row["scope"])
            row["scope"] = row["scope"].replace(before, after)
            with self.subTest(before=before), self.assertRaisesRegex(ValueError, r"\.scope:"):
                self.validate()

    def test_semantic_adapter_source_evidence_cannot_be_replaced_by_metadata(self):
        # Pin source references, not source behavior: this gate is static only.
        for name in ("facts.rs", "expressions.rs", "metadata.rs"):
            self.obligations = copy.deepcopy(self.original_obligations)
            row = next(row for row in self.obligations["obligations"]
                       if row["id"] == "G4-RESOURCES")
            path = "src/analysis/python_ruff/" + name
            self.assertIn(path, row["evidencePaths"])
            row["evidencePaths"][row["evidencePaths"].index(path)] = check.CONTRACT
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, r"\.evidencePaths\["):
                self.validate()

    def test_progress_mutations_leave_normative_profile_unchanged(self):
        path = check.ROOT / check.CONTRACT
        before = check.read_bounded(path, check.JSON_LIMIT)
        digest = hashlib.sha256(before).digest()
        normative_anchors = copy.deepcopy(check.expected_contract())
        self.validate()
        for status in ("OPEN", "CLOSED"):
            self.obligations = copy.deepcopy(self.original_obligations)
            row = next(row for row in self.obligations["obligations"]
                       if row["id"] == "G4-RESOURCES")
            row["status"] = status
            with self.subTest(status=status), self.assertRaises(ValueError):
                self.validate()
            self.assertEqual(self.contract, self.original_contract)
            self.assertEqual(check.expected_contract(), normative_anchors)
            self.assertEqual(hashlib.sha256(check.read_bounded(path, check.JSON_LIMIT)).digest(), digest)

    def test_data_hash_status_origin_and_inventory_tampering(self):
        aliases = check.validate_frozen_data(self.data)
        self.assertEqual(aliases["iso8859_1"][1], "L")
        self.assertEqual(len({row[0] for row in aliases.values() if row[1] == "S"}), 61)
        for old, new in ((b"\tT\t", b"\tS\t"), (b"\t1\n", b"\t0\n"),
                         (b"csHPRoman8", b"cshproman8")):
            self.data = dict(self.original_data)
            self.data["aliases.tsv"] = self.data["aliases.tsv"].replace(old, new, 1)
            with self.subTest(old=old), self.assertRaisesRegex(ValueError, "SHA-256"):
                self.validate()
        self.data = dict(self.original_data)
        self.data["tables.tsv"] = self.data["tables.tsv"].replace(b"\t1\t", b"\t0\t", 1)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            self.validate()
        self.data = dict(self.original_data, extra=b"")
        with self.assertRaises(ValueError):
            self.validate()

    def test_symlink_file_and_parent_refusal(self):
        with self.scratch() as directory:
            directory = Path(directory)
            regular = directory / "regular.json"
            regular.write_bytes(b"{}")
            link = directory / "link.json"
            link.symlink_to(regular)
            with self.assertRaisesRegex(ValueError, "symlink refused"):
                check.read_bounded(link, check.JSON_LIMIT)
            parent = directory / "linked-parent"
            parent.symlink_to(directory, target_is_directory=True)
            with self.assertRaisesRegex(ValueError, "symlink refused"):
                check.read_bounded(parent / "regular.json", check.JSON_LIMIT)
            with self.assertRaisesRegex(ValueError, "regular file"):
                check.read_bounded(directory, check.JSON_LIMIT)

    def test_overlong_file_and_nesting_refused_before_decode(self):
        with self.scratch() as directory:
            path = Path(directory) / "overlong.json"
            path.write_bytes(b" " * (check.JSON_LIMIT + 1))
            with mock.patch.object(check.json, "loads", side_effect=AssertionError("must not decode")):
                with self.assertRaisesRegex(ValueError, "bounded"):
                    check.read_bounded(path, check.JSON_LIMIT)
                with self.assertRaisesRegex(ValueError, "bounded"):
                    check.decode_json(b" " * (check.JSON_LIMIT + 1))
                with self.assertRaisesRegex(ValueError, "nesting"):
                    check.decode_json(b"[" * 25 + b"]" * 25)

    def test_optional_json_fixture_paths_without_copying_frozen_data(self):
        with self.scratch() as directory:
            contract = Path(directory) / "target.json"
            obligations = Path(directory) / "obligations.json"
            contract.write_text(json.dumps(self.contract), encoding="utf-8")
            obligations.write_text(json.dumps(self.obligations), encoding="utf-8")
            self.assertEqual(check.check(contract=contract, obligations=obligations), self.validate())
            self.contract["targetId"] = "different-target"
            contract.write_text(json.dumps(self.contract), encoding="utf-8")
            with self.assertRaises(ValueError):
                check.check(contract=contract, obligations=obligations)


if __name__ == "__main__":
    unittest.main()
