"""Bounded integrity tests; TemporaryDirectory honors the caller's TMPDIR."""

import copy
from contextlib import ExitStack
import difflib
import json
import os
from pathlib import Path
import re
import tempfile
import unittest
from unittest.mock import patch

import check_ruff_vendor as checker


VENDOR = Path(__file__).resolve().parents[1] / "vendor" / "ruff"


def schema_fourteen_fixture(test):
    """Synthetic patch-14 outputs under schema 23; older trust anchors stay frozen."""
    value = json.loads((VENDOR / "provenance.json").read_bytes())
    value["schema_version"] = 23
    value["resource_origin_experiment"] = {}
    for name in checker.RESOURCE_FILES:
        data = f"synthetic resource origin {name}\n".encode()
        value["files"][name] = {"bytes": len(data), "sha256": checker.digest(data)}
        value["resource_origin_experiment"][name] = {
            "original_bytes": checker.RESOURCE_PREDECESSORS[name]["bytes"],
            "original_sha256": checker.RESOURCE_PREDECESSORS[name]["sha256"],
            "patched_sha256": checker.digest(data),
        }
    for name in (checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE):
        value["local_sources"][name].update(value["files"][name])
    value["files"][checker.RESOURCE_PATCH] = {"bytes": 10, "sha256": checker.digest(b"synthetic\n")}
    predecessors = copy.deepcopy(checker.BARRY_PREDECESSORS)
    outputs = dict(checker.BARRY_OUTPUT_SHA256)
    name = checker.BARRY_FILES[0]
    predecessors[name] = value["files"][name]
    outputs[name] = value["files"][name]["sha256"]
    value["barry_compatibility_experiment"][name] = {
        "original_bytes": predecessors[name]["bytes"],
        "original_sha256": predecessors[name]["sha256"],
        "patched_sha256": outputs[name],
    }
    predecessors22 = copy.deepcopy(checker.NATIVE_PARSER_REUSE_PREDECESSORS)
    outputs22 = copy.deepcopy(checker.NATIVE_PARSER_REUSE_OUTPUTS)
    for name in set(checker.RESOURCE_FILES) & set(checker.NATIVE_PARSER_REUSE_FILES):
        predecessors22[name] = outputs22[name] = value["files"][name]
        value["native_parser_reuse_experiment"][name] = {
            "original_bytes": predecessors22[name]["bytes"],
            "original_sha256": predecessors22[name]["sha256"],
            "patched_sha256": outputs22[name]["sha256"],
        }
    predecessors23 = copy.deepcopy(checker.PRACTICAL_CONSTRUCTION_PREDECESSORS)
    outputs23 = copy.deepcopy(checker.PRACTICAL_CONSTRUCTION_OUTPUTS)
    for name in set(checker.RESOURCE_FILES) & set(checker.PRACTICAL_CONSTRUCTION_FILES):
        predecessors23[name] = outputs23[name] = value["files"][name]
        value["practical_construction_experiment"][name] = {
            "original_bytes": predecessors23[name]["bytes"],
            "original_sha256": predecessors23[name]["sha256"],
            "patched_sha256": outputs23[name]["sha256"],
        }
    raw = json.dumps(value).encode()
    patcher = patch.multiple(checker, PROVENANCE_SHA256=checker.digest(raw),
                             PRACTICAL_CONSTRUCTION_PREDECESSORS=predecessors23,
                             PRACTICAL_CONSTRUCTION_OUTPUTS=outputs23,
                             NATIVE_PARSER_REUSE_PREDECESSORS=predecessors22,
                             NATIVE_PARSER_REUSE_OUTPUTS=outputs22,
                             BARRY_PREDECESSORS=predecessors, BARRY_OUTPUT_SHA256=outputs,
                             RESOURCE_PATCH_SHA256=value["files"][checker.RESOURCE_PATCH]["sha256"],
                             RESOURCE_BYTE_SOURCE_SHA256=value["files"][checker.BYTE_SOURCE]["sha256"],
                             RESOURCE_PARSER_SOURCE_SHA256=value["files"][checker.BYTE_PARSER_SOURCE]["sha256"])
    test.addCleanup(patcher.stop)
    patcher.start()
    return raw, value


def restored_schema_twenty_two_provenance(value):
    """Reconstruct exact dirty schema 22, including its original README record."""
    previous = copy.deepcopy(value)
    del previous["practical_construction_experiment"]
    del previous["files"][checker.PRACTICAL_CONSTRUCTION_PATCH]
    previous["schema_version"] = 22
    previous["files"].update(copy.deepcopy(checker.PRACTICAL_CONSTRUCTION_PREDECESSORS))
    previous["files"]["README.md"] = dict(checker.SCHEMA_22_README)
    for name in previous["local_sources"]:
        previous["local_sources"][name].update(previous["files"][name])
    return previous


def restored_schema_twenty_one_provenance(value):
    """Reconstruct exact committed schema 21 before all historical reconstructions."""
    previous = restored_schema_twenty_two_provenance(value)
    del previous["native_parser_reuse_experiment"]
    del previous["files"][checker.NATIVE_PARSER_REUSE_PATCH]
    previous["schema_version"] = 21
    previous["files"].update(copy.deepcopy(checker.NATIVE_PARSER_REUSE_PREDECESSORS))
    previous["files"]["README.md"] = dict(checker.SCHEMA_21_README)
    for name in previous["local_sources"]:
        previous["local_sources"][name].update(previous["files"][name])
    return previous


def restored_schema_twenty_provenance(value):
    """Reconstruct the frozen schema-20 sidecar without using Git HEAD."""
    previous = restored_schema_twenty_one_provenance(value)
    del previous["nested_star_expression_compatibility_experiment"]
    del previous["files"][checker.NESTED_STAR_EXPRESSION_PATCH]
    previous["schema_version"] = 20
    previous["files"][checker.NESTED_STAR_EXPRESSION_SOURCE] = dict(checker.NESTED_STAR_EXPRESSION_PREDECESSOR)
    previous["files"]["README.md"] = {
        "bytes": 36881, "sha256": "7f607468f1885eb4ef67691f0224283056747160a772faa4df4ca5375e13c989"}
    return previous


def restored_schema_nineteen_provenance(value):
    """Reconstruct the exact dirty schema-19 sidecar, independently of Git."""
    previous = restored_schema_twenty_provenance(value)
    del previous["grouping_precedence_compatibility_experiment"]
    del previous["files"][checker.GROUPING_PRECEDENCE_PATCH]
    previous["schema_version"] = 19
    previous["files"][checker.GROUPING_PRECEDENCE_SOURCE] = dict(checker.GROUPING_PRECEDENCE_PREDECESSOR)
    previous["files"]["README.md"] = {
        "bytes": 35940, "sha256": "15f3c0627cf4ae6f035d1bcc13bf48125065825372526f8ffe28e42f0594aad8"}
    return previous


def restored_schema_eighteen_provenance(value):
    """Reconstruct the exact dirty schema-18 sidecar, not a moving Git baseline."""
    previous = restored_schema_nineteen_provenance(value)
    del previous["statement_production_compatibility_experiment"]
    del previous["files"][checker.STATEMENT_PRODUCTION_PATCH]
    previous["schema_version"] = 18
    previous["files"][checker.STATEMENT_PRODUCTION_SOURCE] = dict(checker.STATEMENT_PRODUCTION_PREDECESSOR)
    previous["files"]["README.md"] = {
        "bytes": 34875, "sha256": "6d9a5bfaebbdde48e80057a158b3fc0ed8a2bb0d72fa0e0a090c18ef166f0fb4"}
    return previous


def restored_schema_seventeen_provenance(value):
    """Reconstruct the exact dirty schema-17 sidecar without rebasing history."""
    previous = restored_schema_eighteen_provenance(value)
    del previous["pattern_production_compatibility_experiment"]
    del previous["files"][checker.PATTERN_PRODUCTION_PATCH]
    previous["schema_version"] = 17
    previous["files"][checker.PATTERN_PRODUCTION_SOURCE] = dict(checker.PATTERN_PRODUCTION_PREDECESSOR)
    previous["files"]["README.md"] = {
        "bytes": 33851, "sha256": "4fd952e83e30a8cc641239bcba61c25944e87726a3c2e58c8607f9043cfe17b8"}
    return previous


def restored_schema_sixteen_provenance(value):
    """Reconstruct the exact dirty schema-16 sidecar, never a Git-derived baseline."""
    previous = restored_schema_seventeen_provenance(value)
    del previous["named_expression_target_compatibility_experiment"]
    del previous["files"][checker.NAMED_EXPRESSION_TARGET_PATCH]
    previous["schema_version"] = 16
    previous["files"].update(checker.NAMED_EXPRESSION_TARGET_PREDECESSORS)
    previous["files"]["README.md"] = {
        "bytes": 32728, "sha256": "21c17f7ed55d997cce5debfb5e613b5b014af31c7487ad0959c53db55f081ae9"}
    return previous


def restored_schema_twenty_two_sources(provenance):
    return checker.reverse_practical_construction_patch(
        (VENDOR / checker.PRACTICAL_CONSTRUCTION_PATCH).read_text(),
        {name: (VENDOR / name).read_bytes() for name in checker.PRACTICAL_CONSTRUCTION_FILES},
        provenance["practical_construction_experiment"])


def restored_schema_twenty_one_sources(provenance):
    sources = restored_schema_twenty_two_sources(provenance)
    sources.update(checker.reverse_native_parser_reuse_patch(
        (VENDOR / checker.NATIVE_PARSER_REUSE_PATCH).read_text(),
        {name: sources[name] if name in sources else (VENDOR / name).read_bytes()
         for name in checker.NATIVE_PARSER_REUSE_FILES},
        provenance["native_parser_reuse_experiment"]))
    return sources


def restored_schema_eighteen_sources(provenance):
    names = (set(checker.ARGUMENT_FILES) | set(checker.BYTE_PARSER_FILES)
             | set(checker.BYTE_LEXER_FILES) | set(checker.RESOURCE_FILES) | set(checker.BARRY_FILES))
    sources = {name: (VENDOR / name).read_bytes() for name in names}
    sources.update(restored_schema_twenty_one_sources(provenance))
    sources.update(checker.reverse_nested_star_expression_patch(
        (VENDOR / checker.NESTED_STAR_EXPRESSION_PATCH).read_text(),
        {checker.NESTED_STAR_EXPRESSION_SOURCE: sources[checker.NESTED_STAR_EXPRESSION_SOURCE]},
        provenance["nested_star_expression_compatibility_experiment"]))
    sources.update(checker.reverse_grouping_precedence_patch(
        (VENDOR / checker.GROUPING_PRECEDENCE_PATCH).read_text(),
        {checker.GROUPING_PRECEDENCE_SOURCE: sources[checker.GROUPING_PRECEDENCE_SOURCE]},
        provenance["grouping_precedence_compatibility_experiment"]))
    sources.update(checker.reverse_statement_production_patch(
        (VENDOR / checker.STATEMENT_PRODUCTION_PATCH).read_text(),
        {checker.STATEMENT_PRODUCTION_SOURCE: sources[checker.STATEMENT_PRODUCTION_SOURCE]},
        provenance["statement_production_compatibility_experiment"]))
    return sources


def restored_schema_seventeen_sources(provenance):
    sources = restored_schema_eighteen_sources(provenance)
    sources.update(checker.reverse_pattern_production_patch(
        (VENDOR / checker.PATTERN_PRODUCTION_PATCH).read_text(),
        {checker.PATTERN_PRODUCTION_SOURCE: sources[checker.PATTERN_PRODUCTION_SOURCE]},
        provenance["pattern_production_compatibility_experiment"]))
    return sources


def restored_schema_sixteen_sources(provenance):
    sources = restored_schema_seventeen_sources(provenance)
    sources.update(checker.reverse_named_expression_target_patch(
        (VENDOR / checker.NAMED_EXPRESSION_TARGET_PATCH).read_text(),
        {name: sources[name] for name in checker.NAMED_EXPRESSION_TARGET_FILES},
        provenance["named_expression_target_compatibility_experiment"]))
    return sources


def restored_schema_fifteen_sources(provenance):
    sources = restored_schema_sixteen_sources(provenance)
    sources.update(checker.reverse_barry_patch(
        (VENDOR / checker.BARRY_PATCH).read_text(),
        {name: sources[name] for name in checker.BARRY_FILES},
        provenance["barry_compatibility_experiment"]))
    return sources


def restored_schema_thirteen_sources(provenance):
    sources = restored_schema_fifteen_sources(provenance)
    sources.update(checker.reverse_indentation_patch(
        (VENDOR / checker.INDENTATION_PATCH).read_text(),
        {checker.INDENTATION_SOURCE: sources[checker.INDENTATION_SOURCE]},
        provenance["indentation_compatibility_experiment"]))
    sources.update(checker.reverse_resource_patch(
        (VENDOR / checker.RESOURCE_PATCH).read_text(),
        {name: sources[name] for name in checker.RESOURCE_FILES},
        provenance["resource_origin_experiment"]))
    return sources


def restored_f3c9_sources(provenance):
    sources = restored_schema_thirteen_sources(provenance)
    sources.update(checker.reverse_class_field_patch(
        (VENDOR / checker.CLASS_FIELD_PATCH).read_text(),
        {name: sources[name] for name in checker.CLASS_FIELD_FILES},
        provenance["class_field_construction_experiment"]))
    return sources


def restored_f3c8_sources(provenance):
    sources = restored_f3c9_sources(provenance)
    sources.update(checker.reverse_plain_name_first_call_patch(
        (VENDOR / checker.PLAIN_NAME_FIRST_CALL_PATCH).read_text(),
        {name: sources[name] for name in checker.PLAIN_NAME_FIRST_CALL_FILES},
        provenance["plain_name_first_call_construction_experiment"]))
    return sources


def restored_f3c7_sources(provenance):
    sources = restored_f3c8_sources(provenance)
    sources.update(checker.reverse_function_field_patch(
        (VENDOR / checker.FUNCTION_FIELD_PATCH).read_text(),
        {name: sources[name] for name in checker.FUNCTION_FIELD_FILES},
        provenance["function_field_construction_experiment"]))
    return sources


def restored_f3c6_sources(provenance):
    sources = restored_f3c7_sources(provenance)
    sources.update(checker.reverse_dictionary_item_patch(
        (VENDOR / checker.DICTIONARY_ITEM_PATCH).read_text(),
        {name: sources[name] for name in checker.DICTIONARY_ITEM_FILES},
        provenance["dictionary_item_construction_experiment"]))
    return sources


def restored_f3c5_sources(provenance):
    sources = restored_f3c6_sources(provenance)
    sources.update(checker.reverse_match_case_patch(
        (VENDOR / checker.MATCH_CASE_PATCH).read_text(),
        {name: sources[name] for name in checker.MATCH_CASE_FILES},
        provenance["match_case_construction_experiment"]))
    return sources


def restored_f3c4_sources(provenance):
    sources = restored_f3c5_sources(provenance)
    sources.update(checker.reverse_suite_patch(
        (VENDOR / checker.SUITE_PATCH).read_text(),
        {name: sources[name] for name in checker.SUITE_FILES},
        provenance["suite_construction_experiment"]))
    return sources


def restored_f3c3_sources(provenance):
    sources = restored_f3c4_sources(provenance)
    sources.update(checker.reverse_sequence_patch(
        (VENDOR / checker.SEQUENCE_PATCH).read_text(),
        {name: sources[name] for name in checker.SEQUENCE_FILES},
        provenance["sequence_construction_experiment"]))
    return sources


def restored_f3c2_sources(provenance):
    sources = restored_f3c3_sources(provenance)
    sources.update(checker.reverse_decorator_patch(
        (VENDOR / checker.DECORATOR_PATCH).read_text(),
        {name: sources[name] for name in checker.DECORATOR_FILES},
        provenance["decorator_construction_experiment"]))
    return sources


def restored_f3c1_sources(provenance):
    sources = restored_f3c2_sources(provenance)
    sources.update(checker.reverse_parameter_patch(
        (VENDOR / checker.PARAMETER_PATCH).read_text(),
        {name: sources[name] for name in checker.PARAMETER_FILES},
        provenance["parameter_construction_experiment"]))
    return sources


def restored_f2_sources(provenance):
    f3c1 = restored_f3c1_sources(provenance)
    sources = {name: f3c1[name] for name in checker.BYTE_PARSER_FILES}
    f2 = checker.reverse_argument_patch(
        (VENDOR / checker.ARGUMENT_PATCH).read_text(),
        {name: f3c1[name] for name in checker.ARGUMENT_FILES},
        provenance["argument_construction_experiment"])
    sources.update({name: f2[name] for name in checker.BYTE_PARSER_FILES if name in f2})
    return sources


class RuffInventoryTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="ruff-integrity-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.content = {"LICENSE": b"synthetic license\n", "crates/demo/src/lib.rs": b"pub fn demo() {}\n"}
        self.records = {}
        for name, data in self.content.items():
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            self.records[name] = {"bytes": len(data), "sha256": checker.digest(data)}

    def test_bounded_synthetic_inventory(self):
        checker.validate_inventory(self.root, self.records)

    def test_changed_source(self):
        (self.root / "LICENSE").write_bytes(b"Synthetic license\n")
        with self.assertRaisesRegex(checker.VendorError, "hash mismatch"):
            checker.validate_inventory(self.root, self.records)

    def test_missing_source(self):
        (self.root / "LICENSE").unlink()
        with self.assertRaisesRegex(checker.VendorError, "missing files"):
            checker.validate_inventory(self.root, self.records)

    def test_extra_file(self):
        (self.root / "extra").write_bytes(b"unexpected")
        with self.assertRaisesRegex(checker.VendorError, "extra file"):
            checker.validate_inventory(self.root, self.records)

    def test_extra_empty_directory(self):
        (self.root / ".git").mkdir()
        with self.assertRaisesRegex(checker.VendorError, "extra directory"):
            checker.validate_inventory(self.root, self.records)

    def test_file_symlink(self):
        path = self.root / "LICENSE"
        path.unlink()
        path.symlink_to("crates/demo/src/lib.rs")
        with self.assertRaisesRegex(checker.VendorError, "symlink"):
            checker.validate_inventory(self.root, self.records)

    def test_directory_symlink(self):
        (self.root / "alias").symlink_to("crates", target_is_directory=True)
        with self.assertRaisesRegex(checker.VendorError, "symlink"):
            checker.validate_inventory(self.root, self.records)

    @unittest.skipUnless(hasattr(os, "mkfifo"), "requires POSIX FIFO")
    def test_special_file(self):
        os.mkfifo(self.root / "fifo")
        with self.assertRaisesRegex(checker.VendorError, "special file"):
            checker.validate_inventory(self.root, self.records)

    def test_unsafe_paths(self):
        for name in ("../escape", "/absolute", "a//b", "a/./b", "a/../b", "a\\b", "", "C:/escape", "a\nb"):
            with self.subTest(name=name), self.assertRaises(checker.VendorError):
                checker.safe_path(name)

    def test_invalid_record_fields_and_bounds(self):
        for item in ({"bytes": True, "sha256": "0" * 64},
                     {"bytes": checker.MAX_FILE_BYTES + 1, "sha256": "0" * 64},
                     {"bytes": 1, "sha256": "invalid"},
                     {"bytes": 1, "sha256": "0" * 64, "unknown": 0}):
            with self.subTest(item=item), self.assertRaises(checker.VendorError):
                checker.validate_records({"file": item})

    def test_record_count_and_total_bounds(self):
        records = {f"file{i}": {"bytes": 0, "sha256": "0" * 64} for i in range(108)}
        checker.validate_records(records)
        with self.assertRaisesRegex(checker.VendorError, "inventory size"):
            checker.validate_records({**records, "extra": records["file0"]})
        for item in records.values():
            item["bytes"] = checker.MAX_FILE_BYTES
        with self.assertRaisesRegex(checker.VendorError, "byte bound"):
            checker.validate_records(records)


class RuffProvenanceTests(unittest.TestCase):
    def setUp(self):
        self.raw, self.value = schema_fourteen_fixture(self)

    def test_reviewed_snapshot(self):
        # Use final production anchors, not the synthetic fixture above.
        self.doCleanups()
        result = checker.check_vendor(VENDOR)
        self.assertEqual(result["sources"], 67)
        self.assertEqual(result["files"], 109)
        self.assertEqual(result["pristine_sources"], 65)
        self.assertEqual(result["local_sources"], 2)
        self.assertEqual(result["modified_upstream_sources"], 14)
        self.assertEqual(result["unmodified_upstream_sources"], 51)
        self.assertEqual(len(self.value["files"]), 108)

    def test_unknown_fields(self):
        self.value["unreviewed"] = True
        with self.assertRaisesRegex(checker.VendorError, "fields"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_duplicate_json_keys(self):
        raw = self.raw.replace(b'"schema_version": 23', b'"schema_version": 23, "schema_version": 23')
        self.assertNotEqual(raw, self.raw)
        with self.assertRaisesRegex(checker.VendorError, "duplicate JSON"):
            checker.parse_provenance(raw)

    def test_pin_tag_archive_lock_changes(self):
        for field in ("commit", "tag", "archive_sha256", "archive_url", "lock_sha256", "repository"):
            value = copy.deepcopy(self.value)
            value["upstream"][field] = "unreviewed"
            with self.subTest(field=field), self.assertRaisesRegex(checker.VendorError, "metadata"):
                checker.parse_provenance(json.dumps(value).encode())

    def test_changed_source_and_sidecar_are_not_self_proving(self):
        name = next(iter(self.value["pristine_sources"]))
        self.value["pristine_sources"][name]["sha256"] = "0" * 64
        self.value["files"][name]["sha256"] = "0" * 64
        with self.assertRaisesRegex(checker.VendorError, "pristine source reference"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_changed_manifest_hash_is_not_self_proving(self):
        self.value["files"]["crates/ruff_text_size/Cargo.toml"]["sha256"] = "0" * 64
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_new_policy_source_and_sidecar_are_not_self_proving(self):
        for name in checker.POLICY_FILES[2:]:
            value = copy.deepcopy(self.value)
            value["files"][name]["sha256"] = "0" * 64
            value["byte_parser_experiment"][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "hash mapping|provenance digest"):
                checker.parse_provenance(json.dumps(value).encode())

    def test_policy_membership_cannot_expand_or_shrink(self):
        for name in checker.POLICY_FILES:
            value = copy.deepcopy(self.value)
            del value["policy"][name]
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "policy files"):
                checker.parse_provenance(json.dumps(value).encode())
        self.value["policy"]["extra.rs"] = {}
        with self.assertRaisesRegex(checker.VendorError, "policy files"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_missing_provenance_field(self):
        del self.value["policy"]
        with self.assertRaisesRegex(checker.VendorError, "fields"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_schema_version_is_exact(self):
        for version in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, True, 23.0, "23", None):
            self.value["schema_version"] = version
            with self.subTest(version=version), self.assertRaisesRegex(checker.VendorError, "schema version"):
                checker.parse_provenance(json.dumps(self.value).encode())

    def test_f1_membership_cannot_expand_shrink_or_cross_groups(self):
        for name in checker.BYTE_LEXER_FILES:
            for replacement in (None, checker.POLICY_FILES[0], checker.BYTE_SOURCE, "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["byte_lexer_experiment"].pop(name)
                if replacement is not None:
                    value["byte_lexer_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement), self.assertRaisesRegex(
                        checker.VendorError, "unexpected byte_lexer_experiment files"):
                    checker.parse_provenance(json.dumps(value).encode())

    def test_patch_mappings_require_both_exact_hashes(self):
        for group, names in (("policy", checker.POLICY_FILES),
                             ("byte_lexer_experiment", checker.BYTE_LEXER_FILES),
                             ("byte_parser_experiment", checker.BYTE_PARSER_FILES),
                             ("argument_construction_experiment", checker.ARGUMENT_FILES),
                             ("parameter_construction_experiment", checker.PARAMETER_FILES),
                             ("decorator_construction_experiment", checker.DECORATOR_FILES),
                             ("sequence_construction_experiment", checker.SEQUENCE_FILES),
                             ("suite_construction_experiment", checker.SUITE_FILES),
                             ("match_case_construction_experiment", checker.MATCH_CASE_FILES),
                             ("dictionary_item_construction_experiment", checker.DICTIONARY_ITEM_FILES),
                             ("function_field_construction_experiment", checker.FUNCTION_FIELD_FILES),
                             ("plain_name_first_call_construction_experiment", checker.PLAIN_NAME_FIRST_CALL_FILES),
                             ("class_field_construction_experiment", checker.CLASS_FIELD_FILES)):
            for name in names:
                for field in ("original_sha256", "patched_sha256", "unknown"):
                    value = copy.deepcopy(self.value)
                    value[group][name][field] = "0" * 64
                    with self.subTest(group=group, name=name, field=field), self.assertRaisesRegex(
                            checker.VendorError, "hash mapping"):
                        checker.parse_provenance(json.dumps(value).encode())
                value = copy.deepcopy(self.value)
                del value["files"][name]
                with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "missing .* inventory"):
                    checker.parse_provenance(json.dumps(value).encode())

    def test_f1_source_and_sidecar_are_not_self_proving(self):
        for name in checker.BYTE_LEXER_FILES:
            value = copy.deepcopy(self.value)
            value["files"][name]["sha256"] = checker.digest((VENDOR / name).read_bytes() + b"// extra\n")
            value["byte_lexer_experiment"][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "hash mapping|provenance digest"):
                checker.parse_provenance(json.dumps(value).encode())

    def test_each_patch_has_an_independent_anchor(self):
        for name in ("patches/ast-only-policy.patch", "patches/byte-lexer-experiment.patch",
                     "patches/byte-parser-experiment.patch", checker.ARGUMENT_PATCH, checker.PARAMETER_PATCH,
                     checker.DECORATOR_PATCH, checker.SEQUENCE_PATCH, checker.SUITE_PATCH,
                     checker.MATCH_CASE_PATCH, checker.DICTIONARY_ITEM_PATCH, checker.FUNCTION_FIELD_PATCH,
                     checker.PLAIN_NAME_FIRST_CALL_PATCH, checker.CLASS_FIELD_PATCH, checker.RESOURCE_PATCH,
                       checker.INDENTATION_PATCH, checker.BARRY_PATCH, checker.NAMED_EXPRESSION_TARGET_PATCH,
                         checker.PATTERN_PRODUCTION_PATCH, checker.STATEMENT_PRODUCTION_PATCH,
                         checker.GROUPING_PRECEDENCE_PATCH, checker.NESTED_STAR_EXPRESSION_PATCH):
            value = copy.deepcopy(self.value)
            value["files"][name]["sha256"] = "0" * 64
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
                checker.parse_provenance(json.dumps(value).encode())

    def test_local_source_and_sidecars_have_an_independent_anchor(self):
        for name in (checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE):
            value = copy.deepcopy(self.value)
            changed_hash = checker.digest((VENDOR / name).read_bytes() + b"// extra\n")
            value["files"][name]["sha256"] = changed_hash
            value["local_sources"][name]["sha256"] = changed_hash
            value["native_parser_reuse_experiment"][name]["patched_sha256"] = changed_hash
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "native parser reuse hash mapping"):
                checker.parse_provenance(json.dumps(value).encode())

    def test_local_membership_is_exact(self):
        for local in ({}, {"extra.rs": {}}, {**self.value["local_sources"], "extra.rs": {}},
                      {checker.BYTE_SOURCE: self.value["local_sources"][checker.BYTE_SOURCE]},
                      {checker.BYTE_PARSER_SOURCE: self.value["local_sources"][checker.BYTE_PARSER_SOURCE]}):
            self.value["local_sources"] = local
            with self.subTest(local=local), self.assertRaisesRegex(checker.VendorError, "local source files"):
                checker.parse_provenance(json.dumps(self.value).encode())

    def test_local_metadata_and_record_must_match_inventory(self):
        name = checker.BYTE_SOURCE
        for field, replacement in (("origin", "upstream"), ("license", "Apache-2.0"),
                                   ("bytes", 0), ("sha256", "0" * 64), ("extra", True)):
            value = copy.deepcopy(self.value)
            value["local_sources"][name][field] = replacement
            with self.subTest(field=field), self.assertRaisesRegex(checker.VendorError, "local source metadata"):
                checker.parse_provenance(json.dumps(value).encode())
        for field in self.value["local_sources"][name]:
            value = copy.deepcopy(self.value)
            del value["local_sources"][name][field]
            with self.subTest(missing=field), self.assertRaisesRegex(checker.VendorError, "local source metadata"):
                checker.parse_provenance(json.dumps(value).encode())
        del self.value["files"][name]
        with self.assertRaisesRegex(checker.VendorError, "missing local source inventory"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_local_source_cannot_be_claimed_as_pristine(self):
        self.value["pristine_sources"][checker.BYTE_SOURCE] = self.value["files"][checker.BYTE_SOURCE]
        with self.assertRaisesRegex(checker.VendorError, "pristine source membership"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_source_set_is_exact_union(self):
        unchanged = next(name for name in self.value["pristine_sources"]
                         if name not in checker.POLICY_FILES + checker.BYTE_LEXER_FILES + checker.BYTE_PARSER_FILES)
        for name in ("crates/ruff_python_parser/src/extra.rs", unchanged):
            value = copy.deepcopy(self.value)
            if name in value["files"]:
                del value["files"][name]
            else:
                del value["files"]["README.md"]
                value["files"][name] = {"bytes": 0, "sha256": "0" * 64}
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "source set"):
                checker.parse_provenance(json.dumps(value).encode())

    def test_modified_upstream_set_is_exact(self):
        name = next(name for name in self.value["pristine_sources"]
                    if name not in checker.POLICY_FILES + checker.BYTE_LEXER_FILES + checker.BYTE_PARSER_FILES)
        self.value["files"][name]["sha256"] = "0" * 64
        with self.assertRaisesRegex(checker.VendorError, "modified upstream source set"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_provenance_cannot_inventory_itself(self):
        del self.value["files"]["README.md"]
        self.value["files"]["provenance.json"] = {"bytes": len(self.raw), "sha256": checker.digest(self.raw)}
        with self.assertRaisesRegex(checker.VendorError, "inventory itself"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_reviewed_file_count_is_exact(self):
        del self.value["files"]["README.md"]
        with self.assertRaisesRegex(checker.VendorError, "reviewed file count"):
            checker.parse_provenance(json.dumps(self.value).encode())

    def test_provenance_byte_bound(self):
        with self.assertRaisesRegex(checker.VendorError, "provenance exceeds"):
            checker.parse_provenance(b" " * (128 * 1024 + 1))


class RuffSchemaThirteenTests(unittest.TestCase):
    """Exercise layer contracts without blessing a still-moving source snapshot."""

    def setUp(self):
        self.raw, self.value = schema_fourteen_fixture(self)

    def reject(self, value, message):
        with self.assertRaisesRegex(checker.VendorError, message):
            checker.parse_provenance(json.dumps(value).encode())

    def test_valid_intermediate_mappings_and_counts(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        self.assertEqual(len(self.value["files"]), 108)
        self.assertEqual(len(self.value["pristine_sources"]), 65)
        self.assertEqual(len(self.value["local_sources"]), 2)
        modified = set(checker.POLICY_FILES) | set(checker.BYTE_LEXER_FILES) | set(checker.BYTE_PARSER_FILES)
        self.assertEqual(len(modified), 14)
        self.assertEqual(set(checker.POLICY_FILES) & set(checker.BYTE_PARSER_FILES), set(checker.POLICY_FILES[1:]))
        for name in checker.POLICY_FILES[1:]:
            self.assertNotEqual(self.value["policy"][name]["patched_sha256"], self.value["files"][name]["sha256"])
        for name in checker.ARGUMENT_FILES[1:]:
            self.assertEqual(self.value["byte_parser_experiment"][name]["patched_sha256"],
                             checker.F2_PREDECESSORS[name]["sha256"])
            self.assertNotEqual(self.value["byte_parser_experiment"][name]["patched_sha256"],
                                self.value["files"][name]["sha256"])

    def test_frozen_patches_pristine_map_and_lexer_identity(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256)):
            with self.subTest(name=name):
                self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)
        canonical = json.dumps(self.value["pristine_sources"], sort_keys=True, separators=(",", ":")).encode()
        self.assertEqual(checker.digest(canonical), checker.PRISTINE_SHA256)
        self.assertEqual(checker.RESOURCE_PREDECESSORS[checker.BYTE_SOURCE]["sha256"], checker.BYTE_SOURCE_SHA256)
        self.assertEqual(self.value["local_sources"][checker.BYTE_SOURCE]["previous_sha256"],
                         checker.F1_BYTE_SOURCE_SHA256)

    def test_f2_membership_cannot_omit_expand_or_cross_groups(self):
        for name in checker.BYTE_PARSER_FILES:
            for replacement in (None, checker.POLICY_FILES[0], checker.BYTE_LEXER_FILES[0],
                                checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE, "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["byte_parser_experiment"].pop(name)
                if replacement is not None:
                    value["byte_parser_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected byte_parser_experiment files")

    def test_overlap_inputs_must_be_post_policy_not_pristine_or_current(self):
        for name in checker.POLICY_FILES[1:]:
            for wrong in (self.value["pristine_sources"][name]["sha256"],
                          self.value["files"][name]["sha256"], "0" * 64):
                value = copy.deepcopy(self.value)
                value["byte_parser_experiment"][name]["original_sha256"] = wrong
                with self.subTest(name=name, wrong=wrong):
                    self.reject(value, "byte_parser_experiment hash mapping")

    def test_coordinated_overlap_mapping_changes_are_not_self_proving(self):
        for name in checker.POLICY_FILES[1:]:
            value = copy.deepcopy(self.value)
            value["policy"][name]["patched_sha256"] = "0" * 64
            value["byte_parser_experiment"][name]["original_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "policy hash mapping")

    def test_nonoverlap_input_must_be_pristine(self):
        for name in set(checker.BYTE_PARSER_FILES) - set(checker.POLICY_FILES):
            value = copy.deepcopy(self.value)
            value["byte_parser_experiment"][name]["original_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "byte_parser_experiment hash mapping")

    def test_f2_current_source_and_mapping_are_not_self_proving(self):
        for name in checker.BYTE_PARSER_FILES:
            value = copy.deepcopy(self.value)
            value["files"][name]["sha256"] = "0" * 64
            value["byte_parser_experiment"][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "hash mapping|provenance digest")

    def test_missing_either_authored_source_is_rejected(self):
        for name in (checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE):
            for field in ("files", "local_sources"):
                value = copy.deepcopy(self.value)
                del value[field][name]
                with self.subTest(name=name, field=field):
                    self.reject(value, "missing .* inventory|unexpected local source files")

    def test_both_authored_current_hashes_are_independent(self):
        for name in (checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE):
            value = copy.deepcopy(self.value)
            value["files"][name]["sha256"] = "0" * 64
            value["local_sources"][name]["sha256"] = "0" * 64
            value["native_parser_reuse_experiment"][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "native parser reuse hash mapping")

    def test_previous_f1_authored_hash_is_exact_and_not_pristine(self):
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_SOURCE]["previous_sha256"] = "0" * 64
        self.reject(value, "local source metadata")
        for name in (checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE):
            self.assertNotIn(name, self.value["pristine_sources"])
            value = copy.deepcopy(self.value)
            value["pristine_sources"][name] = value["files"][name]
            self.reject(value, "pristine source membership")

    def test_all_three_patch_anchors_are_independent(self):
        for name in ("ast-only-policy", "byte-lexer-experiment", "byte-parser-experiment"):
            value = copy.deepcopy(self.value)
            value["files"][f"patches/{name}.patch"]["sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "reviewed patch hash")

    def test_wrong_layer_order_mappings_are_rejected(self):
        value = copy.deepcopy(self.value)
        value["policy"], value["byte_parser_experiment"] = value["byte_parser_experiment"], value["policy"]
        self.reject(value, "unexpected policy files")

    def test_schema_is_exact_and_duplicate_keys_are_rejected(self):
        for version in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, True, 23.0, "23", None):
            value = copy.deepcopy(self.value)
            value["schema_version"] = version
            with self.subTest(version=version):
                self.reject(value, "schema version")
        raw = self.raw.replace(b'"schema_version": 23', b'"schema_version": 23, "schema_version": 23')
        self.assertNotEqual(raw, self.raw)
        with self.assertRaisesRegex(checker.VendorError, "duplicate JSON"):
            checker.parse_provenance(raw)

    def test_authored_metadata_is_exact_for_both_files(self):
        for name in (checker.BYTE_SOURCE, checker.BYTE_PARSER_SOURCE):
            for field, replacement in (("origin", "upstream"), ("license", "Apache-2.0"),
                                       ("bytes", 0), ("sha256", "0" * 64), ("extra", True)):
                value = copy.deepcopy(self.value)
                value["local_sources"][name][field] = replacement
                with self.subTest(name=name, field=field):
                    self.reject(value, "local source metadata")
            for field in self.value["local_sources"][name]:
                value = copy.deepcopy(self.value)
                del value["local_sources"][name][field]
                with self.subTest(name=name, missing=field):
                    self.reject(value, "local source metadata")

    def test_argument_membership_includes_exactly_one_authored_source(self):
        for name in checker.ARGUMENT_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.POLICY_FILES[0], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["argument_construction_experiment"].pop(name)
                if replacement is not None:
                    value["argument_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected argument_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["argument_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected argument_construction_experiment files")

    def test_coordinated_forged_f2_intermediates_are_rejected(self):
        for name in checker.ARGUMENT_FILES:
            value = copy.deepcopy(self.value)
            value["argument_construction_experiment"][name]["original_sha256"] = "0" * 64
            if name == checker.BYTE_PARSER_SOURCE:
                value["local_sources"][name]["previous_sha256"] = "0" * 64
            else:
                value["byte_parser_experiment"][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "hash mapping")

    def test_fourth_layer_cannot_be_swapped_with_f2(self):
        value = copy.deepcopy(self.value)
        value["byte_parser_experiment"], value["argument_construction_experiment"] = (
            value["argument_construction_experiment"], value["byte_parser_experiment"])
        self.reject(value, "unexpected byte_parser_experiment files")

    def test_coordinated_pristine_map_and_all_references_still_fail(self):
        value = copy.deepcopy(self.value)
        name = checker.ARGUMENT_FILES[1]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        value["byte_parser_experiment"][name]["original_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        value["argument_construction_experiment"][name]["patched_sha256"] = "0" * 64
        self.reject(value, "pristine source reference")

    def test_parameter_membership_is_closed_including_authored_source(self):
        for name in checker.PARAMETER_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.ARGUMENT_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["parameter_construction_experiment"].pop(name)
                if replacement is not None:
                    value["parameter_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected parameter_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["parameter_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected parameter_construction_experiment files")

    def test_f3c1_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.PARAMETER_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True), ("original_bytes", 19011.0)):
                value = copy.deepcopy(self.value)
                value["parameter_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "parameter_construction_experiment (hash mapping|predecessor size)")

    def test_layer_history_cannot_be_coordinately_rewritten(self):
        for name in checker.PARAMETER_FILES:
            value = copy.deepcopy(self.value)
            value["parameter_construction_experiment"][name]["original_sha256"] = "0" * 64
            group = ("argument_construction_experiment" if name in checker.ARGUMENT_FILES
                     else "byte_parser_experiment")
            value[group][name]["patched_sha256"] = "0" * 64
            if name == checker.BYTE_PARSER_SOURCE:
                value["local_sources"][name]["previous_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "hash mapping")

    def test_fifth_layer_cannot_replace_or_skip_fourth(self):
        value = copy.deepcopy(self.value)
        value["argument_construction_experiment"], value["parameter_construction_experiment"] = (
            value["parameter_construction_experiment"], value["argument_construction_experiment"])
        self.reject(value, "unexpected argument_construction_experiment files")
        value = copy.deepcopy(self.value)
        del value["parameter_construction_experiment"]
        self.reject(value, "fields")

    def test_authored_previous_hash_remains_historical_f2(self):
        name = checker.BYTE_PARSER_SOURCE
        self.assertEqual(self.value["local_sources"][name]["previous_sha256"], checker.BYTE_PARSER_SOURCE_SHA256)
        value = copy.deepcopy(self.value)
        value["local_sources"][name]["previous_sha256"] = checker.F3C1_PREDECESSORS[name]["sha256"]
        self.reject(value, "local source metadata")

    def test_all_four_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_decorator_membership_is_closed_including_authored_source(self):
        for name in checker.DECORATOR_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.ARGUMENT_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["decorator_construction_experiment"].pop(name)
                if replacement is not None:
                    value["decorator_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected decorator_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["decorator_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected decorator_construction_experiment files")

    def test_f3c2_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.DECORATOR_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(checker.F3C2_PREDECESSORS[name]["bytes"]))):
                value = copy.deepcopy(self.value)
                value["decorator_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "decorator_construction_experiment (hash mapping|predecessor size)")

    def test_parameter_outputs_are_frozen_f3c2_not_current_inventory(self):
        for name in checker.PARAMETER_FILES:
            self.assertEqual(self.value["parameter_construction_experiment"][name]["patched_sha256"],
                             checker.F3C2_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value["parameter_construction_experiment"][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, "parameter_construction_experiment hash mapping")

    def test_coordinated_f3c2_layer_history_rewrite_is_rejected(self):
        for name in checker.DECORATOR_FILES:
            value = copy.deepcopy(self.value)
            value["decorator_construction_experiment"][name]["original_sha256"] = "0" * 64
            value["parameter_construction_experiment"][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "parameter_construction_experiment hash mapping")

    def test_sixth_and_fifth_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["parameter_construction_experiment"], value["decorator_construction_experiment"] = (
            value["decorator_construction_experiment"], value["parameter_construction_experiment"])
        self.reject(value, "parameter_construction_experiment hash mapping")
        for group in ("parameter_construction_experiment", "decorator_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_sixth_layer_cannot_redefine_authored_historical_f2_identity(self):
        for name in checker.DECORATOR_FILES:
            value = copy.deepcopy(self.value)
            value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
                checker.F3C2_PREDECESSORS[name]["sha256"])
            with self.subTest(name=name):
                self.reject(value, "local source metadata")

    def test_all_five_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_six_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.DECORATOR_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "parameter_construction_experiment",
                      "decorator_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_sequence_membership_is_closed_including_authored_source(self):
        for name in checker.SEQUENCE_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.DECORATOR_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["sequence_construction_experiment"].pop(name)
                if replacement is not None:
                    value["sequence_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected sequence_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["sequence_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected sequence_construction_experiment files")

    def test_f3c3_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.SEQUENCE_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(checker.F3C3_PREDECESSORS[name]["bytes"]))):
                value = copy.deepcopy(self.value)
                value["sequence_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "sequence_construction_experiment (hash mapping|predecessor size)")

    def test_sequence_overlaps_preserve_historical_layer_outputs(self):
        for name in checker.SEQUENCE_FILES:
            group = ("decorator_construction_experiment" if name in checker.DECORATOR_FILES
                     else "argument_construction_experiment")
            self.assertEqual(self.value[group][name]["patched_sha256"], checker.F3C3_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_coordinated_f3c3_layer_history_rewrite_is_rejected(self):
        for name in checker.SEQUENCE_FILES:
            value = copy.deepcopy(self.value)
            group = ("decorator_construction_experiment" if name in checker.DECORATOR_FILES
                     else "argument_construction_experiment")
            value["sequence_construction_experiment"][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_seventh_and_sixth_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["decorator_construction_experiment"], value["sequence_construction_experiment"] = (
            value["sequence_construction_experiment"], value["decorator_construction_experiment"])
        self.reject(value, "unexpected decorator_construction_experiment files")
        for group in ("decorator_construction_experiment", "sequence_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_seventh_layer_cannot_redefine_authored_historical_f2_identity(self):
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C3_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_six_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_seven_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.SEQUENCE_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "argument_construction_experiment",
                      "sequence_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_suite_membership_is_closed_including_authored_source(self):
        for name in checker.SUITE_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.SEQUENCE_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["suite_construction_experiment"].pop(name)
                if replacement is not None:
                    value["suite_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected suite_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["suite_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected suite_construction_experiment files")

    def test_f3c4_working_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.SUITE_FILES:
            wrong_records = [("original_sha256", "0" * 64), ("original_bytes", 0),
                             ("original_bytes", True),
                             ("original_bytes", float(checker.F3C4_PREDECESSORS[name]["bytes"]))]
            if name in checker.F3C3_PREDECESSORS:
                wrong_records.extend((("original_sha256", checker.F3C3_PREDECESSORS[name]["sha256"]),
                                      ("original_bytes", checker.F3C3_PREDECESSORS[name]["bytes"])))
            for field, wrong in wrong_records:
                value = copy.deepcopy(self.value)
                value["suite_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "suite_construction_experiment (hash mapping|predecessor size)")

    def test_suite_overlaps_preserve_historical_layer_outputs(self):
        for name in checker.SUITE_FILES:
            group = ("sequence_construction_experiment" if name in checker.SEQUENCE_FILES
                     else "decorator_construction_experiment")
            self.assertEqual(self.value[group][name]["patched_sha256"], checker.F3C4_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_coordinated_f3c4_layer_history_rewrite_is_rejected(self):
        for name in checker.SUITE_FILES:
            value = copy.deepcopy(self.value)
            group = ("sequence_construction_experiment" if name in checker.SEQUENCE_FILES
                     else "decorator_construction_experiment")
            value["suite_construction_experiment"][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_eighth_and_seventh_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["sequence_construction_experiment"], value["suite_construction_experiment"] = (
            value["suite_construction_experiment"], value["sequence_construction_experiment"])
        self.reject(value, "unexpected sequence_construction_experiment files")
        for group in ("sequence_construction_experiment", "suite_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_eighth_layer_cannot_redefine_authored_historical_f2_identity(self):
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C4_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_seven_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256),
                               ("sequence-construction-experiment", checker.SEQUENCE_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_eight_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.SUITE_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "parameter_construction_experiment",
                      "decorator_construction_experiment", "suite_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_match_case_membership_is_closed_including_authored_source(self):
        for name in checker.MATCH_CASE_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.SEQUENCE_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["match_case_construction_experiment"].pop(name)
                if replacement is not None:
                    value["match_case_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected match_case_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["match_case_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected match_case_construction_experiment files")

    def test_f3c5_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.MATCH_CASE_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(checker.F3C5_PREDECESSORS[name]["bytes"]))):
                value = copy.deepcopy(self.value)
                value["match_case_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "match_case_construction_experiment (hash mapping|predecessor size)")

    def test_suite_outputs_are_historical_f3c5_not_current_inventory(self):
        for name in checker.SUITE_FILES:
            self.assertEqual(self.value["suite_construction_experiment"][name]["patched_sha256"],
                             checker.F3C5_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value["suite_construction_experiment"][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, "suite_construction_experiment hash mapping")

    def test_coordinated_f3c5_layer_history_rewrite_is_rejected(self):
        for name in checker.MATCH_CASE_FILES:
            value = copy.deepcopy(self.value)
            value["match_case_construction_experiment"][name]["original_sha256"] = "0" * 64
            value["suite_construction_experiment"][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, "suite_construction_experiment hash mapping")

    def test_ninth_and_eighth_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["suite_construction_experiment"], value["match_case_construction_experiment"] = (
            value["match_case_construction_experiment"], value["suite_construction_experiment"])
        self.reject(value, "suite_construction_experiment hash mapping")
        for group in ("suite_construction_experiment", "match_case_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_ninth_layer_cannot_rebase_eighth_or_authored_f2_history(self):
        for name in checker.SUITE_FILES:
            value = copy.deepcopy(self.value)
            value["suite_construction_experiment"][name].update({
                "original_bytes": checker.F3C5_PREDECESSORS[name]["bytes"],
                "original_sha256": checker.F3C5_PREDECESSORS[name]["sha256"],
            })
            with self.subTest(name=name):
                self.reject(value, "suite_construction_experiment hash mapping")
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C5_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_eight_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256),
                               ("sequence-construction-experiment", checker.SEQUENCE_PATCH_SHA256),
                               ("suite-construction-experiment", checker.SUITE_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_nine_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.MATCH_CASE_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "parameter_construction_experiment",
                      "decorator_construction_experiment", "suite_construction_experiment",
                      "match_case_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_dictionary_item_membership_is_closed_including_authored_source(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.MATCH_CASE_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["dictionary_item_construction_experiment"].pop(name)
                if replacement is not None:
                    value["dictionary_item_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected dictionary_item_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["dictionary_item_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected dictionary_item_construction_experiment files")

    def test_f3c6_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(checker.F3C6_PREDECESSORS[name]["bytes"]))):
                value = copy.deepcopy(self.value)
                value["dictionary_item_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "dictionary_item_construction_experiment (hash mapping|predecessor size)")

    def test_dictionary_overlaps_preserve_historical_layer_outputs(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            group = ("match_case_construction_experiment" if name in checker.MATCH_CASE_FILES
                     else "sequence_construction_experiment")
            self.assertEqual(self.value[group][name]["patched_sha256"], checker.F3C6_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_coordinated_f3c6_layer_history_rewrite_is_rejected(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            value = copy.deepcopy(self.value)
            group = ("match_case_construction_experiment" if name in checker.MATCH_CASE_FILES
                     else "sequence_construction_experiment")
            value["dictionary_item_construction_experiment"][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_tenth_and_ninth_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["match_case_construction_experiment"], value["dictionary_item_construction_experiment"] = (
            value["dictionary_item_construction_experiment"], value["match_case_construction_experiment"])
        self.reject(value, "unexpected match_case_construction_experiment files")
        for group in ("match_case_construction_experiment", "dictionary_item_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_tenth_layer_cannot_rebase_eighth_or_authored_f2_history(self):
        for name in checker.DICTIONARY_ITEM_FILES[:2]:
            value = copy.deepcopy(self.value)
            value["suite_construction_experiment"][name].update({
                "original_bytes": checker.F3C6_PREDECESSORS[name]["bytes"],
                "original_sha256": checker.F3C6_PREDECESSORS[name]["sha256"],
            })
            with self.subTest(name=name):
                self.reject(value, "suite_construction_experiment hash mapping")
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C6_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_nine_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256),
                               ("sequence-construction-experiment", checker.SEQUENCE_PATCH_SHA256),
                               ("suite-construction-experiment", checker.SUITE_PATCH_SHA256),
                               ("match-case-construction-experiment", checker.MATCH_CASE_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_ten_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.DICTIONARY_ITEM_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "argument_construction_experiment",
                      "sequence_construction_experiment", "dictionary_item_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_function_field_membership_is_closed_including_authored_source(self):
        for name in checker.FUNCTION_FIELD_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.DICTIONARY_ITEM_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["function_field_construction_experiment"].pop(name)
                if replacement is not None:
                    value["function_field_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected function_field_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["function_field_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected function_field_construction_experiment files")

    def test_f3c7_working_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.FUNCTION_FIELD_FILES:
            wrong_records = [("original_sha256", "0" * 64), ("original_bytes", 0),
                             ("original_bytes", True),
                             ("original_bytes", float(checker.F3C7_PREDECESSORS[name]["bytes"]))]
            if name in checker.F3C6_PREDECESSORS:
                wrong_records.extend((("original_sha256", checker.F3C6_PREDECESSORS[name]["sha256"]),
                                      ("original_bytes", checker.F3C6_PREDECESSORS[name]["bytes"])))
            for field, wrong in wrong_records:
                value = copy.deepcopy(self.value)
                value["function_field_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "function_field_construction_experiment (hash mapping|predecessor size)")

    def test_function_field_overlaps_preserve_historical_layer_outputs(self):
        for name in checker.FUNCTION_FIELD_FILES:
            group = ("dictionary_item_construction_experiment" if name in checker.DICTIONARY_ITEM_FILES
                     else "match_case_construction_experiment")
            self.assertEqual(self.value[group][name]["patched_sha256"], checker.F3C7_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_coordinated_f3c7_layer_history_rewrite_is_rejected(self):
        for name in checker.FUNCTION_FIELD_FILES:
            value = copy.deepcopy(self.value)
            group = ("dictionary_item_construction_experiment" if name in checker.DICTIONARY_ITEM_FILES
                     else "match_case_construction_experiment")
            value["function_field_construction_experiment"][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_eleventh_and_tenth_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["dictionary_item_construction_experiment"], value["function_field_construction_experiment"] = (
            value["function_field_construction_experiment"], value["dictionary_item_construction_experiment"])
        self.reject(value, "unexpected dictionary_item_construction_experiment files")
        for group in ("dictionary_item_construction_experiment", "function_field_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_eleventh_layer_cannot_rebase_eighth_or_authored_f2_history(self):
        for name in checker.FUNCTION_FIELD_FILES:
            value = copy.deepcopy(self.value)
            value["suite_construction_experiment"][name].update({
                "original_bytes": checker.F3C7_PREDECESSORS[name]["bytes"],
                "original_sha256": checker.F3C7_PREDECESSORS[name]["sha256"],
            })
            with self.subTest(name=name):
                self.reject(value, "suite_construction_experiment hash mapping")
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C7_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_ten_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256),
                               ("sequence-construction-experiment", checker.SEQUENCE_PATCH_SHA256),
                               ("suite-construction-experiment", checker.SUITE_PATCH_SHA256),
                               ("match-case-construction-experiment", checker.MATCH_CASE_PATCH_SHA256),
                               ("dictionary-item-construction-experiment", checker.DICTIONARY_ITEM_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_eleven_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.FUNCTION_FIELD_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "parameter_construction_experiment",
                      "decorator_construction_experiment", "suite_construction_experiment",
                      "match_case_construction_experiment", "function_field_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_plain_name_first_call_membership_is_closed_including_authored_source(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.FUNCTION_FIELD_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["plain_name_first_call_construction_experiment"].pop(name)
                if replacement is not None:
                    value["plain_name_first_call_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected plain_name_first_call_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["plain_name_first_call_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected plain_name_first_call_construction_experiment files")

    def test_f3c8_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(checker.F3C8_PREDECESSORS[name]["bytes"]))):
                value = copy.deepcopy(self.value)
                value["plain_name_first_call_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "plain_name_first_call_construction_experiment (hash mapping|predecessor size)")

    def test_plain_name_first_call_overlaps_preserve_historical_layer_outputs(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            group = ("function_field_construction_experiment" if name in checker.FUNCTION_FIELD_FILES
                     else "dictionary_item_construction_experiment")
            self.assertEqual(self.value[group][name]["patched_sha256"], checker.F3C8_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_coordinated_f3c8_layer_history_rewrite_is_rejected(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            value = copy.deepcopy(self.value)
            group = ("function_field_construction_experiment" if name in checker.FUNCTION_FIELD_FILES
                     else "dictionary_item_construction_experiment")
            value["plain_name_first_call_construction_experiment"][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_twelfth_and_eleventh_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["function_field_construction_experiment"], value["plain_name_first_call_construction_experiment"] = (
            value["plain_name_first_call_construction_experiment"], value["function_field_construction_experiment"])
        self.reject(value, "unexpected function_field_construction_experiment files")
        for group in ("function_field_construction_experiment", "plain_name_first_call_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_twelfth_layer_cannot_rebase_working_history_or_authored_f2_identity(self):
        for group in ("suite_construction_experiment", "function_field_construction_experiment"):
            for name in checker.PLAIN_NAME_FIRST_CALL_FILES[:2]:
                value = copy.deepcopy(self.value)
                value[group][name].update({
                    "original_bytes": checker.F3C8_PREDECESSORS[name]["bytes"],
                    "original_sha256": checker.F3C8_PREDECESSORS[name]["sha256"],
                })
                with self.subTest(group=group, name=name):
                    self.reject(value, f"{group} hash mapping")
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C8_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_eleven_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256),
                               ("sequence-construction-experiment", checker.SEQUENCE_PATCH_SHA256),
                               ("suite-construction-experiment", checker.SUITE_PATCH_SHA256),
                               ("match-case-construction-experiment", checker.MATCH_CASE_PATCH_SHA256),
                               ("dictionary-item-construction-experiment", checker.DICTIONARY_ITEM_PATCH_SHA256),
                               ("function-field-construction-experiment", checker.FUNCTION_FIELD_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_twelve_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.PLAIN_NAME_FIRST_CALL_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "argument_construction_experiment",
                      "sequence_construction_experiment", "dictionary_item_construction_experiment",
                      "plain_name_first_call_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


    def test_class_field_membership_is_closed_including_authored_source(self):
        for name in checker.CLASS_FIELD_FILES:
            for replacement in (None, checker.BYTE_SOURCE, checker.PLAIN_NAME_FIRST_CALL_FILES[2], "extra.rs"):
                value = copy.deepcopy(self.value)
                record = value["class_field_construction_experiment"].pop(name)
                if replacement is not None:
                    value["class_field_construction_experiment"][replacement] = record
                with self.subTest(name=name, replacement=replacement):
                    self.reject(value, "unexpected class_field_construction_experiment files")
        value = copy.deepcopy(self.value)
        value["class_field_construction_experiment"][checker.BYTE_SOURCE] = {}
        self.reject(value, "unexpected class_field_construction_experiment files")

    def test_f3c9_working_predecessor_hashes_and_byte_counts_are_frozen(self):
        for name in checker.CLASS_FIELD_FILES:
            wrong_records = [("original_sha256", "0" * 64), ("original_bytes", 0),
                             ("original_bytes", True),
                             ("original_bytes", float(checker.F3C9_PREDECESSORS[name]["bytes"]))]
            if name in checker.F3C8_PREDECESSORS:
                wrong_records.extend((("original_sha256", checker.F3C8_PREDECESSORS[name]["sha256"]),
                                      ("original_bytes", checker.F3C8_PREDECESSORS[name]["bytes"])))
            for field, wrong in wrong_records:
                value = copy.deepcopy(self.value)
                value["class_field_construction_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong):
                    self.reject(value, "class_field_construction_experiment (hash mapping|predecessor size)")

    def test_class_field_overlaps_preserve_historical_layer_outputs(self):
        for name in checker.CLASS_FIELD_FILES:
            group = ("plain_name_first_call_construction_experiment" if name in checker.PLAIN_NAME_FIRST_CALL_FILES
                     else "function_field_construction_experiment")
            self.assertEqual(self.value[group][name]["patched_sha256"], checker.F3C9_PREDECESSORS[name]["sha256"])
            value = copy.deepcopy(self.value)
            value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_coordinated_f3c9_layer_history_rewrite_is_rejected(self):
        for name in checker.CLASS_FIELD_FILES:
            value = copy.deepcopy(self.value)
            group = ("plain_name_first_call_construction_experiment" if name in checker.PLAIN_NAME_FIRST_CALL_FILES
                     else "function_field_construction_experiment")
            value["class_field_construction_experiment"][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
            with self.subTest(name=name):
                self.reject(value, f"{group} hash mapping")

    def test_thirteenth_and_twelfth_layers_cannot_be_swapped_or_skipped(self):
        value = copy.deepcopy(self.value)
        value["plain_name_first_call_construction_experiment"], value["class_field_construction_experiment"] = (
            value["class_field_construction_experiment"], value["plain_name_first_call_construction_experiment"])
        self.reject(value, "unexpected plain_name_first_call_construction_experiment files")
        for group in ("plain_name_first_call_construction_experiment", "class_field_construction_experiment"):
            value = copy.deepcopy(self.value)
            del value[group]
            with self.subTest(group=group):
                self.reject(value, "fields")

    def test_thirteenth_layer_cannot_rebase_working_history_or_authored_f2_identity(self):
        for group in ("suite_construction_experiment", "function_field_construction_experiment"):
            for name in checker.CLASS_FIELD_FILES:
                value = copy.deepcopy(self.value)
                value[group][name].update({
                    "original_bytes": checker.F3C9_PREDECESSORS[name]["bytes"],
                    "original_sha256": checker.F3C9_PREDECESSORS[name]["sha256"],
                })
                with self.subTest(group=group, name=name):
                    self.reject(value, f"{group} hash mapping")
        value = copy.deepcopy(self.value)
        value["local_sources"][checker.BYTE_PARSER_SOURCE]["previous_sha256"] = (
            checker.F3C9_PREDECESSORS[checker.BYTE_PARSER_SOURCE]["sha256"])
        self.reject(value, "local source metadata")

    def test_all_twelve_preexisting_patch_artifacts_remain_frozen(self):
        for name, expected in (("ast-only-policy", checker.POLICY_PATCH_SHA256),
                               ("byte-lexer-experiment", checker.BYTE_PATCH_SHA256),
                               ("byte-parser-experiment", checker.BYTE_PARSER_PATCH_SHA256),
                               ("argument-construction-experiment", checker.ARGUMENT_PATCH_SHA256),
                               ("parameter-construction-experiment", checker.PARAMETER_PATCH_SHA256),
                               ("decorator-construction-experiment", checker.DECORATOR_PATCH_SHA256),
                               ("sequence-construction-experiment", checker.SEQUENCE_PATCH_SHA256),
                               ("suite-construction-experiment", checker.SUITE_PATCH_SHA256),
                               ("match-case-construction-experiment", checker.MATCH_CASE_PATCH_SHA256),
                               ("dictionary-item-construction-experiment", checker.DICTIONARY_ITEM_PATCH_SHA256),
                               ("function-field-construction-experiment", checker.FUNCTION_FIELD_PATCH_SHA256),
                               ("plain-name-first-call-construction-experiment", checker.PLAIN_NAME_FIRST_CALL_PATCH_SHA256)):
            self.assertEqual(checker.digest((VENDOR / f"patches/{name}.patch").read_bytes()), expected)

    def test_coordinated_pristine_and_thirteen_layer_history_tamper_is_rejected(self):
        value = copy.deepcopy(self.value)
        name = checker.CLASS_FIELD_FILES[2]
        value["pristine_sources"][name]["sha256"] = "0" * 64
        for group in ("policy", "byte_parser_experiment", "parameter_construction_experiment",
                      "decorator_construction_experiment", "suite_construction_experiment",
                      "match_case_construction_experiment", "function_field_construction_experiment",
                      "class_field_construction_experiment"):
            value[group][name]["original_sha256"] = "0" * 64
            value[group][name]["patched_sha256"] = "0" * 64
        value["files"][name]["sha256"] = "0" * 64
        self.reject(value, "pristine source reference")


class RuffParserLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"before {name}\n".encode() for name in checker.BYTE_PARSER_FILES}
        self.after = {name: f"after {name}\n".encode() for name in checker.BYTE_PARSER_FILES}
        self.mappings = {name: {"original_sha256": checker.digest(self.before[name]),
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.BYTE_PARSER_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.BYTE_PARSER_FILES]
        self.patch = "".join(self.sections)

    def test_exact_nine_file_reversal(self):
        self.assertEqual(checker.reverse_parser_patch(self.patch, self.after, self.mappings), self.before)

    def test_omitted_duplicate_and_extra_sections(self):
        extra = self.sections[0].replace(checker.BYTE_PARSER_FILES[0], checker.BYTE_SOURCE)
        changes = [self.patch + extra]
        for index in range(9):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_parser_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_are_exact(self):
        for name in checker.BYTE_PARSER_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), dict(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "parser source files"):
                    checker.reverse_parser_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "parser source files"):
            checker.reverse_parser_patch(self.patch, {**self.after, checker.BYTE_PARSER_SOURCE: b""}, self.mappings)

    def test_output_hash_is_checked_before_reversal(self):
        name = checker.BYTE_PARSER_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "parser output source mismatch"):
            checker.reverse_parser_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)

    def test_intermediate_hashes_are_checked_after_reversal(self):
        for name in checker.BYTE_PARSER_FILES:
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["original_sha256"] = "0" * 64
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "parser intermediate source mismatch"):
                checker.reverse_parser_patch(self.patch, self.after, mappings)

    def test_coordinated_outside_hunk_edit_still_fails_intermediate(self):
        for name in checker.BYTE_PARSER_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "parser intermediate source mismatch"):
                checker.reverse_parser_patch(self.patch, sources, mappings)

    def test_wrong_patch_order_is_not_reversible(self):
        name = checker.BYTE_PARSER_FILES[0]
        later = "".join(difflib.unified_diff(
            self.after[name].decode().splitlines(True), ["third state\n"],
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        with self.assertRaisesRegex(checker.VendorError, "hunk content mismatch"):
            checker.reverse_policy_patch(self.sections[0], {name: b"third state\n"})
        intermediate = checker.reverse_policy_patch(later, {name: b"third state\n"})
        self.assertEqual(checker.reverse_policy_patch(self.sections[0], intermediate), {name: self.before[name]})

    def test_tampered_hunks_and_non_utf8_sources(self):
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1 +2 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-before ", "-tampered ", 1),
                        self.patch.replace("+after ", "+tampered ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_parser_patch(changed, self.after, self.mappings)
        name = checker.BYTE_PARSER_FILES[0]
        sources = {**self.after, name: b"\xff\n"}
        mappings = copy.deepcopy(self.mappings)
        mappings[name]["patched_sha256"] = checker.digest(sources[name])
        with self.assertRaises(UnicodeDecodeError):
            checker.reverse_parser_patch(self.patch, sources, mappings)

    def test_checker_pipeline_uses_intermediate_policy_and_restores_union(self):
        names = json.loads((VENDOR / "provenance.json").read_bytes())["pristine_sources"]
        pristine = {name: f"pristine {name}\n".encode() for name in names}
        current = dict(pristine)
        for name in checker.POLICY_FILES:
            current[name] = f"policy {name}\n".encode()
        policy_sources = {name: current[name] for name in checker.POLICY_FILES}
        policy_patch = "".join("".join(difflib.unified_diff(
            pristine[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.POLICY_FILES)
        for name in checker.BYTE_LEXER_FILES:
            current[name] = f"lexer {name}\n".encode()
        lexer_patch = "".join("".join(difflib.unified_diff(
            pristine[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.BYTE_LEXER_FILES)
        intermediate = {name: current[name] for name in checker.BYTE_PARSER_FILES}
        current.update(self.after)
        parser_patch = "".join("".join(difflib.unified_diff(
            intermediate[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.BYTE_PARSER_FILES)
        current[checker.BYTE_PARSER_SOURCE] = b"authored parser\n"
        f2 = dict(current)
        for name in checker.ARGUMENT_FILES:
            current[name] = f"argument {name}\n".encode()
        argument_patch = "".join("".join(difflib.unified_diff(
            f2[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.ARGUMENT_FILES)
        f2_records = {name: {"bytes": len(f2[name]), "sha256": checker.digest(f2[name])}
                      for name in checker.ARGUMENT_FILES}
        f3c1 = dict(current)
        for name in checker.PARAMETER_FILES:
            current[name] = f"parameter {name}\n".encode()
        parameter_patch = "".join("".join(difflib.unified_diff(
            f3c1[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PARAMETER_FILES)
        f3c1_records = {name: {"bytes": len(f3c1[name]), "sha256": checker.digest(f3c1[name])}
                         for name in checker.PARAMETER_FILES}
        f3c2 = dict(current)
        for name in checker.DECORATOR_FILES:
            current[name] = f"decorator {name}\n".encode()
        decorator_patch = "".join("".join(difflib.unified_diff(
            f3c2[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.DECORATOR_FILES)
        f3c2_records = {name: {"bytes": len(f3c2[name]), "sha256": checker.digest(f3c2[name])}
                         for name in checker.DECORATOR_FILES}
        f3c3 = dict(current)
        for name in checker.SEQUENCE_FILES:
            current[name] = f"sequence {name}\n".encode()
        sequence_patch = "".join("".join(difflib.unified_diff(
            f3c3[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.SEQUENCE_FILES)
        f3c3_records = {name: {"bytes": len(f3c3[name]), "sha256": checker.digest(f3c3[name])}
                         for name in checker.SEQUENCE_FILES}
        f3c4 = dict(current)
        for name in checker.SUITE_FILES:
            current[name] = f"suite {name}\n".encode()
        suite_patch = "".join("".join(difflib.unified_diff(
            f3c4[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.SUITE_FILES)
        f3c4_records = {name: {"bytes": len(f3c4[name]), "sha256": checker.digest(f3c4[name])}
                         for name in checker.SUITE_FILES}
        f3c5 = dict(current)
        for name in checker.MATCH_CASE_FILES:
            current[name] = f"match-case {name}\n".encode()
        match_case_patch = "".join("".join(difflib.unified_diff(
            f3c5[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.MATCH_CASE_FILES)
        f3c5_records = {name: {"bytes": len(f3c5[name]), "sha256": checker.digest(f3c5[name])}
                         for name in checker.MATCH_CASE_FILES}
        f3c6 = dict(current)
        for name in checker.DICTIONARY_ITEM_FILES:
            current[name] = f"dictionary-item {name}\n".encode()
        dictionary_item_patch = "".join("".join(difflib.unified_diff(
            f3c6[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.DICTIONARY_ITEM_FILES)
        f3c6_records = {name: {"bytes": len(f3c6[name]), "sha256": checker.digest(f3c6[name])}
                         for name in checker.DICTIONARY_ITEM_FILES}
        f3c7 = dict(current)
        for name in checker.FUNCTION_FIELD_FILES:
            current[name] = f"function-field {name}\n".encode()
        function_field_patch = "".join("".join(difflib.unified_diff(
            f3c7[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.FUNCTION_FIELD_FILES)
        f3c7_records = {name: {"bytes": len(f3c7[name]), "sha256": checker.digest(f3c7[name])}
                         for name in checker.FUNCTION_FIELD_FILES}
        f3c8 = dict(current)
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            current[name] = f"plain-name-first-call {name}\n".encode()
        plain_name_first_call_patch = "".join("".join(difflib.unified_diff(
            f3c8[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PLAIN_NAME_FIRST_CALL_FILES)
        f3c8_records = {name: {"bytes": len(f3c8[name]), "sha256": checker.digest(f3c8[name])}
                         for name in checker.PLAIN_NAME_FIRST_CALL_FILES}
        f3c9 = dict(current)
        for name in checker.CLASS_FIELD_FILES:
            current[name] = f"class-field {name}\n".encode()
        class_field_patch = "".join("".join(difflib.unified_diff(
            f3c9[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.CLASS_FIELD_FILES)
        f3c9_records = {name: {"bytes": len(f3c9[name]), "sha256": checker.digest(f3c9[name])}
                          for name in checker.CLASS_FIELD_FILES}
        current[checker.BYTE_SOURCE] = b"authored lexer\n"
        schema13 = dict(current)
        resource_records = {name: {"bytes": len(current[name]), "sha256": checker.digest(current[name])}
                            for name in checker.RESOURCE_FILES}
        for name in checker.RESOURCE_FILES:
            current[name] = f"resource origin {name}\n".encode()
        resource_patch = "".join("".join(difflib.unified_diff(
            schema13[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.RESOURCE_FILES)
        name = checker.INDENTATION_SOURCE
        indentation_before = current[name]
        indentation_record = {"bytes": len(indentation_before), "sha256": checker.digest(indentation_before)}
        current[name] = b"eight-column tabs\n"
        indentation_patch = "".join(difflib.unified_diff(
            indentation_before.decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        schema15 = dict(current)
        barry_records = {name: {"bytes": len(current[name]), "sha256": checker.digest(current[name])}
                         for name in checker.BARRY_FILES}
        for name in checker.BARRY_FILES:
            current[name] = f"Barry compatibility {name}\n".encode()
        barry_patch = "".join("".join(difflib.unified_diff(
            schema15[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.BARRY_FILES)
        schema16 = dict(current)
        named_expression_target_records = {
            name: {"bytes": len(current[name]), "sha256": checker.digest(current[name])}
            for name in checker.NAMED_EXPRESSION_TARGET_FILES}
        for name in checker.NAMED_EXPRESSION_TARGET_FILES:
            current[name] = f"named-expression target compatibility {name}\n".encode()
        named_expression_target_patch = "".join("".join(difflib.unified_diff(
            schema16[name].decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.NAMED_EXPRESSION_TARGET_FILES)
        name = checker.PATTERN_PRODUCTION_SOURCE
        pattern_before = current[name]
        pattern_record = {"bytes": len(pattern_before), "sha256": checker.digest(pattern_before)}
        current[name] = b"restricted pattern productions\n"
        pattern_patch = "".join(difflib.unified_diff(
            pattern_before.decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        name = checker.STATEMENT_PRODUCTION_SOURCE
        statement_before = current[name]
        statement_record = {"bytes": len(statement_before), "sha256": checker.digest(statement_before)}
        current[name] = b"restricted statement productions\n"
        statement_patch = "".join(difflib.unified_diff(
            statement_before.decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        name = checker.GROUPING_PRECEDENCE_SOURCE
        grouping_before = current[name]
        grouping_record = {"bytes": len(grouping_before), "sha256": checker.digest(grouping_before)}
        current[name] = b"grouping precedence compatibility\n"
        grouping_patch = "".join(difflib.unified_diff(
            grouping_before.decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        nested_star_before = current[name]
        nested_star_record = {"bytes": len(nested_star_before), "sha256": checker.digest(nested_star_before)}
        current[name] = b"nested star expression compatibility\n"
        nested_star_patch = "".join(difflib.unified_diff(
            nested_star_before.decode().splitlines(True), current[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        reuse_before = {name: {"bytes": len(current[name]), "sha256": checker.digest(current[name])}
                        for name in checker.NATIVE_PARSER_REUSE_FILES}
        current22 = {**current, **{name: current[name] + b"synthetic reuse layer\n"
                                  for name in checker.NATIVE_PARSER_REUSE_FILES}}
        reuse_after = {name: {"bytes": len(current22[name]), "sha256": checker.digest(current22[name])}
                       for name in checker.NATIVE_PARSER_REUSE_FILES}
        reuse_patch = "".join("".join(difflib.unified_diff(
            current[name].decode().splitlines(True), current22[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.NATIVE_PARSER_REUSE_FILES)
        practical_before = {name: {"bytes": len(current22[name]), "sha256": checker.digest(current22[name])}
                            for name in checker.PRACTICAL_CONSTRUCTION_FILES}
        current23 = {**current22, **{name: current22[name] + b"synthetic practical layer\n"
                                    for name in checker.PRACTICAL_CONSTRUCTION_FILES}}
        practical_after = {name: {"bytes": len(current23[name]), "sha256": checker.digest(current23[name])}
                           for name in checker.PRACTICAL_CONSTRUCTION_FILES}
        practical_patch = "".join("".join(difflib.unified_diff(
            current22[name].decode().splitlines(True), current23[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PRACTICAL_CONSTRUCTION_FILES)
        content = {
            **current23, "provenance.json": b"{}", "upstream/Cargo.lock": b"lock\n",
            checker.PRACTICAL_CONSTRUCTION_PATCH: practical_patch.encode(),
            checker.NATIVE_PARSER_REUSE_PATCH: reuse_patch.encode(),
            "patches/ast-only-policy.patch": policy_patch.encode(),
            "patches/byte-lexer-experiment.patch": lexer_patch.encode(),
            "patches/byte-parser-experiment.patch": parser_patch.encode(),
            checker.ARGUMENT_PATCH: argument_patch.encode(),
            checker.PARAMETER_PATCH: parameter_patch.encode(),
            checker.DECORATOR_PATCH: decorator_patch.encode(),
            checker.SEQUENCE_PATCH: sequence_patch.encode(),
            checker.SUITE_PATCH: suite_patch.encode(),
            checker.MATCH_CASE_PATCH: match_case_patch.encode(),
            checker.DICTIONARY_ITEM_PATCH: dictionary_item_patch.encode(),
            checker.FUNCTION_FIELD_PATCH: function_field_patch.encode(),
            checker.PLAIN_NAME_FIRST_CALL_PATCH: plain_name_first_call_patch.encode(),
            checker.CLASS_FIELD_PATCH: class_field_patch.encode(),
            checker.RESOURCE_PATCH: resource_patch.encode(),
            checker.INDENTATION_PATCH: indentation_patch.encode(),
            checker.BARRY_PATCH: barry_patch.encode(),
            checker.NAMED_EXPRESSION_TARGET_PATCH: named_expression_target_patch.encode(),
            checker.PATTERN_PRODUCTION_PATCH: pattern_patch.encode(),
            checker.STATEMENT_PRODUCTION_PATCH: statement_patch.encode(),
            checker.GROUPING_PRECEDENCE_PATCH: grouping_patch.encode(),
            checker.NESTED_STAR_EXPRESSION_PATCH: nested_star_patch.encode(),
            **{f"crates/{name}/Cargo.toml": b"" for name in checker.LOCAL},
        }
        records = {name: {"bytes": len(data), "sha256": checker.digest(data)} for name, data in content.items()}
        provenance = {
            "practical_construction_experiment": {
                name: {"original_bytes": practical_before[name]["bytes"],
                       "original_sha256": practical_before[name]["sha256"],
                       "patched_sha256": practical_after[name]["sha256"]}
                for name in checker.PRACTICAL_CONSTRUCTION_FILES},
            "native_parser_reuse_experiment": {
                name: {"original_bytes": reuse_before[name]["bytes"],
                       "original_sha256": reuse_before[name]["sha256"],
                       "patched_sha256": reuse_after[name]["sha256"]}
                for name in checker.NATIVE_PARSER_REUSE_FILES},
            "nested_star_expression_compatibility_experiment": {
                checker.NESTED_STAR_EXPRESSION_SOURCE: {
                    "original_bytes": nested_star_record["bytes"],
                    "original_sha256": nested_star_record["sha256"],
                    "patched_sha256": checker.digest(current[checker.NESTED_STAR_EXPRESSION_SOURCE])}},
            "grouping_precedence_compatibility_experiment": {
                checker.GROUPING_PRECEDENCE_SOURCE: {
                    "original_bytes": grouping_record["bytes"],
                    "original_sha256": grouping_record["sha256"],
                    "patched_sha256": nested_star_record["sha256"]}},
            "statement_production_compatibility_experiment": {
                checker.STATEMENT_PRODUCTION_SOURCE: {
                    "original_bytes": statement_record["bytes"],
                    "original_sha256": statement_record["sha256"],
                    "patched_sha256": checker.digest(current[checker.STATEMENT_PRODUCTION_SOURCE])}},
            "pattern_production_compatibility_experiment": {
                checker.PATTERN_PRODUCTION_SOURCE: {
                    "original_bytes": pattern_record["bytes"],
                    "original_sha256": pattern_record["sha256"],
                    "patched_sha256": checker.digest(current[checker.PATTERN_PRODUCTION_SOURCE])}},
            "named_expression_target_compatibility_experiment": {
                name: {"original_bytes": named_expression_target_records[name]["bytes"],
                       "original_sha256": named_expression_target_records[name]["sha256"],
                       "patched_sha256": (grouping_record["sha256"] if name == checker.GROUPING_PRECEDENCE_SOURCE
                                          else checker.digest(current[name]))}
                for name in checker.NAMED_EXPRESSION_TARGET_FILES},
            "barry_compatibility_experiment": {
                name: {"original_bytes": barry_records[name]["bytes"],
                       "original_sha256": barry_records[name]["sha256"],
                       "patched_sha256": checker.digest(schema16[name])} for name in checker.BARRY_FILES},
            "indentation_compatibility_experiment": {
                checker.INDENTATION_SOURCE: {
                    "original_bytes": indentation_record["bytes"],
                    "original_sha256": indentation_record["sha256"],
                    "patched_sha256": checker.digest(current[checker.INDENTATION_SOURCE])}},
            "files": {name: record for name, record in records.items() if name != "provenance.json"},
            "pristine_sources": {name: {"bytes": len(data), "sha256": checker.digest(data)}
                                 for name, data in pristine.items()},
            "local_sources": {checker.BYTE_SOURCE: {}, checker.BYTE_PARSER_SOURCE: {}},
            "byte_parser_experiment": {name: {"original_sha256": checker.digest(intermediate[name]),
                                               "patched_sha256": checker.digest(f2[name])}
                                        for name in checker.BYTE_PARSER_FILES},
            "argument_construction_experiment": {
                name: {"original_sha256": checker.digest(f2[name]),
                       "patched_sha256": checker.digest(f3c1[name])} for name in checker.ARGUMENT_FILES},
            "parameter_construction_experiment": {
                name: {"original_bytes": len(f3c1[name]), "original_sha256": checker.digest(f3c1[name]),
                       "patched_sha256": checker.digest(f3c2[name])} for name in checker.PARAMETER_FILES},
            "decorator_construction_experiment": {
                name: {"original_bytes": len(f3c2[name]), "original_sha256": checker.digest(f3c2[name]),
                       "patched_sha256": checker.digest(f3c3[name])} for name in checker.DECORATOR_FILES},
            "sequence_construction_experiment": {
                name: {"original_bytes": len(f3c3[name]), "original_sha256": checker.digest(f3c3[name]),
                       "patched_sha256": checker.digest(f3c4[name])} for name in checker.SEQUENCE_FILES},
            "suite_construction_experiment": {
                name: {"original_bytes": len(f3c4[name]), "original_sha256": checker.digest(f3c4[name]),
                       "patched_sha256": checker.digest(f3c5[name])} for name in checker.SUITE_FILES},
            "match_case_construction_experiment": {
                name: {"original_bytes": len(f3c5[name]), "original_sha256": checker.digest(f3c5[name]),
                       "patched_sha256": checker.digest(f3c6[name])} for name in checker.MATCH_CASE_FILES},
            "dictionary_item_construction_experiment": {
                name: {"original_bytes": len(f3c6[name]), "original_sha256": checker.digest(f3c6[name]),
                       "patched_sha256": checker.digest(f3c7[name])} for name in checker.DICTIONARY_ITEM_FILES},
            "function_field_construction_experiment": {
                name: {"original_bytes": len(f3c7[name]), "original_sha256": checker.digest(f3c7[name]),
                       "patched_sha256": checker.digest(f3c8[name])} for name in checker.FUNCTION_FIELD_FILES},
            "plain_name_first_call_construction_experiment": {
                name: {"original_bytes": len(f3c8[name]), "original_sha256": checker.digest(f3c8[name]),
                       "patched_sha256": checker.digest(f3c9[name])} for name in checker.PLAIN_NAME_FIRST_CALL_FILES},
            "class_field_construction_experiment": {
                name: {"original_bytes": len(f3c9[name]), "original_sha256": checker.digest(f3c9[name]),
                       "patched_sha256": checker.digest(schema13[name])} for name in checker.CLASS_FIELD_FILES},
            "resource_origin_experiment": {
                name: {"original_bytes": len(schema13[name]), "original_sha256": checker.digest(schema13[name]),
                       "patched_sha256": checker.digest(schema15[name])} for name in checker.RESOURCE_FILES},
        }
        read_bytes = Path.read_bytes
        calls = []
        reverse = checker.reverse_policy_patch

        def read(path):
            return content[path.relative_to(VENDOR).as_posix()] if path.is_relative_to(VENDOR) else read_bytes(path)

        def observe(patch_text, sources):
            calls.append(set(sources))
            return reverse(patch_text, sources)

        with ExitStack() as stack:
            for context in (
                patch.object(checker, "parse_provenance", return_value=provenance),
                patch.object(checker, "validate_inventory"),
                patch.object(checker, "validate_manifest"),
                patch.object(checker, "LOCK_SHA256", checker.digest(b"lock\n")),
                patch.object(checker, "F2_PREDECESSORS", f2_records),
                patch.object(checker, "F3C1_PREDECESSORS", f3c1_records),
                patch.object(checker, "F3C2_PREDECESSORS", f3c2_records),
                patch.object(checker, "F3C3_PREDECESSORS", f3c3_records),
                patch.object(checker, "F3C4_PREDECESSORS", f3c4_records),
                patch.object(checker, "F3C5_PREDECESSORS", f3c5_records),
                patch.object(checker, "F3C6_PREDECESSORS", f3c6_records),
                patch.object(checker, "F3C7_PREDECESSORS", f3c7_records),
                patch.object(checker, "F3C8_PREDECESSORS", f3c8_records),
                patch.object(checker, "F3C9_PREDECESSORS", f3c9_records),
                patch.object(checker, "RESOURCE_PREDECESSORS", resource_records),
                patch.object(checker, "INDENTATION_PREDECESSOR", indentation_record),
                patch.object(checker, "BARRY_PREDECESSORS", barry_records),
                patch.object(checker, "NAMED_EXPRESSION_TARGET_PREDECESSORS", named_expression_target_records),
                patch.object(checker, "PATTERN_PRODUCTION_PREDECESSOR", pattern_record),
                patch.object(checker, "STATEMENT_PRODUCTION_PREDECESSOR", statement_record),
                patch.object(checker, "GROUPING_PRECEDENCE_PREDECESSOR", grouping_record),
                patch.object(checker, "NESTED_STAR_EXPRESSION_PREDECESSOR", nested_star_record),
                patch.object(checker, "NATIVE_PARSER_REUSE_PREDECESSORS", reuse_before),
                patch.object(checker, "NATIVE_PARSER_REUSE_OUTPUTS", reuse_after),
                patch.object(checker, "NATIVE_PARSER_REUSE_PATCH_SHA256", checker.digest(reuse_patch.encode())),
                patch.object(checker, "PRACTICAL_CONSTRUCTION_PREDECESSORS", practical_before),
                patch.object(checker, "PRACTICAL_CONSTRUCTION_OUTPUTS", practical_after),
                patch.object(checker, "PRACTICAL_CONSTRUCTION_PATCH_SHA256", checker.digest(practical_patch.encode())),
            ):
                stack.enter_context(context)
            validate_policy = stack.enter_context(patch.object(checker, "validate_policy"))
            stack.enter_context(patch.object(checker, "reverse_policy_patch", observe))
            stack.enter_context(patch.object(Path, "read_bytes", read))
            result = checker.check_vendor(VENDOR)
        validate_policy.assert_called_once_with(policy_sources, {name: pristine[name] for name in checker.POLICY_FILES})
        self.assertEqual(calls, [set(checker.PRACTICAL_CONSTRUCTION_FILES), set(checker.NATIVE_PARSER_REUSE_FILES), {checker.NESTED_STAR_EXPRESSION_SOURCE}, {checker.GROUPING_PRECEDENCE_SOURCE}, {checker.STATEMENT_PRODUCTION_SOURCE}, {checker.PATTERN_PRODUCTION_SOURCE}, set(checker.NAMED_EXPRESSION_TARGET_FILES), set(checker.BARRY_FILES), {checker.INDENTATION_SOURCE}, set(checker.RESOURCE_FILES), set(checker.CLASS_FIELD_FILES), set(checker.PLAIN_NAME_FIRST_CALL_FILES),
                                 set(checker.FUNCTION_FIELD_FILES),
                                 set(checker.DICTIONARY_ITEM_FILES),
                                 set(checker.MATCH_CASE_FILES),
                                 set(checker.SUITE_FILES), set(checker.SEQUENCE_FILES),
                                 set(checker.DECORATOR_FILES), set(checker.PARAMETER_FILES),
                                 set(checker.ARGUMENT_FILES), set(checker.BYTE_PARSER_FILES),
                                 set(checker.POLICY_FILES), set(checker.BYTE_LEXER_FILES)])
        self.assertEqual((result["sources"], result["pristine_sources"], result["local_sources"],
                          result["modified_upstream_sources"], result["unmodified_upstream_sources"]),
                         (67, 65, 2, 14, 51))


class RuffPracticalConstructionPatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        self.names = checker.PRACTICAL_CONSTRUCTION_FILES
        self.sources = {name: (VENDOR / name).read_bytes() for name in self.names}
        self.mappings = self.value["practical_construction_experiment"]
        self.text = (VENDOR / checker.PRACTICAL_CONSTRUCTION_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_practical_construction_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def reject_provenance(self, value):
        raw = json.dumps(value).encode()
        with patch.object(checker, "PROVENANCE_SHA256", checker.digest(raw)), self.assertRaises(checker.VendorError):
            checker.parse_provenance(raw)

    def test_canonical_ordered_diff_and_exact_six_predecessors(self):
        restored = self.reverse()
        self.assertEqual(tuple(restored), self.names)
        self.assertEqual(self.names, tuple(f"crates/ruff_python_parser/src/{name}" for name in (
            "byte.rs", "lexer.rs", "parser/expression.rs", "parser/mod.rs", "parser/statement.rs", "token_source.rs")))
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), self.sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in self.names)
        self.assertEqual(self.text, expected)
        self.assertEqual(len(self.text.encode()), 59434)
        self.assertEqual(checker.digest(self.text.encode()), checker.PRACTICAL_CONSTRUCTION_PATCH_SHA256)
        for name in self.names:
            self.assertEqual({"bytes": len(restored[name]), "sha256": checker.digest(restored[name])},
                             checker.PRACTICAL_CONSTRUCTION_PREDECESSORS[name])
            self.assertEqual({"bytes": len(self.sources[name]), "sha256": checker.digest(self.sources[name])},
                             checker.PRACTICAL_CONSTRUCTION_OUTPUTS[name])

    def test_exact_dirty_schema_twenty_two_sidecar_and_frozen_history(self):
        previous = restored_schema_twenty_two_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual({"bytes": len(raw), "sha256": checker.digest(raw)}, checker.SCHEMA_22_PROVENANCE)
        self.assertEqual(checker.digest(raw), "3794d204bbcdbb4e5449fb5c3199e910af8decbc2575782a90eb5190a0023db7")
        self.assertEqual(len(previous["files"]), 107)
        self.assertEqual(sum(r["bytes"] for r in previous["files"].values()) + len(raw), 2561612)
        patches = {n: r for n, r in previous["files"].items() if n.startswith("patches/")}
        self.assertEqual(len(patches), 22)
        self.assertEqual(patches[checker.NATIVE_PARSER_REUSE_PATCH], {
            "bytes": 33043, "sha256": "beac9914649b2a8f5c062e435740424933cc65d9011e3476e997846a7e643316"})
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        for group in previous.keys() - {"schema_version", "files", "local_sources"}:
            self.assertEqual(previous[group], self.value[group])
        for name, record in previous["files"].items():
            if name not in (*self.names, "README.md"):
                self.assertEqual(record, self.value["files"][name])
        for name, record in previous["local_sources"].items():
            for field in ("previous_sha256", "origin", "license"):
                self.assertEqual(record[field], self.value["local_sources"][name][field])

    def test_membership_and_mapping_order_are_closed(self):
        for name in self.names:
            for replacement in (None, "../escape.rs", checker.BYTE_SOURCE, "extra.rs"):
                sources = dict(self.sources)
                data = sources.pop(name)
                mappings = copy.deepcopy(self.mappings)
                record = mappings.pop(name)
                if replacement is not None:
                    sources[replacement] = data
                    mappings[replacement] = record
                with self.subTest(name=name, replacement=replacement), self.assertRaises(checker.VendorError):
                    self.reverse(sources=sources, mappings=mappings)
                self.reject_provenance({**self.value, "practical_construction_experiment": mappings})
        mappings = dict(reversed(list(self.mappings.items())))
        with self.assertRaisesRegex(checker.VendorError, "order"):
            self.reverse(mappings=mappings)
        self.reject_provenance({**self.value, "practical_construction_experiment": mappings})

    def test_every_mapping_field_and_type_is_independently_pinned(self):
        for name in self.names:
            for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                                 ("original_bytes", float(self.mappings[name]["original_bytes"])),
                                 ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                                 ("extra", None)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)
                self.reject_provenance({**self.value, "practical_construction_experiment": mappings})
            for field in self.mappings[name]:
                mappings = copy.deepcopy(self.mappings)
                del mappings[name][field]
                with self.subTest(name=name, missing=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)

    def test_rehashed_source_inventory_mapping_and_sidecar_are_not_self_proving(self):
        for name in self.names:
            for changed in (self.sources[name] + b"// outside hunks\n", self.sources[name][1:]):
                sources = {**self.sources, name: changed}
                mappings = copy.deepcopy(self.mappings)
                mappings[name]["patched_sha256"] = checker.digest(changed)
                with self.subTest(name=name), self.assertRaises(checker.VendorError):
                    self.reverse(sources=sources, mappings=mappings)
                value = copy.deepcopy(self.value)
                value["practical_construction_experiment"] = mappings
                value["files"][name] = {"bytes": len(changed), "sha256": checker.digest(changed)}
                if name in value["local_sources"]:
                    value["local_sources"][name].update(value["files"][name])
                self.reject_provenance(value)

    def test_current_inventory_sizes_and_hashes_have_independent_anchors(self):
        for name in self.names:
            for field, wrong in (("bytes", self.value["files"][name]["bytes"] + 1), ("sha256", "0" * 64)):
                value = copy.deepcopy(self.value)
                value["files"][name][field] = wrong
                if name in value["local_sources"]:
                    value["local_sources"][name][field] = wrong
                self.reject_provenance(value)

    def test_patch_order_membership_offsets_counts_and_content(self):
        sections = ["--- a/" + section for section in self.text.split("--- a/")[1:]]
        self.assertEqual(len(sections), 6)
        for index, section in enumerate(sections):
            for text in ("".join(sections[:index] + sections[index + 1:]), self.text + section):
                with self.subTest(path=self.names[index]), self.assertRaises(checker.VendorError):
                    self.reverse(text=text)
        for text in ("", self.text + sections[0], "".join(sections[1:]), "".join(reversed(sections)),
                     self.text.replace(self.names[0], "../escape.rs"),
                     self.text.replace("+++ b/", "+++ a/", 1),
                     self.text.replace("@@ -200,0 +201,11 @@", "@@ -201,0 +201,11 @@", 1),
                     self.text.replace("@@ -200,0 +201,11 @@", "@@ -200,0 +202,11 @@", 1),
                     self.text.replace("@@ -200,0 +201,11 @@", "@@ -200,0 +201,10 @@", 1),
                     self.text.replace("@@ -38,0 +39,55 @@", "@@ -39,0 +39,55 @@", 1),
                     self.text.replace("@@ -38,0 +39,55 @@", "@@ -38,0 +40,55 @@", 1),
                     self.text.replace("@@ -38,0 +39,55 @@", "@@ -38,0 +39,54 @@", 1),
                     self.text.replace("+    /// Practical-only", "+    /// Altered-only", 1)):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_equivalent_noncanonical_hunk_and_context_patch_are_rejected(self):
        text = self.text.replace("@@ -1044 +1246 @@", "@@ -1044,1 +1246,1 @@", 1)
        self.assertNotEqual(text, self.text)
        self.assertEqual(checker.reverse_policy_patch(text, self.sources), self.reverse())
        with self.assertRaisesRegex(checker.VendorError, "canonical"):
            self.reverse(text=text)
        restored = self.reverse()
        text = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), self.sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=3)) for name in self.names)
        self.assertEqual(checker.reverse_policy_patch(text, self.sources), restored)
        with self.assertRaisesRegex(checker.VendorError, "canonical"):
            self.reverse(text=text)

    def test_rehashed_artifact_and_sidecar_are_not_self_proving(self):
        value = copy.deepcopy(self.value)
        data = self.text.encode() + b"\n"
        value["files"][checker.PRACTICAL_CONSTRUCTION_PATCH] = {
            "bytes": len(data), "sha256": checker.digest(data)}
        self.reject_provenance(value)
        with self.assertRaises(checker.VendorError):
            self.reverse(text=data.decode())

    def test_overlapping_historical_outputs_cannot_track_current_inventory(self):
        for group in ("native_parser_reuse_experiment", "barry_compatibility_experiment",
                      "resource_origin_experiment", "byte_parser_experiment"):
            for name in set(self.names) & set(self.value[group]):
                value = copy.deepcopy(self.value)
                value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
                self.reject_provenance(value)
                value["practical_construction_experiment"][name]["original_sha256"] = value["files"][name]["sha256"]
                self.reject_provenance(value)

    def test_all_six_paths_are_restored_before_older_reversals(self):
        calls = []
        reverse = checker.reverse_policy_patch

        def observe(text, sources):
            calls.append(set(sources))
            # The second reversal must see schema 22, never the current outputs.
            if len(calls) == 2:
                for name in set(self.names) & set(checker.NATIVE_PARSER_REUSE_FILES):
                    self.assertEqual(checker.digest(sources[name]),
                                     checker.PRACTICAL_CONSTRUCTION_PREDECESSORS[name]["sha256"])
            if set(sources) == set(checker.BARRY_FILES):
                name = "crates/ruff_python_parser/src/parser/mod.rs"
                self.assertEqual(checker.digest(sources[name]),
                                 checker.PRACTICAL_CONSTRUCTION_PREDECESSORS[name]["sha256"])
            return reverse(text, sources)

        with patch.object(checker, "reverse_policy_patch", observe):
            result = checker.check_vendor(VENDOR)
        self.assertEqual(calls[:2], [set(self.names), set(checker.NATIVE_PARSER_REUSE_FILES)])
        self.assertEqual(len(calls), 23)
        self.assertEqual((result["files"], result["sources"], result["pristine_sources"],
                          result["modified_upstream_sources"], result["unmodified_upstream_sources"],
                          result["local_sources"]), (109, 67, 65, 14, 51, 2))


class RuffNativeParserReusePatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        self.group = "native_parser_reuse_experiment"
        self.names = checker.NATIVE_PARSER_REUSE_FILES
        schema22 = restored_schema_twenty_two_sources(self.value)
        self.sources = {name: schema22[name] if name in schema22 else (VENDOR / name).read_bytes()
                        for name in self.names}
        self.mappings = self.value[self.group]
        self.text = (VENDOR / checker.NATIVE_PARSER_REUSE_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_native_parser_reuse_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def reject_provenance(self, value):
        # Even a forged current sidecar digest must not bless layer history.
        raw = json.dumps(value).encode()
        with patch.object(checker, "PROVENANCE_SHA256", checker.digest(raw)), self.assertRaises(checker.VendorError):
            checker.parse_provenance(raw)

    def test_canonical_ordered_zero_context_diff_and_frozen_inputs(self):
        restored = self.reverse()
        self.assertEqual(tuple(restored), self.names)
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), self.sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in self.names)
        self.assertEqual(self.text, expected)
        self.assertEqual(len(self.text.encode()), 33043)
        self.assertEqual(self.names, tuple(f"crates/ruff_python_parser/src/{name}" for name in (
            "byte.rs", "lexer.rs", "lexer/byte.rs", "parser/expression.rs", "parser/statement.rs", "token_source.rs")))
        self.assertEqual(checker.digest(self.text.encode()), checker.NATIVE_PARSER_REUSE_PATCH_SHA256)
        for name in self.names:
            self.assertEqual({"bytes": len(restored[name]), "sha256": checker.digest(restored[name])},
                             checker.NATIVE_PARSER_REUSE_PREDECESSORS[name])
            self.assertEqual({"bytes": len(self.sources[name]), "sha256": checker.digest(self.sources[name])},
                             checker.NATIVE_PARSER_REUSE_OUTPUTS[name])

    def test_exact_schema_twenty_one_sidecar_and_all_old_artifacts(self):
        previous = restored_schema_twenty_one_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual({"bytes": len(raw), "sha256": checker.digest(raw)}, checker.SCHEMA_21_PROVENANCE)
        self.assertEqual(len(raw), 47026)
        self.assertEqual(checker.digest(raw), "713408121904bafe752f107dd8d1636e6cfeb46bb1eb4a291f65ef784242333e")
        self.assertEqual(len(previous["files"]), 106)
        patches = {n: r for n, r in previous["files"].items() if n.startswith("patches/")}
        self.assertEqual(len(patches), 21)
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        for group in previous.keys() - {"schema_version", "files", "local_sources"}:
            self.assertEqual(previous[group], self.value[group])
        for name, record in previous["files"].items():
            if name not in (*self.names, *checker.PRACTICAL_CONSTRUCTION_FILES, "README.md"):
                self.assertEqual(record, self.value["files"][name])
        self.assertEqual(sum(r["bytes"] for r in previous["files"].values()) + len(raw), 2498965)

    def test_membership_and_mapping_order_are_closed(self):
        for name in self.names:
            for replacement in (None, "../escape.rs", checker.POLICY_FILES[0]):
                sources = dict(self.sources)
                record = sources.pop(name)
                mappings = copy.deepcopy(self.mappings)
                metadata = mappings.pop(name)
                if replacement is not None:
                    sources[replacement] = record
                    mappings[replacement] = metadata
                with self.subTest(name=name, replacement=replacement), self.assertRaises(checker.VendorError):
                    self.reverse(sources=sources, mappings=mappings)
                value = copy.deepcopy(self.value)
                value[self.group] = mappings
                self.reject_provenance(value)
        mappings = dict(reversed(list(self.mappings.items())))
        with self.assertRaisesRegex(checker.VendorError, "order"):
            self.reverse(mappings=mappings)
        value = copy.deepcopy(self.value)
        value[self.group] = mappings
        self.reject_provenance(value)

    def test_every_mapping_field_has_independent_anchors_and_types(self):
        for name in self.names:
            for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                                 ("original_bytes", float(self.mappings[name]["original_bytes"])),
                                 ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                                 ("extra", None)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field, wrong=wrong), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)
                value = copy.deepcopy(self.value)
                value[self.group] = mappings
                self.reject_provenance(value)
            for field in self.mappings[name]:
                mappings = copy.deepcopy(self.mappings)
                del mappings[name][field]
                with self.subTest(name=name, missing=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)

    def test_source_and_coordinated_inventory_mapping_forgery(self):
        for name in self.names:
            for changed in (self.sources[name] + b"// outside hunks\n", self.sources[name][1:]):
                sources = {**self.sources, name: changed}
                mappings = copy.deepcopy(self.mappings)
                mappings[name]["patched_sha256"] = checker.digest(changed)
                with self.subTest(name=name), self.assertRaises(checker.VendorError):
                    self.reverse(sources=sources, mappings=mappings)
                value = copy.deepcopy(self.value)
                value[self.group] = mappings
                value["files"][name] = {"bytes": len(changed), "sha256": checker.digest(changed)}
                if name in value["local_sources"]:
                    value["local_sources"][name].update(value["files"][name])
                self.reject_provenance(value)

    def test_inventory_output_size_and_hash_are_independently_pinned(self):
        for name in self.names:
            for field, wrong in (("bytes", self.value["files"][name]["bytes"] + 1), ("sha256", "0" * 64)):
                value = copy.deepcopy(self.value)
                value["files"][name][field] = wrong
                if name in value["local_sources"]:
                    value["local_sources"][name][field] = wrong
                self.reject_provenance(value)

    def test_patch_membership_order_offsets_counts_and_content(self):
        sections = ["--- a/" + section for section in self.text.split("--- a/")[1:]]
        for text in ("", self.text + sections[0], "".join(sections[1:]),
                     "".join(reversed(sections)), self.text.replace(self.names[0], "../escape.rs"),
                     self.text.replace("+++ b/", "+++ a/", 1),
                     self.text.replace("@@ -59,0 +60,104 @@", "@@ -60,0 +60,104 @@", 1),
                     self.text.replace("@@ -59,0 +60,104 @@", "@@ -59,0 +61,104 @@", 1),
                     self.text.replace("@@ -59,0 +60,104 @@", "@@ -59,0 +60,103 @@", 1),
                     self.text.replace("+    Bump, Peek, Peek2", "+    Bump, Peek2, Peek", 1)):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_noncanonical_equivalent_patch_is_not_accepted(self):
        # Both forms decode the same range, but only the generated form is reviewed.
        text = self.text.replace("@@ -65 +169 @@", "@@ -65,1 +169,1 @@", 1)
        self.assertNotEqual(text, self.text)
        self.assertEqual(checker.reverse_policy_patch(text, self.sources), self.reverse())
        with self.assertRaisesRegex(checker.VendorError, "canonical"):
            self.reverse(text=text)

    def test_older_outputs_and_new_predecessors_cannot_be_rewritten_together(self):
        for group in ("resource_origin_experiment", "nested_star_expression_compatibility_experiment",
                      "statement_production_compatibility_experiment"):
            for name in set(self.names) & set(self.value[group]):
                value = copy.deepcopy(self.value)
                value[self.group][name]["original_sha256"] = "0" * 64
                value[group][name]["patched_sha256"] = "0" * 64
                self.reject_provenance(value)
                value = copy.deepcopy(self.value)
                value[group][name]["patched_sha256"] = value["files"][name]["sha256"]
                self.reject_provenance(value)

    def test_authored_history_metadata_and_pristine_map_stay_frozen(self):
        for name in self.value["local_sources"]:
            self.assertNotIn(name, self.value["pristine_sources"])
            for field, wrong in (("previous_sha256", self.mappings[name]["original_sha256"]),
                                 ("license", "Apache-2.0"), ("origin", "upstream")):
                value = copy.deepcopy(self.value)
                value["local_sources"][name][field] = wrong
                self.reject_provenance(value)
        canonical = json.dumps(self.value["pristine_sources"], sort_keys=True, separators=(",", ":")).encode()
        self.assertEqual(checker.digest(canonical), checker.PRISTINE_SHA256)

    def test_old_layers_require_schema_twenty_one_restoration_first(self):
        restored = self.reverse()
        for reverse, artifact, group, names in (
                (checker.reverse_nested_star_expression_patch, checker.NESTED_STAR_EXPRESSION_PATCH,
                 "nested_star_expression_compatibility_experiment", (checker.NESTED_STAR_EXPRESSION_SOURCE,)),
                (checker.reverse_statement_production_patch, checker.STATEMENT_PRODUCTION_PATCH,
                 "statement_production_compatibility_experiment", (checker.STATEMENT_PRODUCTION_SOURCE,)),
                (checker.reverse_resource_patch, checker.RESOURCE_PATCH,
                 "resource_origin_experiment", checker.RESOURCE_FILES)):
            text = (VENDOR / artifact).read_text()
            current = {name: (VENDOR / name).read_bytes() for name in names}
            with self.assertRaises(checker.VendorError):
                reverse(text, current, self.value[group])
            if reverse != checker.reverse_resource_patch:
                reverse(text, {name: restored[name] for name in names}, self.value[group])
        # This helper traverses every older reversal, including Barry before resource.
        restored_f2_sources(self.value)

    def test_patch_and_current_sidecar_anchors_are_independent(self):
        for missing in (False, True):
            value = copy.deepcopy(self.value)
            if missing:
                del value["files"][checker.NATIVE_PARSER_REUSE_PATCH]
            else:
                value["files"][checker.NATIVE_PARSER_REUSE_PATCH]["sha256"] = "0" * 64
            self.reject_provenance(value)
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")


class RuffNestedStarExpressionPatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        self.name = checker.NESTED_STAR_EXPRESSION_SOURCE
        self.group = "nested_star_expression_compatibility_experiment"
        self.sources = {self.name: restored_schema_twenty_one_sources(self.value)[self.name]}
        self.mappings = self.value[self.group]
        self.text = (VENDOR / checker.NESTED_STAR_EXPRESSION_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_nested_star_expression_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_exact_four_line_zero_context_delta_and_independent_pins(self):
        before = self.reverse()[self.name]
        self.assertEqual({"bytes": len(before), "sha256": checker.digest(before)},
                         {"bytes": 127069, "sha256": "7325aeedfacd8b0db61978c799b6981bf219c93a8e83c71e82d9f8714ae4ec65"})
        self.assertEqual(checker.digest(self.sources[self.name]), checker.NESTED_STAR_EXPRESSION_OUTPUT_SHA256)
        expected = "".join(difflib.unified_diff(
            before.decode().splitlines(True), self.sources[self.name].decode().splitlines(True),
            fromfile=f"a/{self.name}", tofile=f"b/{self.name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(self.text.splitlines()[2:], [
            "@@ -2780,0 +2781,4 @@",
            "+        if self.options.ast_only && parsed_expr.expr.is_starred_expr() {",
            "+            self.add_error(ParseErrorType::InvalidStarredExpressionUsage, &parsed_expr)?;",
            "+        }", "+"])
        self.assertEqual(checker.digest(self.text.encode()), checker.NESTED_STAR_EXPRESSION_PATCH_SHA256)
        self.assertEqual(self.value["grouping_precedence_compatibility_experiment"][self.name]["patched_sha256"],
                         checker.digest(before))

    def test_membership_fields_types_and_missing_records(self):
        for sources, mappings in (({}, self.mappings), (self.sources, {}),
                                  ({**self.sources, checker.BYTE_SOURCE: b""}, self.mappings),
                                  (self.sources, {checker.BYTE_SOURCE: self.mappings[self.name]})):
            with self.subTest(sources=list(sources)), self.assertRaises(checker.VendorError):
                self.reverse(sources=sources, mappings=mappings)
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 127069.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            mappings = copy.deepcopy(self.mappings)
            mappings[self.name][field] = wrong
            with self.subTest(field=field, wrong=wrong), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        for field in self.mappings[self.name]:
            mappings = copy.deepcopy(self.mappings)
            del mappings[self.name][field]
            with self.subTest(missing=field), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)

    def test_hunks_paths_offsets_counts_and_content(self):
        for text in ("", self.text + self.text,
                     self.text.replace(self.name, "../escape.rs"),
                     self.text.replace(self.name, checker.BYTE_SOURCE),
                     self.text.replace("+++ b/", "+++ a/"),
                     self.text.replace("-2780,0", "-2781,0"),
                     self.text.replace("+2781,4", "+2782,4"),
                     self.text.replace("+2781,4", "+2781,3"),
                     self.text.replace("-2780,0", "-2780,1"),
                     self.text.replace("self.options.ast_only", "!self.options.ast_only"),
                     self.text.replace("@@ -2780,0 +2781,4 @@", "@@ invalid @@")):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_outside_hunks_and_coordinated_output_mapping(self):
        sources = {self.name: self.sources[self.name] + b"// outside hunks\n"}
        with self.assertRaisesRegex(checker.VendorError, "output"):
            self.reverse(sources=sources)
        mappings = copy.deepcopy(self.mappings)
        mappings[self.name]["patched_sha256"] = checker.digest(sources[self.name])
        with self.assertRaisesRegex(checker.VendorError, "schema-20 predecessor"):
            self.reverse(sources=sources, mappings=mappings)

    def test_provenance_membership_fields_and_coordinated_pins(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        mutations = []
        changed = copy.deepcopy(self.value)
        del changed[self.group]
        mutations.append(changed)
        for mapping in (None, [], {}, {**self.mappings, checker.BYTE_SOURCE: {}}):
            changed = copy.deepcopy(self.value)
            changed[self.group] = mapping
            mutations.append(changed)
        for field, wrong in (("original_bytes", True), ("original_bytes", 127069.0),
                             ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                             ("extra", None)):
            changed = copy.deepcopy(self.value)
            changed[self.group][self.name][field] = wrong
            mutations.append(changed)
        changed = copy.deepcopy(self.value)
        del changed["files"][self.name]
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed["files"][self.name]["sha256"] = "0" * 64
        changed[self.group][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed[self.group][self.name]["original_sha256"] = "0" * 64
        changed["grouping_precedence_compatibility_experiment"][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        for changed in mutations:
            raw = json.dumps(changed).encode()
            with self.subTest(mapping=changed.get(self.group)), patch.object(
                    checker, "PROVENANCE_SHA256", checker.digest(raw)), self.assertRaises(checker.VendorError):
                checker.parse_provenance(raw)

    def test_artifact_and_sidecar_independent_pins(self):
        for missing in (False, True):
            changed = copy.deepcopy(self.value)
            if missing:
                del changed["files"][checker.NESTED_STAR_EXPRESSION_PATCH]
            else:
                changed["files"][checker.NESTED_STAR_EXPRESSION_PATCH]["sha256"] = "0" * 64
            with self.subTest(missing=missing), self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
                checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")

    def test_exact_schema_twenty_sidecar_and_twenty_artifacts(self):
        schema21 = restored_schema_twenty_one_provenance(self.value)
        previous = restored_schema_twenty_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual(len(raw), 46503)
        self.assertEqual(checker.digest(raw), "0ddf2a8620973424436b4b68baa82c108cf0e1dc997e6e092c650b04bbfd7ca6")
        patches = {n: r for n, r in previous["files"].items() if n.startswith("patches/")}
        self.assertEqual(len(patches), 20)
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        self.assertEqual(len(previous["files"]), 105)
        for group in previous.keys() - {"schema_version", "files"}:
            self.assertEqual(previous[group], schema21[group])
        for name, record in previous["files"].items():
            if name not in (self.name, "README.md"):
                self.assertEqual(record, schema21["files"][name])

    def test_grouping_requires_restored_expression_before_older_layers(self):
        text = (VENDOR / checker.GROUPING_PRECEDENCE_PATCH).read_text()
        mappings = self.value["grouping_precedence_compatibility_experiment"]
        with self.assertRaisesRegex(checker.VendorError, "output"):
            checker.reverse_grouping_precedence_patch(text, self.sources, mappings)
        restored = checker.reverse_grouping_precedence_patch(text, self.reverse(), mappings)
        self.assertEqual(checker.digest(restored[self.name]), checker.GROUPING_PRECEDENCE_PREDECESSOR["sha256"])
        restored_f2_sources(self.value)


class RuffGroupingPrecedencePatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        self.name = checker.GROUPING_PRECEDENCE_SOURCE
        self.group = "grouping_precedence_compatibility_experiment"
        self.sources = checker.reverse_nested_star_expression_patch(
            (VENDOR / checker.NESTED_STAR_EXPRESSION_PATCH).read_text(),
            {self.name: restored_schema_twenty_one_sources(self.value)[self.name]},
            self.value["nested_star_expression_compatibility_experiment"])
        self.mappings = self.value[self.group]
        self.text = (VENDOR / checker.GROUPING_PRECEDENCE_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_grouping_precedence_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_exact_five_line_zero_context_delta_and_independent_pins(self):
        before = self.reverse()[self.name]
        self.assertEqual({"bytes": len(before), "sha256": checker.digest(before)},
                         checker.GROUPING_PRECEDENCE_PREDECESSOR)
        self.assertEqual(checker.digest(self.sources[self.name]), checker.GROUPING_PRECEDENCE_OUTPUT_SHA256)
        expected = "".join(difflib.unified_diff(
            before.decode().splitlines(True), self.sources[self.name].decode().splitlines(True),
            fromfile=f"a/{self.name}", tofile=f"b/{self.name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(len(self.text.splitlines()), 8)
        self.assertIn("@@ -320,0 +321,5 @@\n", self.text)
        self.assertEqual(checker.digest(self.text.encode()), checker.GROUPING_PRECEDENCE_PATCH_SHA256)
        self.assertEqual(self.value["named_expression_target_compatibility_experiment"][self.name]["patched_sha256"],
                         checker.digest(before))

    def test_membership_fields_types_and_missing_records(self):
        for sources, mappings in (({}, self.mappings), (self.sources, {}),
                                  ({**self.sources, checker.BYTE_SOURCE: b""}, self.mappings),
                                  (self.sources, {checker.BYTE_SOURCE: self.mappings[self.name]})):
            with self.subTest(sources=list(sources)), self.assertRaises(checker.VendorError):
                self.reverse(sources=sources, mappings=mappings)
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 126787.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            mappings = copy.deepcopy(self.mappings)
            mappings[self.name][field] = wrong
            with self.subTest(field=field, wrong=wrong), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        for field in self.mappings[self.name]:
            mappings = copy.deepcopy(self.mappings)
            del mappings[self.name][field]
            with self.subTest(missing=field), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)

    def test_hunks_paths_offsets_counts_and_content(self):
        for text in ("", self.text + self.text,
                     self.text.replace(self.name, "../escape.rs"),
                     self.text.replace(self.name, checker.BYTE_SOURCE),
                     self.text.replace("+++ b/", "+++ a/"),
                     self.text.replace("-320,0", "-321,0"),
                     self.text.replace("+321,5", "+322,5"),
                     self.text.replace("+321,5", "+321,4"),
                     self.text.replace("-320,0", "-320,1"),
                     self.text.replace("false;", "true;"),
                     self.text.replace("@@ -320,0 +321,5 @@", "@@ invalid @@")):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_outside_hunks_and_coordinated_output_mapping(self):
        sources = {self.name: self.sources[self.name] + b"// outside hunks\n"}
        with self.assertRaisesRegex(checker.VendorError, "output"):
            self.reverse(sources=sources)
        mappings = copy.deepcopy(self.mappings)
        mappings[self.name]["patched_sha256"] = checker.digest(sources[self.name])
        with self.assertRaisesRegex(checker.VendorError, "schema-19 predecessor"):
            self.reverse(sources=sources, mappings=mappings)

    def test_provenance_membership_fields_and_coordinated_pins(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        mutations = []
        changed = copy.deepcopy(self.value)
        del changed[self.group]
        mutations.append(changed)
        for mapping in (None, [], {}, {**self.mappings, checker.BYTE_SOURCE: {}}):
            changed = copy.deepcopy(self.value)
            changed[self.group] = mapping
            mutations.append(changed)
        for field, wrong in (("original_bytes", True), ("original_bytes", 126787.0),
                             ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                             ("extra", None)):
            changed = copy.deepcopy(self.value)
            changed[self.group][self.name][field] = wrong
            mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed["files"][self.name]["sha256"] = "0" * 64
        changed[self.group][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed[self.group][self.name]["original_sha256"] = "0" * 64
        changed["named_expression_target_compatibility_experiment"][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        for changed in mutations:
            raw = json.dumps(changed).encode()
            with self.subTest(mapping=changed.get(self.group)), patch.object(
                    checker, "PROVENANCE_SHA256", checker.digest(raw)), self.assertRaises(checker.VendorError):
                checker.parse_provenance(raw)

    def test_artifact_and_sidecar_independent_pins(self):
        for missing in (False, True):
            changed = copy.deepcopy(self.value)
            if missing:
                del changed["files"][checker.GROUPING_PRECEDENCE_PATCH]
            else:
                changed["files"][checker.GROUPING_PRECEDENCE_PATCH]["sha256"] = "0" * 64
            with self.subTest(missing=missing), self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
                checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")

    def test_exact_schema_nineteen_sidecar_and_nineteen_artifacts(self):
        previous = restored_schema_nineteen_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual(len(raw), 45986)
        self.assertEqual(checker.digest(raw), "7050787fd37f87569cb1ea899b7f176f044bcbcebb608c062f89e9da13a24d68")
        patches = {n: r for n, r in previous["files"].items() if n.startswith("patches/")}
        self.assertEqual(len(patches), 19)
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        self.assertEqual(len(previous["files"]), 104)
        self.assertEqual(previous["pristine_sources"], self.value["pristine_sources"])
        self.assertEqual(previous["local_sources"], restored_schema_twenty_one_provenance(self.value)["local_sources"])
        for group in previous.keys() - {"schema_version", "files"}:
            self.assertEqual(previous[group], restored_schema_twenty_one_provenance(self.value)[group])

    def test_prior_named_target_barry_and_f2_require_restored_expression(self):
        sources = restored_schema_seventeen_sources(self.value)
        text = (VENDOR / checker.NAMED_EXPRESSION_TARGET_PATCH).read_text()
        mappings = self.value["named_expression_target_compatibility_experiment"]
        with self.assertRaisesRegex(checker.VendorError, "output"):
            checker.reverse_named_expression_target_patch(
                text, {**{n: sources[n] for n in checker.NAMED_EXPRESSION_TARGET_FILES}, **self.sources}, mappings)
        checker.reverse_named_expression_target_patch(
            text, {n: sources[n] for n in checker.NAMED_EXPRESSION_TARGET_FILES}, mappings)
        sources = restored_schema_sixteen_sources(self.value)
        with self.assertRaisesRegex(checker.VendorError, "Barry output"):
            checker.reverse_barry_patch((VENDOR / checker.BARRY_PATCH).read_text(),
                                       {**{n: sources[n] for n in checker.BARRY_FILES}, **self.sources},
                                       self.value["barry_compatibility_experiment"])
        sources = restored_f2_sources(self.value)
        with self.assertRaisesRegex(checker.VendorError, "parser output"):
            checker.reverse_parser_patch((VENDOR / "patches/byte-parser-experiment.patch").read_text(),
                                        {**{n: sources[n] for n in checker.BYTE_PARSER_FILES}, **self.sources},
                                        self.value["byte_parser_experiment"])


class RuffStatementProductionPatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        self.name = checker.STATEMENT_PRODUCTION_SOURCE
        self.group = "statement_production_compatibility_experiment"
        self.sources = {self.name: restored_schema_twenty_one_sources(self.value)[self.name]}
        self.mappings = self.value[self.group]
        self.text = (VENDOR / checker.STATEMENT_PRODUCTION_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_statement_production_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_canonical_one_path_delta_and_independent_pins(self):
        restored = self.reverse()
        self.assertEqual(set(restored), {self.name})
        data = restored[self.name]
        self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)},
                         checker.STATEMENT_PRODUCTION_PREDECESSOR)
        self.assertEqual(self.value["barry_compatibility_experiment"][self.name]["patched_sha256"],
                         checker.digest(data))
        self.assertEqual(checker.digest(self.sources[self.name]), checker.STATEMENT_PRODUCTION_OUTPUT_SHA256)
        expected = "".join(difflib.unified_diff(
            data.decode().splitlines(True), self.sources[self.name].decode().splitlines(True),
            fromfile=f"a/{self.name}", tofile=f"b/{self.name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(checker.digest(self.text.encode()), checker.STATEMENT_PRODUCTION_PATCH_SHA256)

    def test_membership_fields_types_and_missing_records(self):
        for replacement in (None, checker.BYTE_SOURCE, checker.PATTERN_PRODUCTION_SOURCE, "../escape.rs"):
            mappings = copy.deepcopy(self.mappings)
            record = mappings.pop(self.name)
            if replacement is not None:
                mappings[replacement] = record
            with self.subTest(replacement=replacement), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        for sources in ({}, {**self.sources, checker.BYTE_SOURCE: b""}):
            with self.subTest(sources=list(sources)), self.assertRaises(checker.VendorError):
                self.reverse(sources=sources)
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 160478.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            mappings = copy.deepcopy(self.mappings)
            mappings[self.name][field] = wrong
            with self.subTest(field=field, wrong=wrong), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        for field in self.mappings[self.name]:
            mappings = copy.deepcopy(self.mappings)
            del mappings[self.name][field]
            with self.subTest(missing=field), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)

    def test_hunks_paths_offsets_counts_content_and_order(self):
        match = re.search(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", self.text)
        self.assertIsNotNone(match)
        old, old_count, new, new_count = (int(v) if v is not None else 1 for v in match.groups())
        headers = (f"@@ -{old + 1},{old_count} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new + 1},{new_count} @@\n",
                   f"@@ -{old},{old_count + 1} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new},{new_count + 1} @@\n", "@@ invalid @@\n")
        changes = [self.text[:match.start()] + h + self.text[match.end():] for h in headers]
        end = self.text.index("@@ ", match.end())
        changes.extend(("", self.text + self.text,
                        self.text.replace(self.name, "../escape.rs"),
                        self.text.replace(self.name, checker.BYTE_SOURCE),
                        self.text.replace("+++ b/", "+++ a/", 1),
                        self.text[:end] + self.text[match.start():end] + self.text[end:],
                        self.text[:match.start()] + self.text[end:],
                        self.text[:match.start()] + self.text[end:] + self.text[match.start():end]))
        addition = next(line for line in self.text.splitlines(True)
                        if line.startswith("+") and not line.startswith("+++"))
        changes.append(self.text.replace(addition, "+// tampered\n", 1))
        removed = next(line for line in self.text.splitlines(True)
                       if line.startswith("-") and not line.startswith("---"))
        changes.append(self.text.replace(removed, "-// forged predecessor\n", 1))
        for text in changes:
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_outside_hunks_and_coordinated_output_mapping(self):
        sources = {self.name: self.sources[self.name] + b"// outside hunks\n"}
        with self.assertRaisesRegex(checker.VendorError, "output"):
            self.reverse(sources=sources)
        mappings = copy.deepcopy(self.mappings)
        mappings[self.name]["patched_sha256"] = checker.digest(sources[self.name])
        with self.assertRaisesRegex(checker.VendorError, "schema-18 predecessor"):
            self.reverse(sources=sources, mappings=mappings)

    def test_provenance_membership_fields_and_coordinated_pins(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        mutations = []
        changed = copy.deepcopy(self.value)
        del changed[self.group]
        mutations.append(changed)
        for mappings in (None, [], {}, {**self.mappings, checker.BYTE_SOURCE: {}},
                         {checker.BYTE_SOURCE: self.mappings[self.name]}):
            changed = copy.deepcopy(self.value)
            changed[self.group] = mappings
            mutations.append(changed)
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 160478.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            changed = copy.deepcopy(self.value)
            changed[self.group][self.name][field] = wrong
            mutations.append(changed)
        for field in self.mappings[self.name]:
            changed = copy.deepcopy(self.value)
            del changed[self.group][self.name][field]
            mutations.append(changed)
        changed = copy.deepcopy(self.value)
        del changed["files"][self.name]
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed["files"][self.name]["sha256"] = "0" * 64
        changed[self.group][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed[self.group][self.name]["original_sha256"] = "0" * 64
        changed["barry_compatibility_experiment"][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        for changed in mutations:
            with self.subTest(group=changed.get(self.group)), self.assertRaises(checker.VendorError):
                checker.parse_provenance(json.dumps(changed).encode())

    def test_artifact_and_sidecar_independent_pins(self):
        for missing in (False, True):
            changed = copy.deepcopy(self.value)
            if missing:
                del changed["files"][checker.STATEMENT_PRODUCTION_PATCH]
            else:
                changed["files"][checker.STATEMENT_PRODUCTION_PATCH]["sha256"] = "0" * 64
            with self.subTest(missing=missing), self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
                checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")

    def test_exact_schema_eighteen_sidecar_and_eighteen_artifacts(self):
        previous = restored_schema_eighteen_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual(len(raw), 45467)
        self.assertEqual(checker.digest(raw), "b0408dddc345742db39740a2619e16a25e215df8ead931f30564bf73c5694965")
        patches = {name: record for name, record in previous["files"].items() if name.startswith("patches/")}
        self.assertEqual(len(patches), 18)
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        self.assertEqual(len(previous["files"]), 103)
        self.assertEqual(len(previous["pristine_sources"]), 65)
        self.assertEqual(previous["local_sources"], restored_schema_twenty_one_provenance(self.value)["local_sources"])

    def test_barry_and_f2_require_restored_statement_bytes(self):
        sources = restored_schema_sixteen_sources(self.value)
        text = (VENDOR / checker.BARRY_PATCH).read_text()
        mappings = self.value["barry_compatibility_experiment"]
        with self.assertRaisesRegex(checker.VendorError, "Barry output"):
            checker.reverse_barry_patch(text, {**{n: sources[n] for n in checker.BARRY_FILES}, **self.sources}, mappings)
        checker.reverse_barry_patch(text, {n: sources[n] for n in checker.BARRY_FILES}, mappings)
        f2 = restored_f2_sources(self.value)
        with self.assertRaisesRegex(checker.VendorError, "parser output"):
            checker.reverse_parser_patch((VENDOR / "patches/byte-parser-experiment.patch").read_text(),
                                         {**f2, **self.sources}, self.value["byte_parser_experiment"])
        restored = checker.reverse_parser_patch((VENDOR / "patches/byte-parser-experiment.patch").read_text(),
                                                f2, self.value["byte_parser_experiment"])
        self.assertEqual(checker.digest(restored[self.name]), checker.POLICY_OUTPUT_SHA256[self.name])


class RuffPatternProductionPatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        self.name = checker.PATTERN_PRODUCTION_SOURCE
        self.sources = {self.name: (VENDOR / self.name).read_bytes()}
        self.group = "pattern_production_compatibility_experiment"
        self.mappings = self.value[self.group]
        self.text = (VENDOR / checker.PATTERN_PRODUCTION_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_pattern_production_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_canonical_one_path_delta_and_independent_predecessor(self):
        restored = self.reverse()
        self.assertEqual(set(restored), {self.name})
        data = restored[self.name]
        self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)},
                         checker.PATTERN_PRODUCTION_PREDECESSOR)
        self.assertEqual(self.value["byte_parser_experiment"][self.name]["patched_sha256"],
                         checker.digest(data))
        self.assertEqual(checker.digest(self.sources[self.name]), checker.PATTERN_PRODUCTION_OUTPUT_SHA256)
        expected = "".join(difflib.unified_diff(
            data.decode().splitlines(True), self.sources[self.name].decode().splitlines(True),
            fromfile=f"a/{self.name}", tofile=f"b/{self.name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(checker.digest(self.text.encode()), checker.PATTERN_PRODUCTION_PATCH_SHA256)

    def test_membership_missing_duplicate_foreign_and_unsafe_paths(self):
        for replacement in (None, checker.BYTE_SOURCE, checker.POLICY_FILES[0], "foreign.rs", "../escape.rs"):
            mappings = copy.deepcopy(self.mappings)
            record = mappings.pop(self.name)
            if replacement is not None:
                mappings[replacement] = record
            with self.subTest(replacement=replacement), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        for sources in ({}, {**self.sources, checker.BYTE_SOURCE: b""}):
            with self.subTest(sources=list(sources)), self.assertRaises(checker.VendorError):
                self.reverse(sources=sources)
        for text in ("", self.text + self.text,
                     self.text.replace(self.name, checker.BYTE_SOURCE),
                     self.text.replace(self.name, "../escape.rs"),
                     self.text.replace("+++ b/", "+++ a/", 1)):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_mapping_fields_types_and_predecessors_are_exact(self):
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 34406.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            mappings = copy.deepcopy(self.mappings)
            mappings[self.name][field] = wrong
            with self.subTest(field=field, wrong=wrong), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        for field in self.mappings[self.name]:
            mappings = copy.deepcopy(self.mappings)
            del mappings[self.name][field]
            with self.subTest(missing=field), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)

    def test_hunk_offsets_counts_content_overlap_and_missing_hunks(self):
        match = re.search(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", self.text)
        self.assertIsNotNone(match)
        old, old_count, new, new_count = (int(v) if v is not None else 1 for v in match.groups())
        headers = (f"@@ -{old + 1},{old_count} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new + 1},{new_count} @@\n",
                   f"@@ -{old},{old_count + 1} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new},{new_count + 1} @@\n",
                   "@@ invalid @@\n")
        changes = [self.text[:match.start()] + h + self.text[match.end():] for h in headers]
        end = self.text.index("@@ ", match.end())
        changes.append(self.text[:end] + self.text[match.start():end] + self.text[end:])
        changes.append(self.text[:match.start()] + self.text[end:])
        addition = next(line for line in self.text.splitlines(True)
                        if line.startswith("+") and not line.startswith("+++"))
        changes.append(self.text.replace(addition, "+// tampered\n", 1))
        for text in changes:
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_output_outside_hunks_and_forged_removed_lines(self):
        sources = {self.name: self.sources[self.name] + b"// outside hunks\n"}
        with self.assertRaisesRegex(checker.VendorError, "output"):
            self.reverse(sources=sources)
        mappings = copy.deepcopy(self.mappings)
        mappings[self.name]["patched_sha256"] = checker.digest(sources[self.name])
        with self.assertRaisesRegex(checker.VendorError, "schema-17 predecessor"):
            self.reverse(sources=sources, mappings=mappings)
        removed = next(line for line in self.text.splitlines(True)
                       if line.startswith("-") and not line.startswith("---"))
        with self.assertRaisesRegex(checker.VendorError, "schema-17 predecessor"):
            self.reverse(text=self.text.replace(removed, "-// forged predecessor\n", 1))

    def test_provenance_fields_membership_and_coordinated_edits(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        mutations = []
        changed = copy.deepcopy(self.value)
        del changed[self.group]
        mutations.append(changed)
        for mappings in (None, [], {}, {**self.mappings, checker.BYTE_SOURCE: {}},
                         {checker.BYTE_SOURCE: self.mappings[self.name]}):
            changed = copy.deepcopy(self.value)
            changed[self.group] = mappings
            mutations.append(changed)
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 34406.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            changed = copy.deepcopy(self.value)
            changed[self.group][self.name][field] = wrong
            mutations.append(changed)
        for field in self.mappings[self.name]:
            changed = copy.deepcopy(self.value)
            del changed[self.group][self.name][field]
            mutations.append(changed)
        changed = copy.deepcopy(self.value)
        del changed["files"][self.name]
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed["files"][self.name]["sha256"] = "0" * 64
        changed[self.group][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        changed = copy.deepcopy(self.value)
        changed[self.group][self.name]["original_sha256"] = "0" * 64
        changed["byte_parser_experiment"][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        for changed in mutations:
            with self.subTest(group=changed.get(self.group)), self.assertRaises(checker.VendorError):
                checker.parse_provenance(json.dumps(changed).encode())

    def test_artifact_and_sidecar_have_independent_pins(self):
        for missing in (False, True):
            changed = copy.deepcopy(self.value)
            if missing:
                del changed["files"][checker.PATTERN_PRODUCTION_PATCH]
            else:
                changed["files"][checker.PATTERN_PRODUCTION_PATCH]["sha256"] = "0" * 64
            with self.subTest(missing=missing), self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
                checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")

    def test_entire_frozen_schema_seventeen_and_seventeen_old_artifacts(self):
        previous = restored_schema_seventeen_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual(len(raw), 44955)
        self.assertEqual(checker.digest(raw), "4f13cb9c1f7d0d8eb0caaf79715cfba9d593dbe95cc606ca2c67a9ec30ff7c98")
        patches = {name: record for name, record in previous["files"].items() if name.startswith("patches/")}
        self.assertEqual(len(patches), 17)
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        self.assertEqual(len(previous["files"]), 102)
        self.assertEqual(len(previous["pristine_sources"]), 65)
        self.assertEqual(previous["local_sources"], restored_schema_twenty_one_provenance(self.value)["local_sources"])

    def test_f2_requires_restored_pattern_bytes(self):
        sources = restored_f2_sources(self.value)
        text = (VENDOR / "patches/byte-parser-experiment.patch").read_text()
        mappings = self.value["byte_parser_experiment"]
        with self.assertRaisesRegex(checker.VendorError, "parser output"):
            checker.reverse_parser_patch(text, {**sources, **self.sources}, mappings)
        restored = checker.reverse_parser_patch(text, sources, mappings)
        self.assertEqual(checker.digest(restored[self.name]), checker.POLICY_OUTPUT_SHA256[self.name])
        with self.assertRaises(checker.VendorError):
            self.reverse(sources={self.name: restored[self.name]})


class RuffNamedExpressionTargetPatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        historical = restored_schema_seventeen_sources(self.value)
        self.sources = {name: historical[name] for name in checker.NAMED_EXPRESSION_TARGET_FILES}
        self.mappings = self.value["named_expression_target_compatibility_experiment"]
        self.text = (VENDOR / checker.NAMED_EXPRESSION_TARGET_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_named_expression_target_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_canonical_patch_and_two_independent_predecessors(self):
        restored = self.reverse()
        self.assertEqual(len(restored), 2)
        expected = ""
        for name in checker.NAMED_EXPRESSION_TARGET_FILES:
            data = restored[name]
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)},
                             checker.NAMED_EXPRESSION_TARGET_PREDECESSORS[name])
            self.assertEqual(checker.digest(self.sources[name]), checker.NAMED_EXPRESSION_TARGET_OUTPUT_SHA256[name])
            self.assertEqual(self.value["barry_compatibility_experiment"][name]["patched_sha256"],
                             checker.digest(data))
            expected += "".join(difflib.unified_diff(
                data.decode().splitlines(True), self.sources[name].decode().splitlines(True),
                fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(checker.digest(self.text.encode()), checker.NAMED_EXPRESSION_TARGET_PATCH_SHA256)

    def test_membership_missing_duplicate_foreign_and_unsafe_paths(self):
        sections = ["--- a/" + part for part in self.text.split("--- a/")[1:]]
        for name in checker.NAMED_EXPRESSION_TARGET_FILES:
            for replacement in (None, checker.BYTE_SOURCE, "../escape.rs"):
                mappings = copy.deepcopy(self.mappings)
                record = mappings.pop(name)
                if replacement is not None:
                    mappings[replacement] = record
                with self.subTest(name=name, replacement=replacement), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)
            with self.assertRaises(checker.VendorError):
                self.reverse(sources={n: data for n, data in self.sources.items() if n != name})
        for index, section in enumerate(sections):
            for text in ("".join(sections[:index] + sections[index + 1:]), self.text + section):
                with self.subTest(section=index), self.assertRaises(checker.VendorError):
                    self.reverse(text=text)
        with self.assertRaises(checker.VendorError):
            self.reverse(mappings={**self.mappings, checker.BYTE_SOURCE: {}})
        with self.assertRaises(checker.VendorError):
            self.reverse(sources={**self.sources, checker.BYTE_SOURCE: b""})
        for text in ("", self.text + self.text,
                     self.text.replace(checker.NAMED_EXPRESSION_TARGET_FILES[0], checker.BYTE_SOURCE),
                     self.text.replace(checker.NAMED_EXPRESSION_TARGET_FILES[0], "../escape.rs"),
                     self.text.replace("+++ b/", "+++ a/", 1)):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_mapping_fields_types_and_predecessors_are_exact(self):
        for name in checker.NAMED_EXPRESSION_TARGET_FILES:
            for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                                 ("original_bytes", float(checker.NAMED_EXPRESSION_TARGET_PREDECESSORS[name]["bytes"])),
                                 ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                                 ("extra", None)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)
            for field in self.mappings[name]:
                mappings = copy.deepcopy(self.mappings)
                del mappings[name][field]
                with self.subTest(name=name, missing=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)

    def test_hunk_offsets_counts_content_and_overlap(self):
        match = re.search(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", self.text)
        self.assertIsNotNone(match)
        old, old_count, new, new_count = (int(v) if v is not None else 1 for v in match.groups())
        headers = (f"@@ -{old + 1},{old_count} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new + 1},{new_count} @@\n",
                   f"@@ -{old},{old_count + 1} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new},{new_count + 1} @@\n",
                   "@@ invalid @@\n")
        changes = [self.text[:match.start()] + h + self.text[match.end():] for h in headers]
        end = self.text.index("@@ ", match.end())
        changes.append(self.text[:end] + self.text[match.start():end] + self.text[end:])
        addition = next(line for line in self.text.splitlines(True)
                        if line.startswith("+") and not line.startswith("+++"))
        changes.append(self.text.replace(addition, "+// tampered\n", 1))
        for text in changes:
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_output_and_outside_hunk_edits_and_forged_predecessors(self):
        for name in checker.NAMED_EXPRESSION_TARGET_FILES:
            sources = {**self.sources, name: self.sources[name] + b"// outside hunks\n"}
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "output"):
                self.reverse(sources=sources)
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "schema-16 predecessor"):
                self.reverse(sources=sources, mappings=mappings)
        removed = next(line for line in self.text.splitlines(True)
                       if line.startswith("-") and not line.startswith("---"))
        with self.assertRaisesRegex(checker.VendorError, "schema-16 predecessor"):
            self.reverse(text=self.text.replace(removed, "-// forged predecessor\n", 1))

    def test_provenance_fields_membership_and_coordinated_edits(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        group = "named_expression_target_compatibility_experiment"
        mutations = []
        changed = copy.deepcopy(self.value)
        del changed[group]
        mutations.append(changed)
        for mappings in (None, [], {}, {**self.mappings, checker.BYTE_SOURCE: {}}):
            changed = copy.deepcopy(self.value)
            changed[group] = mappings
            mutations.append(changed)
        for name in checker.NAMED_EXPRESSION_TARGET_FILES:
            for replacement in (None, checker.BYTE_SOURCE, "foreign.rs", "../escape.rs"):
                changed = copy.deepcopy(self.value)
                record = changed[group].pop(name)
                if replacement is not None:
                    changed[group][replacement] = record
                mutations.append(changed)
            for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                                 ("original_bytes", float(checker.NAMED_EXPRESSION_TARGET_PREDECESSORS[name]["bytes"])),
                                 ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                                 ("extra", None)):
                changed = copy.deepcopy(self.value)
                changed[group][name][field] = wrong
                mutations.append(changed)
            for field in self.mappings[name]:
                changed = copy.deepcopy(self.value)
                del changed[group][name][field]
                mutations.append(changed)
            changed = copy.deepcopy(self.value)
            del changed["files"][name]
            mutations.append(changed)
            changed = copy.deepcopy(self.value)
            changed["files"][name]["sha256"] = "0" * 64
            changed[group][name]["patched_sha256"] = "0" * 64
            mutations.append(changed)
            changed = copy.deepcopy(self.value)
            changed[group][name]["original_sha256"] = "0" * 64
            changed["barry_compatibility_experiment"][name]["patched_sha256"] = "0" * 64
            mutations.append(changed)
        for changed in mutations:
            with self.subTest(group=changed.get(group)), self.assertRaises(checker.VendorError):
                checker.parse_provenance(json.dumps(changed).encode())

    def test_artifact_and_sidecar_have_independent_pins(self):
        for missing in (False, True):
            changed = copy.deepcopy(self.value)
            if missing:
                del changed["files"][checker.NAMED_EXPRESSION_TARGET_PATCH]
            else:
                changed["files"][checker.NAMED_EXPRESSION_TARGET_PATCH]["sha256"] = "0" * 64
            with self.subTest(missing=missing), self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
                checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")

    def test_entire_schema_sixteen_checkpoint_and_old_artifacts_are_preserved(self):
        previous = restored_schema_sixteen_provenance(self.value)
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual(len(raw), 44151)
        self.assertEqual(checker.digest(raw), "4af0ee22d0e9e148d08480262eaa61b32cb29b72ae2d9cf000429356e66d68d9")
        patches = {name: record for name, record in previous["files"].items() if name.startswith("patches/")}
        self.assertEqual(len(patches), 16)
        for name, record in patches.items():
            data = (VENDOR / name).read_bytes()
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, record)
        self.assertEqual(len(previous["files"]), 101)

    def test_barry_requires_restored_schema_sixteen_inputs(self):
        historical = restored_schema_eighteen_sources(self.value)
        sources = {name: historical[name] for name in checker.BARRY_FILES}
        text = (VENDOR / checker.BARRY_PATCH).read_text()
        mappings = self.value["barry_compatibility_experiment"]
        with self.assertRaisesRegex(checker.VendorError, "Barry output"):
            checker.reverse_barry_patch(text, sources, mappings)
        sources.update(self.reverse())
        restored = checker.reverse_barry_patch(text, sources, mappings)
        for name, data in restored.items():
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, checker.BARRY_PREDECESSORS[name])


class RuffBarryPatchTests(unittest.TestCase):
    def setUp(self):
        self.raw = (VENDOR / "provenance.json").read_bytes()
        self.value = json.loads(self.raw)
        restored = restored_schema_sixteen_sources(self.value)
        self.sources = {name: restored[name] for name in checker.BARRY_FILES}
        self.mappings = self.value["barry_compatibility_experiment"]
        self.text = (VENDOR / checker.BARRY_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_barry_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_canonical_patch_and_four_independent_predecessors(self):
        restored = self.reverse()
        self.assertEqual(len(restored), 4)
        expected = ""
        for name in checker.BARRY_FILES:
            data = restored[name]
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)},
                             checker.BARRY_PREDECESSORS[name])
            self.assertEqual(checker.digest(self.sources[name]), checker.BARRY_OUTPUT_SHA256[name])
            expected += "".join(difflib.unified_diff(
                data.decode().splitlines(True), self.sources[name].decode().splitlines(True),
                fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(checker.digest(self.text.encode()), checker.BARRY_PATCH_SHA256)

    def test_membership_missing_duplicate_foreign_and_unsafe_patch_paths(self):
        sections = ["--- a/" + part for part in self.text.split("--- a/")[1:]]
        for name in checker.BARRY_FILES:
            for replacement in (None, checker.BYTE_SOURCE, "../escape.rs"):
                mappings = copy.deepcopy(self.mappings)
                record = mappings.pop(name)
                if replacement is not None:
                    mappings[replacement] = record
                with self.subTest(name=name, replacement=replacement), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)
            sources = dict(self.sources)
            del sources[name]
            with self.assertRaises(checker.VendorError):
                self.reverse(sources=sources)
        for index, section in enumerate(sections):
            for text in ("".join(sections[:index] + sections[index + 1:]), self.text + section):
                with self.subTest(section=index), self.assertRaises(checker.VendorError):
                    self.reverse(text=text)
        with self.assertRaises(checker.VendorError):
            self.reverse(mappings={**self.mappings, checker.BYTE_SOURCE: {}})
        with self.assertRaises(checker.VendorError):
            self.reverse(sources={**self.sources, checker.BYTE_SOURCE: b""})
        for text in ("", self.text + self.text,
                     self.text.replace(checker.BARRY_FILES[0], checker.BYTE_SOURCE),
                     self.text.replace(checker.BARRY_FILES[0], "../escape.rs"),
                     self.text.replace("+++ b/", "+++ a/", 1)):
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_mapping_fields_types_and_predecessors_are_exact(self):
        for name in checker.BARRY_FILES:
            for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                                 ("original_bytes", float(checker.BARRY_PREDECESSORS[name]["bytes"])),
                                 ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                                 ("extra", None)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)
            for field in self.mappings[name]:
                mappings = copy.deepcopy(self.mappings)
                del mappings[name][field]
                with self.subTest(name=name, missing=field), self.assertRaises(checker.VendorError):
                    self.reverse(mappings=mappings)

    def test_hunk_offsets_counts_content_and_overlap(self):
        match = re.search(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", self.text)
        self.assertIsNotNone(match)
        old, old_count, new, new_count = (int(v) if v is not None else 1 for v in match.groups())
        headers = (f"@@ -{old + 1},{old_count} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new + 1},{new_count} @@\n",
                   f"@@ -{old},{old_count + 1} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new},{new_count + 1} @@\n",
                   "@@ invalid @@\n")
        changes = [self.text[:match.start()] + h + self.text[match.end():] for h in headers]
        end = self.text.index("@@ ", match.end())
        changes.append(self.text[:end] + self.text[match.start():end] + self.text[end:])
        addition = next(line for line in self.text.splitlines(True)
                        if line.startswith("+") and not line.startswith("+++"))
        changes.append(self.text.replace(addition, "+// tampered\n", 1))
        for text in changes:
            with self.subTest(text=text[:100]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_outside_hunk_edits_and_forged_removed_lines_fail_restored_pin(self):
        for name in checker.BARRY_FILES:
            sources = {**self.sources, name: self.sources[name] + b"// outside hunks\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "schema-15 predecessor"):
                self.reverse(sources=sources, mappings=mappings)
        removed = next(line for line in self.text.splitlines(True)
                       if line.startswith("-") and not line.startswith("---"))
        with self.assertRaisesRegex(checker.VendorError, "schema-15 predecessor"):
            self.reverse(text=self.text.replace(removed, "-// forged predecessor\n", 1))

    def test_provenance_fields_membership_and_coordinated_edits(self):
        self.assertEqual(checker.parse_provenance(self.raw), self.value)
        mutations = []
        changed = copy.deepcopy(self.value)
        del changed["barry_compatibility_experiment"]
        mutations.append(changed)
        for group in (None, [], {}, {**self.mappings, checker.BYTE_SOURCE: {}}):
            changed = copy.deepcopy(self.value)
            changed["barry_compatibility_experiment"] = group
            mutations.append(changed)
        for name in checker.BARRY_FILES:
            for replacement in (None, checker.BYTE_SOURCE, "foreign.rs"):
                changed = copy.deepcopy(self.value)
                record = changed["barry_compatibility_experiment"].pop(name)
                if replacement is not None:
                    changed["barry_compatibility_experiment"][replacement] = record
                mutations.append(changed)
            for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                                 ("original_bytes", float(checker.BARRY_PREDECESSORS[name]["bytes"])),
                                 ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64),
                                 ("extra", None)):
                changed = copy.deepcopy(self.value)
                changed["barry_compatibility_experiment"][name][field] = wrong
                mutations.append(changed)
            changed = copy.deepcopy(self.value)
            changed["files"][name]["sha256"] = "0" * 64
            changed["barry_compatibility_experiment"][name]["patched_sha256"] = "0" * 64
            mutations.append(changed)
        for changed in mutations:
            with self.subTest(group=changed.get("barry_compatibility_experiment")), self.assertRaises(checker.VendorError):
                checker.parse_provenance(json.dumps(changed).encode())

    def test_artifact_and_sidecar_have_independent_pins(self):
        changed = copy.deepcopy(self.value)
        changed["files"][checker.BARRY_PATCH]["sha256"] = "0" * 64
        with self.assertRaisesRegex(checker.VendorError, "reviewed patch hash"):
            checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(self.raw + b"\n")

    def test_entire_schema_fifteen_checkpoint_is_preserved(self):
        previous = restored_schema_sixteen_provenance(self.value)
        del previous["barry_compatibility_experiment"]
        del previous["files"][checker.BARRY_PATCH]
        previous["schema_version"] = 15
        previous["files"].update(checker.BARRY_PREDECESSORS)
        previous["files"]["README.md"] = {
            "bytes": 31469, "sha256": "046ed33027ea5f6f37d7c9a560b7c05bca8f50f025ed51847c24ad2974c3221d"}
        raw = (json.dumps(previous, indent=2, sort_keys=True) + "\n").encode()
        self.assertEqual(checker.digest(raw), "8f29df6cd5ac85dc40b0112308ba6c765714957a7ee2c092993ebcbd729e8de4")
        for name, record in previous["files"].items():
            if name.startswith("patches/"):
                self.assertEqual(checker.digest((VENDOR / name).read_bytes()), record["sha256"])
        self.assertEqual(len(previous["files"]), 100)


class RuffIndentationPatchTests(unittest.TestCase):
    def setUp(self):
        self.value = json.loads((VENDOR / "provenance.json").read_bytes())
        self.name = checker.INDENTATION_SOURCE
        self.sources = {self.name: (VENDOR / self.name).read_bytes()}
        self.mappings = self.value["indentation_compatibility_experiment"]
        self.text = (VENDOR / checker.INDENTATION_PATCH).read_text()

    def reverse(self, text=None, sources=None, mappings=None):
        return checker.reverse_indentation_patch(
            self.text if text is None else text,
            self.sources if sources is None else sources,
            self.mappings if mappings is None else mappings)

    def test_canonical_patch_and_independent_predecessor(self):
        restored = self.reverse()
        data = restored[self.name]
        self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)},
                         checker.INDENTATION_PREDECESSOR)
        self.assertEqual(self.value["byte_lexer_experiment"][self.name]["patched_sha256"],
                         checker.INDENTATION_PREDECESSOR["sha256"])
        expected = "".join(difflib.unified_diff(
            data.decode().splitlines(True), self.sources[self.name].decode().splitlines(True),
            fromfile=f"a/{self.name}", tofile=f"b/{self.name}", n=0))
        self.assertEqual(self.text, expected)
        self.assertEqual(checker.digest(self.text.encode()), checker.INDENTATION_PATCH_SHA256)

    def test_missing_duplicate_foreign_path_and_header(self):
        for text in ("", self.text + self.text,
                     self.text.replace(self.name, checker.BYTE_SOURCE),
                     self.text.replace("+++ b/", "+++ a/", 1),
                     self.text.replace("--- a/", "--- /", 1)):
            with self.subTest(text=text[:120]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)
        for sources in ({}, {**self.sources, checker.BYTE_SOURCE: b""}):
            with self.subTest(sources=list(sources)), self.assertRaises(checker.VendorError):
                self.reverse(sources=sources)

    def test_hunk_offsets_counts_content_and_overlap(self):
        match = re.search(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", self.text)
        self.assertIsNotNone(match)
        old, old_count, new, new_count = (int(v) if v is not None else 1 for v in match.groups())
        headers = (f"@@ -{old + 1},{old_count} +{new},{new_count} @@\n",
                   f"@@ -{old},{old_count} +{new + 1},{new_count} @@\n",
                   f"@@ -{old},{old_count + 1} +{new},{new_count} @@\n",
                   "@@ invalid @@\n")
        changes = [self.text[:match.start()] + h + self.text[match.end():] for h in headers]
        hunk = self.text[match.start():].split("@@ ", 2)
        first_hunk = "@@ " + hunk[1]
        changes.append(self.text[:match.start()] + first_hunk + self.text[match.start():])
        addition = next(line for line in self.text.splitlines(True)
                        if line.startswith("+") and not line.startswith("+++"))
        changes.append(self.text.replace(addition, "+// tampered\n", 1))
        for text in changes:
            with self.subTest(text=text[:120]), self.assertRaises(checker.VendorError):
                self.reverse(text=text)

    def test_mapping_and_restored_bytes_are_not_self_proving(self):
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_bytes", 5229.0), ("original_sha256", "0" * 64),
                             ("patched_sha256", "0" * 64), ("extra", None)):
            mappings = copy.deepcopy(self.mappings)
            mappings[self.name][field] = wrong
            with self.subTest(field=field, wrong=wrong), self.assertRaises(checker.VendorError):
                self.reverse(mappings=mappings)
        sources = {self.name: self.sources[self.name] + b"// outside hunk\n"}
        mappings = copy.deepcopy(self.mappings)
        mappings[self.name]["patched_sha256"] = checker.digest(sources[self.name])
        with self.assertRaisesRegex(checker.VendorError, "schema-14 predecessor"):
            self.reverse(sources=sources, mappings=mappings)
        removed = next(line for line in self.text.splitlines(True)
                       if line.startswith("-") and not line.startswith("---"))
        with self.assertRaisesRegex(checker.VendorError, "schema-14 predecessor"):
            self.reverse(text=self.text.replace(removed, "-// forged predecessor\n", 1))

    def test_provenance_membership_mapping_patch_and_pin(self):
        raw, value = schema_fourteen_fixture(self)
        self.assertEqual(checker.parse_provenance(raw), value)
        mutations = []
        changed = copy.deepcopy(value)
        del changed["indentation_compatibility_experiment"]
        mutations.append(changed)
        for replacement in ({}, {checker.BYTE_SOURCE: self.mappings[self.name]},
                            {**self.mappings, checker.BYTE_SOURCE: {}}):
            changed = copy.deepcopy(value)
            changed["indentation_compatibility_experiment"] = replacement
            mutations.append(changed)
        for field, wrong in (("original_bytes", 0), ("original_bytes", True),
                             ("original_sha256", "0" * 64), ("patched_sha256", "0" * 64)):
            changed = copy.deepcopy(value)
            changed["indentation_compatibility_experiment"][self.name][field] = wrong
            mutations.append(changed)
        for missing in (False, True):
            changed = copy.deepcopy(value)
            if missing:
                del changed["files"][checker.INDENTATION_PATCH]
            else:
                changed["files"][checker.INDENTATION_PATCH]["sha256"] = "0" * 64
            mutations.append(changed)
        changed = copy.deepcopy(value)
        changed["files"][self.name]["sha256"] = "0" * 64
        changed["indentation_compatibility_experiment"][self.name]["patched_sha256"] = "0" * 64
        mutations.append(changed)
        for changed in mutations:
            with self.subTest(changed=changed["files"].get(checker.INDENTATION_PATCH)), \
                    self.assertRaises(checker.VendorError):
                checker.parse_provenance(json.dumps(changed).encode())
        with self.assertRaisesRegex(checker.VendorError, "provenance digest"):
            checker.parse_provenance(raw + b"\n")


class RuffResourceLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"schema13 {name}\n".encode() for name in checker.RESOURCE_FILES}
        self.after = {name: f"observed {name}\n".encode() for name in checker.RESOURCE_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)} for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": len(data), "original_sha256": checker.digest(data),
                                "patched_sha256": checker.digest(self.after[name])} for name, data in self.before.items()}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.RESOURCE_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "RESOURCE_PREDECESSORS", self.records)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_exact_six_file_reversal(self):
        self.assertEqual(len(checker.RESOURCE_FILES), 6)
        self.assertEqual(checker.reverse_resource_patch(self.patch, self.after, self.mappings), self.before)

    def test_membership_hunks_and_predecessors_are_independent(self):
        for name in checker.RESOURCE_FILES:
            with self.subTest(name=name), self.assertRaises(checker.VendorError):
                checker.reverse_resource_patch(self.patch, {n: b for n, b in self.after.items() if n != name}, self.mappings)
            for field, wrong in (("original_bytes", True), ("original_bytes", 0), ("original_sha256", "0" * 64),
                                 ("patched_sha256", "0" * 64), ("extra", 0)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaises(checker.VendorError):
                    checker.reverse_resource_patch(self.patch, self.after, mappings)
        for changed in ("".join(self.sections[1:]), self.patch + self.sections[0],
                        self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("-schema13", "-forged", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_resource_patch(changed, self.after, self.mappings)

    def test_outside_hunk_changes_cannot_rebase_predecessors(self):
        name = checker.RESOURCE_FILES[0]
        after = {**self.after, name: self.after[name] + b"extra\n"}
        mappings = copy.deepcopy(self.mappings)
        mappings[name]["patched_sha256"] = checker.digest(after[name])
        with self.assertRaisesRegex(checker.VendorError, "schema-13 predecessor"):
            checker.reverse_resource_patch(self.patch, after, mappings)


class RuffResourcePatchTests(unittest.TestCase):
    def test_cursor_predecessor_retains_the_frozen_lexer_layer(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        name = "crates/ruff_python_parser/src/lexer/cursor.rs"
        record = checker.RESOURCE_PREDECESSORS[name]
        self.assertEqual(record, {"bytes": 6402, "sha256":
            "944e7dda4765d66159fb926e3b2e60d276dc1b1749ccfbff0e478f1195bf03f7"})
        self.assertEqual(provenance["resource_origin_experiment"][name]["original_sha256"], record["sha256"])
        self.assertEqual(provenance["byte_lexer_experiment"][name]["patched_sha256"], record["sha256"])
        self.assertNotEqual(provenance["pristine_sources"][name], record)

    def test_canonical_patch_restores_frozen_schema_thirteen(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        historical = restored_schema_fifteen_sources(provenance)
        sources = {name: historical[name] for name in checker.RESOURCE_FILES}
        text = (VENDOR / checker.RESOURCE_PATCH).read_text()
        restored = checker.reverse_resource_patch(text, sources, provenance["resource_origin_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.RESOURCE_FILES)
        self.assertEqual(text, expected)
        self.assertEqual(checker.digest(text.encode()), checker.RESOURCE_PATCH_SHA256)
        for name, data in restored.items():
            self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, checker.RESOURCE_PREDECESSORS[name])

    def test_provenance_cannot_skip_rebase_or_expand_resource_layer(self):
        raw, value = schema_fourteen_fixture(self)
        self.assertEqual(checker.parse_provenance(raw), value)
        for name in checker.RESOURCE_FILES:
            for field, wrong in (("original_bytes", True), ("original_bytes", 0), ("original_sha256", "0" * 64),
                                 ("patched_sha256", "0" * 64), ("extra", None)):
                changed = copy.deepcopy(value)
                changed["resource_origin_experiment"][name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaises(checker.VendorError):
                    checker.parse_provenance(json.dumps(changed).encode())
            changed = copy.deepcopy(value)
            del changed["resource_origin_experiment"][name]
            with self.assertRaisesRegex(checker.VendorError, "unexpected resource_origin_experiment files"):
                checker.parse_provenance(json.dumps(changed).encode())
        changed = copy.deepcopy(value)
        changed["resource_origin_experiment"]["extra.rs"] = {}
        with self.assertRaisesRegex(checker.VendorError, "unexpected resource_origin_experiment files"):
            checker.parse_provenance(json.dumps(changed).encode())


class RuffArgumentLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F2 {name}\n".encode() for name in checker.ARGUMENT_FILES}
        self.after = {name: f"F3c1 {name}\n".encode() for name in checker.ARGUMENT_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.ARGUMENT_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.ARGUMENT_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F2_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_includes_authored_evolution(self):
        self.assertEqual(checker.reverse_argument_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        changes.append(self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_argument_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.ARGUMENT_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "argument source files"):
                    checker.reverse_argument_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "argument source files"):
            checker.reverse_argument_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_mapping_cannot_redefine_f2(self):
        for name in checker.ARGUMENT_FILES:
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["original_sha256"] = "0" * 64
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "argument F2 mapping"):
                checker.reverse_argument_patch(self.patch, self.after, mappings)

    def test_exact_predecessor_byte_counts_are_checked(self):
        for name in checker.ARGUMENT_FILES:
            records = copy.deepcopy(self.records)
            records[name]["bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F2_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "argument F2 predecessor"):
                checker.reverse_argument_patch(self.patch, self.after, self.mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.ARGUMENT_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "argument F2 predecessor"):
                checker.reverse_argument_patch(self.patch, sources, mappings)

    def test_wrong_layer_order_rejects_current_f3_input_to_f2(self):
        with self.assertRaisesRegex(checker.VendorError, "parser output source mismatch"):
            sources = {name: b"F2 source\n" for name in checker.BYTE_PARSER_FILES}
            mappings = {name: {"original_sha256": "0" * 64, "patched_sha256": checker.digest(data)}
                        for name, data in sources.items()}
            sources.update({name: self.after[name] for name in checker.ARGUMENT_FILES if name in sources})
            checker.reverse_parser_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.ARGUMENT_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "argument output source mismatch"):
            checker.reverse_argument_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F2 ", "-forged ", 1),
                        self.patch.replace("+F3c1 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_argument_patch(changed, self.after, self.mappings)


class RuffParameterLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c1 {name}\n".encode() for name in checker.PARAMETER_FILES}
        self.after = {name: f"F3c2 {name}\n".encode() for name in checker.PARAMETER_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.PARAMETER_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PARAMETER_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C1_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_parameter_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_parameter_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.PARAMETER_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "parameter source files"):
                    checker.reverse_parameter_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "parameter source files"):
            checker.reverse_parameter_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.PARAMETER_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "parameter F3c1 mapping"):
                    checker.reverse_parameter_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.PARAMETER_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C1_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "parameter F3c1 predecessor"):
                checker.reverse_parameter_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.PARAMETER_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "parameter F3c1 predecessor"):
                checker.reverse_parameter_patch(self.patch, sources, mappings)

    def test_fifth_layer_must_be_reversed_before_fourth(self):
        sources = {name: b"F3c1 argument output\n" for name in checker.ARGUMENT_FILES}
        mappings = {name: {"original_sha256": checker.F2_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.PARAMETER_FILES if name in sources})
        with self.assertRaisesRegex(checker.VendorError, "argument output source mismatch"):
            checker.reverse_argument_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.PARAMETER_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "parameter output source mismatch"):
            checker.reverse_parameter_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c1 ", "-forged ", 1),
                        self.patch.replace("+F3c2 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_parameter_patch(changed, self.after, self.mappings)


class RuffDecoratorLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c2 {name}\n".encode() for name in checker.DECORATOR_FILES}
        self.after = {name: f"F3c3 {name}\n".encode() for name in checker.DECORATOR_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.DECORATOR_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.DECORATOR_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C2_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_decorator_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_decorator_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.DECORATOR_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "decorator source files"):
                    checker.reverse_decorator_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "decorator source files"):
            checker.reverse_decorator_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.DECORATOR_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "decorator F3c2 mapping"):
                    checker.reverse_decorator_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.DECORATOR_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C2_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "decorator F3c2 predecessor"):
                checker.reverse_decorator_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.DECORATOR_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "decorator F3c2 predecessor"):
                checker.reverse_decorator_patch(self.patch, sources, mappings)

    def test_sixth_layer_must_be_reversed_before_fifth(self):
        mappings = {name: {"original_bytes": checker.F3C1_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C1_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in self.before.items()}
        with self.assertRaisesRegex(checker.VendorError, "parameter output source mismatch"):
            checker.reverse_parameter_patch("", self.after, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.DECORATOR_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "decorator output source mismatch"):
            checker.reverse_decorator_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c2 ", "-forged ", 1),
                        self.patch.replace("+F3c3 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_decorator_patch(changed, self.after, self.mappings)


class RuffSequenceLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c3 {name}\n".encode() for name in checker.SEQUENCE_FILES}
        self.after = {name: f"F3c4 {name}\n".encode() for name in checker.SEQUENCE_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.SEQUENCE_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.SEQUENCE_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C3_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_sequence_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_sequence_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.SEQUENCE_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "sequence source files"):
                    checker.reverse_sequence_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "sequence source files"):
            checker.reverse_sequence_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.SEQUENCE_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "sequence F3c3 mapping"):
                    checker.reverse_sequence_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.SEQUENCE_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C3_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "sequence F3c3 predecessor"):
                checker.reverse_sequence_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.SEQUENCE_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "sequence F3c3 predecessor"):
                checker.reverse_sequence_patch(self.patch, sources, mappings)

    def test_seventh_layer_must_be_reversed_before_sixth(self):
        sources = {name: f"F3c3 {name}\n".encode() for name in checker.DECORATOR_FILES}
        mappings = {name: {"original_bytes": checker.F3C2_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C2_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.DECORATOR_FILES if name in self.after})
        with self.assertRaisesRegex(checker.VendorError, "decorator output source mismatch"):
            checker.reverse_decorator_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.SEQUENCE_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "sequence output source mismatch"):
            checker.reverse_sequence_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c3 ", "-forged ", 1),
                        self.patch.replace("+F3c4 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_sequence_patch(changed, self.after, self.mappings)


class RuffSuiteLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c4 working tree {name}\n".encode() for name in checker.SUITE_FILES}
        self.after = {name: f"F3c5 {name}\n".encode() for name in checker.SUITE_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.SUITE_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.SUITE_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C4_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_suite_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_suite_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.SUITE_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "suite source files"):
                    checker.reverse_suite_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "suite source files"):
            checker.reverse_suite_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_working_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.SUITE_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "suite F3c4 mapping"):
                    checker.reverse_suite_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.SUITE_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C4_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "suite F3c4 predecessor"):
                checker.reverse_suite_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.SUITE_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "suite F3c4 predecessor"):
                checker.reverse_suite_patch(self.patch, sources, mappings)

    def test_eighth_layer_must_be_reversed_before_seventh(self):
        sources = {name: f"F3c4 working tree {name}\n".encode() for name in checker.SEQUENCE_FILES}
        mappings = {name: {"original_bytes": checker.F3C3_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C3_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.SEQUENCE_FILES if name in self.after})
        with self.assertRaisesRegex(checker.VendorError, "sequence output source mismatch"):
            checker.reverse_sequence_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.SUITE_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "suite output source mismatch"):
            checker.reverse_suite_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c4 working tree ", "-forged ", 1),
                        self.patch.replace("+F3c5 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_suite_patch(changed, self.after, self.mappings)


class RuffMatchCaseLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c5 {name}\n".encode() for name in checker.MATCH_CASE_FILES}
        self.after = {name: f"F3c6 {name}\n".encode() for name in checker.MATCH_CASE_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.MATCH_CASE_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.MATCH_CASE_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C5_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_match_case_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_match_case_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.MATCH_CASE_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "match-case source files"):
                    checker.reverse_match_case_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "match-case source files"):
            checker.reverse_match_case_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.MATCH_CASE_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "match-case F3c5 mapping"):
                    checker.reverse_match_case_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.MATCH_CASE_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C5_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "match-case F3c5 predecessor"):
                checker.reverse_match_case_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.MATCH_CASE_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "match-case F3c5 predecessor"):
                checker.reverse_match_case_patch(self.patch, sources, mappings)

    def test_ninth_layer_must_be_reversed_before_eighth(self):
        mappings = {name: {"original_bytes": checker.F3C4_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C4_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in self.before.items()}
        with self.assertRaisesRegex(checker.VendorError, "suite output source mismatch"):
            checker.reverse_suite_patch("", self.after, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.MATCH_CASE_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "match-case output source mismatch"):
            checker.reverse_match_case_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c5 ", "-forged ", 1),
                        self.patch.replace("+F3c6 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_match_case_patch(changed, self.after, self.mappings)


class RuffDictionaryItemLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c6 {name}\n".encode() for name in checker.DICTIONARY_ITEM_FILES}
        self.after = {name: f"F3c7 {name}\n".encode() for name in checker.DICTIONARY_ITEM_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.DICTIONARY_ITEM_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.DICTIONARY_ITEM_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C6_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_dictionary_item_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_dictionary_item_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "dictionary-item source files"):
                    checker.reverse_dictionary_item_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "dictionary-item source files"):
            checker.reverse_dictionary_item_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "dictionary-item F3c6 mapping"):
                    checker.reverse_dictionary_item_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C6_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "dictionary-item F3c6 predecessor"):
                checker.reverse_dictionary_item_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.DICTIONARY_ITEM_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "dictionary-item F3c6 predecessor"):
                checker.reverse_dictionary_item_patch(self.patch, sources, mappings)

    def test_tenth_layer_must_be_reversed_before_ninth(self):
        sources = {name: f"F3c6 {name}\n".encode() for name in checker.MATCH_CASE_FILES}
        mappings = {name: {"original_bytes": checker.F3C5_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C5_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.MATCH_CASE_FILES if name in self.after})
        with self.assertRaisesRegex(checker.VendorError, "match-case output source mismatch"):
            checker.reverse_match_case_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.DICTIONARY_ITEM_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "dictionary-item output source mismatch"):
            checker.reverse_dictionary_item_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c6 ", "-forged ", 1),
                        self.patch.replace("+F3c7 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_dictionary_item_patch(changed, self.after, self.mappings)


class RuffFunctionFieldLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c7 working tree {name}\n".encode() for name in checker.FUNCTION_FIELD_FILES}
        self.after = {name: f"F3c8 {name}\n".encode() for name in checker.FUNCTION_FIELD_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.FUNCTION_FIELD_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.FUNCTION_FIELD_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C7_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_function_field_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_function_field_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.FUNCTION_FIELD_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "function-field source files"):
                    checker.reverse_function_field_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "function-field source files"):
            checker.reverse_function_field_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_working_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.FUNCTION_FIELD_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "function-field F3c7 mapping"):
                    checker.reverse_function_field_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.FUNCTION_FIELD_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C7_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "function-field F3c7 predecessor"):
                checker.reverse_function_field_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.FUNCTION_FIELD_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "function-field F3c7 predecessor"):
                checker.reverse_function_field_patch(self.patch, sources, mappings)

    def test_eleventh_layer_must_be_reversed_before_tenth(self):
        sources = {name: f"F3c7 working tree {name}\n".encode() for name in checker.DICTIONARY_ITEM_FILES}
        mappings = {name: {"original_bytes": checker.F3C6_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C6_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.DICTIONARY_ITEM_FILES if name in self.after})
        with self.assertRaisesRegex(checker.VendorError, "dictionary-item output source mismatch"):
            checker.reverse_dictionary_item_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.FUNCTION_FIELD_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "function-field output source mismatch"):
            checker.reverse_function_field_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c7 working tree ", "-forged ", 1),
                        self.patch.replace("+F3c8 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_function_field_patch(changed, self.after, self.mappings)


class RuffPlainNameFirstCallLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c8 {name}\n".encode() for name in checker.PLAIN_NAME_FIRST_CALL_FILES}
        self.after = {name: f"F3c9 {name}\n".encode() for name in checker.PLAIN_NAME_FIRST_CALL_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.PLAIN_NAME_FIRST_CALL_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PLAIN_NAME_FIRST_CALL_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C8_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_plain_name_first_call_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_plain_name_first_call_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "plain-name-first-call source files"):
                    checker.reverse_plain_name_first_call_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "plain-name-first-call source files"):
            checker.reverse_plain_name_first_call_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "plain-name-first-call F3c8 mapping"):
                    checker.reverse_plain_name_first_call_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C8_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "plain-name-first-call F3c8 predecessor"):
                checker.reverse_plain_name_first_call_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.PLAIN_NAME_FIRST_CALL_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(
                    checker.VendorError, "plain-name-first-call F3c8 predecessor"):
                checker.reverse_plain_name_first_call_patch(self.patch, sources, mappings)

    def test_twelfth_layer_must_be_reversed_before_eleventh(self):
        sources = {name: f"F3c8 {name}\n".encode() for name in checker.FUNCTION_FIELD_FILES}
        mappings = {name: {"original_bytes": checker.F3C7_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C7_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.FUNCTION_FIELD_FILES if name in self.after})
        with self.assertRaisesRegex(checker.VendorError, "function-field output source mismatch"):
            checker.reverse_function_field_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.PLAIN_NAME_FIRST_CALL_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "plain-name-first-call output source mismatch"):
            checker.reverse_plain_name_first_call_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c8 ", "-forged ", 1),
                        self.patch.replace("+F3c9 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_plain_name_first_call_patch(changed, self.after, self.mappings)


class RuffClassFieldLayerTests(unittest.TestCase):
    def setUp(self):
        self.before = {name: f"F3c9 working tree {name}\n".encode() for name in checker.CLASS_FIELD_FILES}
        self.after = {name: f"F3c10 {name}\n".encode() for name in checker.CLASS_FIELD_FILES}
        self.records = {name: {"bytes": len(data), "sha256": checker.digest(data)}
                        for name, data in self.before.items()}
        self.mappings = {name: {"original_bytes": self.records[name]["bytes"],
                                "original_sha256": self.records[name]["sha256"],
                                "patched_sha256": checker.digest(self.after[name])}
                         for name in checker.CLASS_FIELD_FILES}
        self.sections = ["".join(difflib.unified_diff(
            self.before[name].decode().splitlines(True), self.after[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.CLASS_FIELD_FILES]
        self.patch = "".join(self.sections)
        patcher = patch.object(checker, "F3C9_PREDECESSORS", self.records)
        self.addCleanup(patcher.stop)
        patcher.start()

    def test_exact_three_file_reversal_including_authored_evolution(self):
        self.assertEqual(checker.reverse_class_field_patch(self.patch, self.after, self.mappings), self.before)

    def test_missing_duplicate_extra_and_wrong_authored_patch_sections(self):
        changes = [self.patch + self.sections[0].replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE),
                   self.patch.replace(checker.BYTE_PARSER_SOURCE, checker.BYTE_SOURCE)]
        for index in range(3):
            changes.extend(("".join(self.sections[:index] + self.sections[index + 1:]),
                            self.patch + self.sections[index]))
        for changed in changes:
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_class_field_patch(changed, self.after, self.mappings)

    def test_source_and_mapping_membership_is_exact(self):
        for name in checker.CLASS_FIELD_FILES:
            for target in ("sources", "mappings"):
                sources, mappings = dict(self.after), copy.deepcopy(self.mappings)
                del (sources if target == "sources" else mappings)[name]
                with self.subTest(name=name, target=target), self.assertRaisesRegex(
                        checker.VendorError, "class-field source files"):
                    checker.reverse_class_field_patch(self.patch, sources, mappings)
        with self.assertRaisesRegex(checker.VendorError, "class-field source files"):
            checker.reverse_class_field_patch(self.patch, {**self.after, checker.BYTE_SOURCE: b""}, self.mappings)

    def test_forged_working_predecessor_mapping_hash_or_size_is_rejected(self):
        for name in checker.CLASS_FIELD_FILES:
            for field, wrong in (("original_sha256", "0" * 64), ("original_bytes", 0),
                                 ("original_bytes", True),
                                 ("original_bytes", float(self.records[name]["bytes"])), ("extra", 1)):
                mappings = copy.deepcopy(self.mappings)
                mappings[name][field] = wrong
                with self.subTest(name=name, field=field), self.assertRaisesRegex(
                        checker.VendorError, "class-field F3c9 mapping"):
                    checker.reverse_class_field_patch(self.patch, self.after, mappings)

    def test_actual_predecessor_byte_counts_are_checked_after_reversal(self):
        for name in checker.CLASS_FIELD_FILES:
            records, mappings = copy.deepcopy(self.records), copy.deepcopy(self.mappings)
            records[name]["bytes"] += 1
            mappings[name]["original_bytes"] += 1
            with self.subTest(name=name), patch.object(checker, "F3C9_PREDECESSORS", records), \
                    self.assertRaisesRegex(checker.VendorError, "class-field F3c9 predecessor"):
                checker.reverse_class_field_patch(self.patch, self.after, mappings)

    def test_outside_hunk_edit_and_coordinated_output_mapping_fail(self):
        for name in checker.CLASS_FIELD_FILES:
            sources = {**self.after, name: self.after[name] + b"outside hunk\n"}
            mappings = copy.deepcopy(self.mappings)
            mappings[name]["patched_sha256"] = checker.digest(sources[name])
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "class-field F3c9 predecessor"):
                checker.reverse_class_field_patch(self.patch, sources, mappings)

    def test_thirteenth_layer_must_be_reversed_before_twelfth(self):
        sources = {name: f"F3c9 working tree {name}\n".encode() for name in checker.PLAIN_NAME_FIRST_CALL_FILES}
        mappings = {name: {"original_bytes": checker.F3C8_PREDECESSORS[name]["bytes"],
                           "original_sha256": checker.F3C8_PREDECESSORS[name]["sha256"],
                           "patched_sha256": checker.digest(data)} for name, data in sources.items()}
        sources.update({name: self.after[name] for name in checker.PLAIN_NAME_FIRST_CALL_FILES if name in self.after})
        with self.assertRaisesRegex(checker.VendorError, "plain-name-first-call output source mismatch"):
            checker.reverse_plain_name_first_call_patch("", sources, mappings)

    def test_output_and_hunk_tampering(self):
        name = checker.CLASS_FIELD_FILES[0]
        with self.assertRaisesRegex(checker.VendorError, "class-field output source mismatch"):
            checker.reverse_class_field_patch(self.patch, {**self.after, name: b"wrong\n"}, self.mappings)
        for changed in (self.patch.replace("@@ -1 +1 @@", "@@ -2 +1 @@", 1),
                        self.patch.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@", 1),
                        self.patch.replace("-F3c9 working tree ", "-forged ", 1),
                        self.patch.replace("+F3c10 ", "+forged ", 1)):
            with self.subTest(changed=changed[:100]), self.assertRaises(checker.VendorError):
                checker.reverse_class_field_patch(changed, self.after, self.mappings)


class RuffClassFieldPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c9_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        inputs = restored_schema_thirteen_sources(provenance)
        sources = {name: inputs[name] for name in checker.CLASS_FIELD_FILES}
        patch_text = (VENDOR / checker.CLASS_FIELD_PATCH).read_text()
        restored = checker.reverse_class_field_patch(patch_text, sources, provenance["class_field_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.CLASS_FIELD_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.CLASS_FIELD_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C9_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffPlainNameFirstCallPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c8_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c9 = restored_f3c9_sources(provenance)
        sources = {name: f3c9[name] for name in checker.PLAIN_NAME_FIRST_CALL_FILES}
        patch_text = (VENDOR / checker.PLAIN_NAME_FIRST_CALL_PATCH).read_text()
        restored = checker.reverse_plain_name_first_call_patch(
            patch_text, sources, provenance["plain_name_first_call_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PLAIN_NAME_FIRST_CALL_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.PLAIN_NAME_FIRST_CALL_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C8_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffFunctionFieldPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c7_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c8 = restored_f3c8_sources(provenance)
        sources = {name: f3c8[name] for name in checker.FUNCTION_FIELD_FILES}
        patch_text = (VENDOR / checker.FUNCTION_FIELD_PATCH).read_text()
        restored = checker.reverse_function_field_patch(
            patch_text, sources, provenance["function_field_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.FUNCTION_FIELD_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.FUNCTION_FIELD_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C7_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffDictionaryItemPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c6_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c7 = restored_f3c7_sources(provenance)
        sources = {name: f3c7[name] for name in checker.DICTIONARY_ITEM_FILES}
        patch_text = (VENDOR / checker.DICTIONARY_ITEM_PATCH).read_text()
        restored = checker.reverse_dictionary_item_patch(
            patch_text, sources, provenance["dictionary_item_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.DICTIONARY_ITEM_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.DICTIONARY_ITEM_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C6_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffMatchCasePatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c5_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c6 = restored_f3c6_sources(provenance)
        sources = {name: f3c6[name] for name in checker.MATCH_CASE_FILES}
        patch_text = (VENDOR / checker.MATCH_CASE_PATCH).read_text()
        restored = checker.reverse_match_case_patch(patch_text, sources, provenance["match_case_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.MATCH_CASE_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.MATCH_CASE_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C5_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffSuitePatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c4_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c5 = restored_f3c5_sources(provenance)
        sources = {name: f3c5[name] for name in checker.SUITE_FILES}
        patch_text = (VENDOR / checker.SUITE_PATCH).read_text()
        restored = checker.reverse_suite_patch(patch_text, sources, provenance["suite_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.SUITE_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.SUITE_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C4_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffSequencePatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c3_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c4 = restored_f3c4_sources(provenance)
        sources = {name: f3c4[name] for name in checker.SEQUENCE_FILES}
        patch_text = (VENDOR / checker.SEQUENCE_PATCH).read_text()
        restored = checker.reverse_sequence_patch(patch_text, sources, provenance["sequence_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.SEQUENCE_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.SEQUENCE_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C3_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffDecoratorPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c2_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c3 = restored_f3c3_sources(provenance)
        sources = {name: f3c3[name] for name in checker.DECORATOR_FILES}
        patch_text = (VENDOR / checker.DECORATOR_PATCH).read_text()
        restored = checker.reverse_decorator_patch(patch_text, sources, provenance["decorator_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.DECORATOR_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.DECORATOR_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C2_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffParameterPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f3c1_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        f3c2 = restored_f3c2_sources(provenance)
        sources = {name: f3c2[name] for name in checker.PARAMETER_FILES}
        patch_text = (VENDOR / checker.PARAMETER_PATCH).read_text()
        restored = checker.reverse_parameter_patch(patch_text, sources, provenance["parameter_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            restored[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.PARAMETER_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.PARAMETER_PATCH_SHA256)
        for name, content in restored.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F3C1_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffArgumentPatchTests(unittest.TestCase):
    def test_frozen_patch_is_canonical_and_restores_all_f2_records(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        restored = restored_f3c1_sources(provenance)
        sources = {name: restored[name] for name in checker.ARGUMENT_FILES}
        patch_text = (VENDOR / checker.ARGUMENT_PATCH).read_text()
        f2 = checker.reverse_argument_patch(patch_text, sources, provenance["argument_construction_experiment"])
        expected = "".join("".join(difflib.unified_diff(
            f2[name].decode().splitlines(True), sources[name].decode().splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.ARGUMENT_FILES)
        self.assertEqual(patch_text, expected)
        self.assertEqual(checker.digest(patch_text.encode()), checker.ARGUMENT_PATCH_SHA256)
        for name, content in f2.items():
            self.assertEqual({"bytes": len(content), "sha256": checker.digest(content)}, checker.F2_PREDECESSORS[name])
        self.assertNotIn(checker.BYTE_PARSER_SOURCE, provenance["pristine_sources"])


class RuffManifestTests(unittest.TestCase):
    # Independent, small manifest fixture rather than a copied source/build tree.
    MANIFEST = b'''[package]
name = "ruff_source_file"
version = "0.0.0"
publish = false
authors = ["Charlie Marsh <charlie.r.marsh@gmail.com>"]
edition = "2024"
rust-version = "1.85"
homepage = "https://docs.astral.sh/ruff"
documentation = "https://docs.astral.sh/ruff"
repository = "https://github.com/astral-sh/ruff"
license = "MIT"
license-file = "../../LICENSE"
autobins = false
autoexamples = false
autotests = false
autobenches = false
[lib]
test = false
doctest = false
bench = false
[dependencies]
ruff_text_size = { path = "../ruff_text_size" }
memchr = "2.7.1"
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(fuzzing)', 'cfg(codspeed)', 'cfg(feature, values("serde"))'] }
'''

    def validate(self, data):
        root = Path("/synthetic/ruff")
        checker.validate_manifest(data, "ruff_source_file", root / "crates/ruff_source_file", root)

    def test_self_contained_manifest(self):
        self.validate(self.MANIFEST)

    def test_manifest_escaping_and_hidden_features(self):
        replacements = (
            (b'path = "../ruff_text_size"', b'path = "../../../../escape"'),
            (b'path = "../ruff_text_size"', b'git = "https://example.invalid/repo"'),
            (b'path = "../ruff_text_size"', b'workspace = true'),
            (b'memchr = "2.7.1"', b'memchr = { version = "2.7.1", optional = true }'),
            (b'test = false', b'test = true'),
            (b'rust-version = "1.85"', b'rust-version = "1.90"'),
        )
        for old, new in replacements:
            with self.subTest(new=new), self.assertRaises(checker.VendorError):
                self.validate(self.MANIFEST.replace(old, new))
        for extra in (b'\n[features]\nserde = []\n', b'\n[workspace]\n', b'\n[build-dependencies]\ncc = "1"\n'):
            with self.subTest(extra=extra), self.assertRaises(checker.VendorError):
                self.validate(self.MANIFEST + extra)


class RuffByteLexerPatchTests(unittest.TestCase):
    def setUp(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        inputs = restored_schema_thirteen_sources(provenance)
        self.sources = {name: inputs[name] for name in checker.BYTE_LEXER_FILES}
        self.patch = (VENDOR / "patches/byte-lexer-experiment.patch").read_text()
        self.originals = checker.reverse_policy_patch(self.patch, self.sources)
        self.pristine = json.loads((VENDOR / "provenance.json").read_bytes())["pristine_sources"]

    def test_exact_four_file_pristine_reversal(self):
        self.assertEqual(set(self.originals), set(checker.BYTE_LEXER_FILES))
        for name, data in self.originals.items():
            with self.subTest(name=name):
                self.assertEqual({"bytes": len(data), "sha256": checker.digest(data)}, self.pristine[name])

    def test_canonical_ordered_zero_context_diff(self):
        expected = "".join("".join(difflib.unified_diff(
            self.originals[name].decode().splitlines(keepends=True),
            self.sources[name].decode().splitlines(keepends=True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.BYTE_LEXER_FILES)
        self.assertEqual(self.patch, expected)
        self.assertEqual(checker.digest(self.patch.encode()), checker.BYTE_PATCH_SHA256)

    def test_each_file_section_is_required_and_unique(self):
        sections = ["--- a/" + section for section in self.patch.split("--- a/")[1:]]
        self.assertEqual(len(sections), 4)
        for index in range(4):
            for changed in ("".join(sections[:index] + sections[index + 1:]), self.patch + sections[index]):
                with self.subTest(index=index), self.assertRaises(checker.VendorError):
                    checker.reverse_policy_patch(changed, self.sources)

    def test_cannot_patch_other_group_or_authored_source(self):
        name = checker.BYTE_LEXER_FILES[0]
        for replacement in (*checker.POLICY_FILES, checker.BYTE_SOURCE, "../escape", "/dev/null"):
            changed = self.patch.replace(f"--- a/{name}\n+++ b/{name}\n",
                                         f"--- a/{replacement}\n+++ b/{replacement}\n", 1)
            with self.subTest(replacement=replacement), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(changed, self.sources)
        with self.assertRaisesRegex(checker.VendorError, "source files"):
            checker.validate_policy(self.sources, self.originals)

    def test_source_membership_cannot_shrink_or_expand(self):
        for name in checker.BYTE_LEXER_FILES:
            with self.subTest(name=name), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(self.patch, {n: s for n, s in self.sources.items() if n != name})
        with self.assertRaisesRegex(checker.VendorError, "missing policy patch file"):
            checker.reverse_policy_patch(self.patch, {**self.sources, checker.BYTE_SOURCE: b""})

    def test_real_patch_hunk_offsets_counts_and_contents(self):
        match = re.search(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@\n", self.patch)
        self.assertIsNotNone(match)
        old_start, old_count, new_start, new_count = (int(v) if v is not None else 1 for v in match.groups())
        headers = (
            f"@@ -{old_start + 1},{old_count} +{new_start},{new_count} @@\n",
            f"@@ -{old_start},{old_count} +{new_start + 1},{new_count} @@\n",
            f"@@ -{old_start},{old_count + 1} +{new_start},{new_count} @@\n",
            f"@@ -{old_start},{old_count} +{new_start},{new_count + 1} @@\n",
        )
        changes = [self.patch[:match.start()] + header + self.patch[match.end():] for header in headers]
        addition = next(line for line in self.patch.splitlines(True) if line.startswith("+") and not line.startswith("+++"))
        changes.append(self.patch.replace(addition, "+// tampered\n", 1))
        changes.append(self.patch.replace("+++ b/", "+++ b/wrong/", 1))
        for changed in changes:
            with self.subTest(changed=changed[:200]), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(changed, self.sources)

    def test_outside_hunk_edits_fail_pristine_guard(self):
        read_bytes = Path.read_bytes
        for name in checker.BYTE_LEXER_FILES:
            changed = self.sources[name] + b"// unreviewed trailing edit\n"
            restored = checker.reverse_policy_patch(self.patch, {**self.sources, name: changed})
            self.assertNotEqual(checker.digest(restored[name]), self.pristine[name]["sha256"])

            def read(path):
                return changed if path == VENDOR / name else read_bytes(path)

            # Isolate the deeper reversal guard; the real inventory also rejects this edit.
            expected = ("practical construction output" if name in checker.PRACTICAL_CONSTRUCTION_FILES
                        else "native parser reuse output" if name in checker.NATIVE_PARSER_REUSE_FILES
                        else "pristine source mismatch|resource output|indentation output")
            with self.subTest(name=name), patch.object(checker, "validate_inventory"), \
                    patch.object(Path, "read_bytes", read), \
                    self.assertRaisesRegex(checker.VendorError, expected):
                checker.check_vendor(VENDOR)

    def test_synthetic_insertions_and_deletions_reverse_exactly(self):
        for old, new in (("", "new\n"), ("old\n", ""),
                         ("same\n", "same\nnew\n"), ("same\nold\n", "same\n")):
            diff = "".join(difflib.unified_diff(old.splitlines(True), new.splitlines(True),
                                                fromfile="a/demo.rs", tofile="b/demo.rs", n=0))
            with self.subTest(old=old, new=new):
                self.assertEqual(checker.reverse_policy_patch(diff, {"demo.rs": new.encode()}),
                                 {"demo.rs": old.encode()})

    def test_synthetic_malformed_hunks(self):
        valid = "--- a/demo.rs\n+++ b/demo.rs\n@@ -1 +1 @@\n-old\n+new\n"
        for changed in ("", valid.replace("@@ -1", "@@ -0"), valid.replace("+1 @@", "+0 @@"),
                        valid.replace("+new\n", "+wrong\n"), valid.replace("-old\n", "?old\n"),
                        valid.replace("@@ -1 +1 @@\n", ""), valid + "@@ -1 +1 @@\n-old\n+new\n",
                        valid.replace("+++ b/demo.rs", "+++ /dev/null")):
            with self.subTest(changed=changed), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(changed, {"demo.rs": b"new\n"})


class RuffByteParserPatchTests(unittest.TestCase):
    def setUp(self):
        self.provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        self.sources = restored_f2_sources(self.provenance)
        self.patch = (VENDOR / "patches/byte-parser-experiment.patch").read_bytes().decode("utf-8")
        self.intermediate = checker.reverse_parser_patch(
            self.patch, self.sources, self.provenance["byte_parser_experiment"])

    def test_canonical_ordered_zero_context_diff(self):
        expected = "".join("".join(difflib.unified_diff(
            self.intermediate[name].decode("utf-8").splitlines(True),
            self.sources[name].decode("utf-8").splitlines(True),
            fromfile=f"a/{name}", tofile=f"b/{name}", n=0)) for name in checker.BYTE_PARSER_FILES)
        self.assertEqual(self.patch, expected)
        self.assertEqual(checker.digest(self.patch.encode("utf-8")), checker.BYTE_PARSER_PATCH_SHA256)

    def test_exact_intermediate_and_pristine_inputs(self):
        self.assertEqual(len(self.intermediate), 9)
        for name, content in self.intermediate.items():
            expected = checker.POLICY_OUTPUT_SHA256.get(name, self.provenance["pristine_sources"][name]["sha256"])
            with self.subTest(name=name):
                self.assertEqual(checker.digest(content), expected)
                if name not in checker.POLICY_FILES:
                    self.assertEqual(len(content), self.provenance["pristine_sources"][name]["bytes"])

    def test_old_policy_cannot_reverse_current_f2_sources(self):
        policy_patch = (VENDOR / "patches/ast-only-policy.patch").read_bytes().decode("utf-8")
        with self.assertRaises(checker.VendorError):
            checker.reverse_policy_patch(policy_patch, {name: (VENDOR / name).read_bytes()
                                                       for name in checker.POLICY_FILES})

    def test_checker_reverses_f3_then_f2_before_policy_then_f1(self):
        reverse = checker.reverse_policy_patch
        calls = []

        def observe(patch_text, sources):
            calls.append(set(sources))
            return reverse(patch_text, sources)

        with patch.object(checker, "reverse_policy_patch", observe):
            result = checker.check_vendor(VENDOR)
        self.assertEqual(calls, [set(checker.PRACTICAL_CONSTRUCTION_FILES), set(checker.NATIVE_PARSER_REUSE_FILES), {checker.NESTED_STAR_EXPRESSION_SOURCE}, {checker.GROUPING_PRECEDENCE_SOURCE}, {checker.STATEMENT_PRODUCTION_SOURCE}, {checker.PATTERN_PRODUCTION_SOURCE}, set(checker.NAMED_EXPRESSION_TARGET_FILES), set(checker.BARRY_FILES), {checker.INDENTATION_SOURCE}, set(checker.RESOURCE_FILES), set(checker.CLASS_FIELD_FILES), set(checker.PLAIN_NAME_FIRST_CALL_FILES),
                                 set(checker.FUNCTION_FIELD_FILES),
                                 set(checker.DICTIONARY_ITEM_FILES),
                                 set(checker.MATCH_CASE_FILES),
                                 set(checker.SUITE_FILES), set(checker.SEQUENCE_FILES),
                                 set(checker.DECORATOR_FILES), set(checker.PARAMETER_FILES),
                                 set(checker.ARGUMENT_FILES), set(checker.BYTE_PARSER_FILES), set(checker.POLICY_FILES),
                                 set(checker.BYTE_LEXER_FILES)])
        self.assertEqual(result["modified_upstream_sources"], 14)


class RuffPolicyTests(unittest.TestCase):
    def setUp(self):
        provenance = json.loads((VENDOR / "provenance.json").read_bytes())
        intermediate = checker.reverse_parser_patch(
            (VENDOR / "patches/byte-parser-experiment.patch").read_bytes().decode("utf-8"),
            restored_f2_sources(provenance),
            provenance["byte_parser_experiment"])
        historical = restored_schema_fifteen_sources(provenance)
        self.sources = {name: intermediate[name] if name in intermediate else historical[name]
                        for name in checker.POLICY_FILES}
        self.originals = checker.reverse_policy_patch(
            (VENDOR / "patches/ast-only-policy.patch").read_text(), self.sources)

    def validate_change(self, index, old, new, count=1):
        sources = dict(self.sources)
        name = checker.POLICY_FILES[index]
        self.assertIn(old, sources[name])
        sources[name] = sources[name].replace(old, new, count)
        with self.assertRaisesRegex(checker.VendorError, "exact reviewed policy edits"):
            checker.validate_policy(sources, self.originals)

    def test_explicit_policy_defaults(self):
        checker.validate_policy(self.sources, self.originals)

    def test_each_constructor_must_default_false(self):
        for replacement in (b"ast_only: true,", b""):
            for count in (1, 2):
                with self.subTest(replacement=replacement, count=count):
                    self.validate_change(0, b"ast_only: false,", replacement, count)

    def test_policy_guard_must_precede_diagnostic(self):
        self.validate_change(1, b"if !self.options.ast_only && !all_arg_names.insert(arg_name) {",
                             b"if !all_arg_names.insert(arg_name) {")

    def test_both_new_default_checks_are_exact(self):
        check = b"""            if default.is_some() {
                self.add_unsupported_syntax_error(
                    UnsupportedSyntaxErrorKind::TypeParamDefault,
                    self.node_range(equal_token_start),
                );
            }

"""
        for fixture in (b"type_param_type_var_tuple_bound", b"type_param_param_spec_bound"):
            locus = check + b"            // test_err " + fixture
            for changed in (b"", check.replace(b"default.is_some()", b"self.options.ast_only"),
                            check.replace(b"TypeParamDefault", b"TypeParams"),
                            check.replace(b"equal_token_start", b"start")):
                with self.subTest(fixture=fixture, changed=changed):
                    self.validate_change(2, locus, changed + b"            // test_err " + fixture)

    def test_pattern_entries_are_ast_only_and_fstring_only(self):
        gate = b"(self.options.ast_only && self.at(TokenKind::FStringStart))"
        for token_set in (b"PATTERN_START_SET", b"MAPPING_PATTERN_START_SET"):
            locus = (b"        self.at_ts(" + token_set + b")\n"
                     b"            || self.at_soft_keyword()\n"
                     b"            || " + gate + b"\n")
            self.assertEqual(self.sources[checker.POLICY_FILES[3]].count(locus), 1)
            for changed in (b"self.at(TokenKind::FStringStart)",
                            gate.replace(b"ast_only", b"fake_version_flag"),
                            gate.replace(b"FStringStart", b"TStringStart"), b"false"):
                with self.subTest(token_set=token_set, changed=changed):
                    self.validate_change(3, locus, locus.replace(gate, changed))
        self.validate_change(3, b"let str = self.parse_strings();", b"let str = self.parse_expression();")

    def test_reviewed_patch_restores_pristine_hashes(self):
        pristine = json.loads((VENDOR / "provenance.json").read_bytes())["pristine_sources"]
        self.assertEqual(len(self.originals), 4)
        for name, source in self.originals.items():
            with self.subTest(name=name):
                self.assertEqual(len(source), pristine[name]["bytes"])
                self.assertEqual(checker.digest(source), pristine[name]["sha256"])

    def test_sequence_separator_check_is_unconditional_and_exact(self):
        locus = (b"            self.at(parentheses.closing_kind())\n"
                 b"                || (self.at(TokenKind::Comma) && self.peek() == parentheses.closing_kind())\n")
        for changed in (
            locus.replace(b"self.at(TokenKind::Comma) && ", b""),
            locus.replace(b"self.at(TokenKind::Comma)", b"self.options.ast_only"),
            locus.replace(b"self.at(TokenKind::Comma)", b"!self.options.ast_only || self.at(TokenKind::Comma)"),
            locus.replace(b"TokenKind::Comma", b"TokenKind::Name"),
            locus.replace(b"self.at(parentheses.closing_kind())", b"false"),
        ):
            with self.subTest(changed=changed):
                self.validate_change(3, locus, changed)

    def test_reviewed_patch_is_exact_zero_context_diff(self):
        expected = "".join(
            "".join(difflib.unified_diff(
                self.originals[name].decode().splitlines(keepends=True),
                self.sources[name].decode().splitlines(keepends=True),
                fromfile=f"a/{name}", tofile=f"b/{name}", n=0))
            for name in checker.POLICY_FILES
        )
        self.assertEqual((VENDOR / "patches/ast-only-policy.patch").read_text(), expected)

    def test_pattern_patch_gate_and_offset_tampering(self):
        patch = (VENDOR / "patches/ast-only-policy.patch").read_text()
        for old, new in (("@@ -57 +57,3 @@", "@@ -57 +58,3 @@"),
                         ("@@ -62 +64,3 @@", "@@ -62 +62,3 @@"),
                         ("@@ -355 +359,2 @@", "@@ -355 +355,2 @@"),
                         ("self.at(TokenKind::Comma) && ", ""),
                         ("self.options.ast_only && ", "")):
            self.assertIn(old, patch)
            with self.subTest(old=old), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(patch.replace(old, new, 1), self.sources)

    def test_extra_source_edit_is_not_policy(self):
        for index in range(4):
            with self.subTest(index=index):
                self.validate_change(index, b"\n", b"\n// unreviewed\n")

    def test_policy_membership_is_exact(self):
        for name in checker.POLICY_FILES:
            sources = dict(self.sources)
            del sources[name]
            with self.subTest(name=name), self.assertRaisesRegex(checker.VendorError, "source files"):
                checker.validate_policy(sources, self.originals)

    def test_reviewed_patch_requires_all_four_paths(self):
        patch = (VENDOR / "patches/ast-only-policy.patch").read_text()
        for name in checker.POLICY_FILES:
            with self.subTest(name=name), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(patch, {n: s for n, s in self.sources.items() if n != name})
        with self.assertRaisesRegex(checker.VendorError, "missing policy patch file"):
            checker.reverse_policy_patch(patch, {**self.sources, "extra.rs": b""})

    def test_exact_patch_roundtrip(self):
        patch = "--- a/demo.rs\n+++ b/demo.rs\n@@ -1,2 +1,2 @@\n same\n-old\n+new\n"
        self.assertEqual(checker.reverse_policy_patch(patch, {"demo.rs": b"same\nnew\n"}), {"demo.rs": b"same\nold\n"})
        for changed in (patch.replace("+new", "+wrong"), patch.replace("+1,2", "+1,3"), patch.replace("a/demo.rs", "a/../escape")):
            with self.subTest(changed=changed), self.assertRaises(checker.VendorError):
                checker.reverse_policy_patch(changed, {"demo.rs": b"same\nnew\n"})


if __name__ == "__main__":
    unittest.main()
