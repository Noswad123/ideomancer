"""Small synthetic source-boundary fixtures; no Cargo, Git, network or builds."""

from contextlib import redirect_stdout
import hashlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import check_checkout as checkout
from check_checkout_consumer import temporary_parent


def fixture(root):
    contents = {name: b"synthetic text\n" for name in checkout.FIXED}
    contents.update({"src/lib.rs": b"// synthetic library\n",
                     "examples/tiny.py": b"# static text only\n",
                     "tests/tiny.rs": b"// test source\n",
                     "docs/source-files.txt": b"# candidate inventory is not trusted\n",
                     "scripts/tiny.py": b"# source\n",
                     "skills/tiny/SKILL.md": b"# Skill\n",
                     "vendor/ruff/README.md": b"# Synthetic vendor\n"})
    for name, data in contents.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return set(contents)


class CheckoutTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="checkout-unit-", dir=temporary_parent(os.environ))
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name).resolve()
        self.expected = fixture(self.root)

    def snapshot(self):
        return checkout.snapshot(self.root, self.expected)

    def test_fingerprint_covers_paths_sizes_and_exact_bytes(self):
        before = self.snapshot()
        canonical = json.dumps(before["records"], sort_keys=True, separators=(",", ":")).encode("ascii")
        self.assertEqual(before["source_sha256"], hashlib.sha256(canonical).hexdigest())
        self.assertEqual(before["files"], len(self.expected))
        path = self.root / "src/lib.rs"
        path.write_bytes(path.read_bytes().replace(b"synthetic", b"different"))
        self.assertNotEqual(before["source_sha256"], self.snapshot()["source_sha256"])

    def test_selected_extras_and_missing_reviewed_files_fail(self):
        for name in ("src/extra.rs", "vendor/ruff/extra.txt", "scripts/extra.py", "docs/extra.md",
                     "tests/extra.cjs", "examples/extra.txt", "skills/other/SKILL.md"):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("extra", encoding="utf-8")
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.snapshot()
            path.unlink()
        (self.root / "src/lib.rs").unlink()
        with self.assertRaises((OSError, ValueError)):
            self.snapshot()

    def test_unselected_private_and_build_trees_are_never_walked(self):
        for name in (".git", ".ideomancer", ".agents", "privatefixtures", "target"):
            (self.root / name).symlink_to(self.root / "absent", target_is_directory=True)
        (self.root / "docs/private.txt").write_text("ignored", encoding="utf-8")
        (self.root / "scripts/__pycache__").mkdir()
        self.assertEqual(self.snapshot()["files"], len(self.expected))

    def test_viewer_allowlist_is_explicit_and_fingerprinted(self):
        for name in checkout.VIEWER:
            self.assertEqual(checkout.source_path(name), name)
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("reviewed viewer text\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            self.snapshot()
        self.expected.update(checkout.VIEWER)
        before = self.snapshot()
        self.assertTrue(checkout.VIEWER <= before["records"].keys())
        lock = self.root / "viewer/package-lock.json"
        lock.write_text('{"resolved":"https://registry.npmjs.org/tiny/-/tiny-1.0.0.tgz"}\n',
                        encoding="utf-8")
        self.assertNotEqual(before["source_sha256"], self.snapshot()["source_sha256"])
        lock.unlink()
        with self.assertRaises(ValueError):
            self.snapshot()

    def test_public_presentation_allowlist_is_explicit_and_fingerprinted(self):
        for name in checkout.PRESENTATION:
            self.assertEqual(checkout.source_path(name), name)
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("reviewed public synthetic text\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            self.snapshot()
        self.expected.update(checkout.PRESENTATION)
        before = self.snapshot()
        self.assertTrue(checkout.PRESENTATION <= before["records"].keys())
        model = self.root / "demo/presentation/assets/baseline.json"
        model.write_text("changed reviewed synthetic text\n", encoding="utf-8")
        self.assertNotEqual(before["source_sha256"], self.snapshot()["source_sha256"])
        for name in ("demo/presentation/private.json", "demo/presentation/assets/private.json",
                     "demo/presentation/app/orderdesk_demo/orderdesk/new.py",
                     "demo/presentation/app/orderdesk_demo/.env", "demo/other/private.txt"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                checkout.source_path(name)

    def test_presentation_unlisted_files_and_symlink_directories_fail_closed(self):
        parent = self.root / "demo/presentation"
        parent.mkdir(parents=True)
        extra = parent / "private.json"
        extra.write_text("not approved\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            self.snapshot()
        extra.unlink()
        parent.rmdir()
        parent.symlink_to(self.root / "examples", target_is_directory=True)
        with self.assertRaises((OSError, ValueError)):
            self.snapshot()

    def test_operator_demo_database_is_not_a_distributed_source_asset(self):
        root = self.root / "demo/presentation/app/orderdesk_demo"
        root.mkdir(parents=True)
        for suffix in ("", "-wal", "-shm", "-journal"):
            (root / ("orders.sqlite3" + suffix)).write_bytes(b"not source\0")
        (root / "__pycache__").symlink_to(self.root / "absent", target_is_directory=True)
        self.assertEqual(self.snapshot()["files"], len(self.expected))

    def test_reviewed_inventory_allows_only_exact_viewer_hidden_path(self):
        with patch.object(checkout, "read_source", return_value=b"# reviewed\nviewer/.gitignore\n"):
            self.assertEqual(checkout.reviewed_paths(), {"viewer/.gitignore"})
        for text in (b"", b"viewer/.gitignore\nviewer/.gitignore\n", b"viewer/.env\n",
                     b"viewer/src/.gitignore\n", b".cargo_vcs_info.json\n"):
            with self.subTest(text=text), patch.object(checkout, "read_source", return_value=text):
                with self.assertRaises(ValueError):
                    checkout.reviewed_paths()

    def test_viewer_generated_and_private_trees_are_never_walked(self):
        for prefix in ("viewer", "viewer/src", "viewer/tests/browser"):
            parent = self.root / prefix
            parent.mkdir(parents=True, exist_ok=True)
            for ignored in checkout.VIEWER_IGNORED:
                (parent / ignored).symlink_to(self.root / "absent", target_is_directory=True)
                with self.subTest(prefix=prefix, ignored=ignored), self.assertRaises(ValueError):
                    checkout.source_path(prefix + "/" + ignored + "/generated.js")
        self.assertEqual(self.snapshot()["files"], len(self.expected))

    def test_unreviewed_viewer_entries_fail_instead_of_being_ignored(self):
        for name in ("viewer/src/New.svelte", "viewer/src/new.js", "viewer/src/new.ts",
                     "viewer/extra.config.json", "viewer/private.txt", "viewer/new/sub.ts"):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("unreviewed", encoding="utf-8")
            with self.subTest(name=name), self.assertRaises(ValueError):
                checkout.source_path(name)
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.snapshot()
            path.unlink()

    def test_viewer_symlinks_and_special_paths_fail(self):
        viewer = self.root / "viewer"
        viewer.symlink_to(self.root / "absent", target_is_directory=True)
        with self.assertRaises(OSError):
            self.snapshot()
        viewer.unlink()
        viewer.mkdir()
        source = viewer / "src"
        source.symlink_to(self.root / "src", target_is_directory=True)
        with self.assertRaises(ValueError):
            self.snapshot()
        source.unlink()
        path = viewer / "package.json"
        path.symlink_to(self.root / "README.md")
        with self.assertRaises(ValueError):
            self.snapshot()
        path.unlink()
        if hasattr(os, "mkfifo"):
            os.mkfifo(path)
            with self.assertRaises(ValueError):
                self.snapshot()

    def test_strict_paths_and_positive_boundary(self):
        for name in ("../src/a.rs", "src//a.rs", "src/./a.rs", "/src/a.rs", "src/a\\b.rs",
                     "src/\u00e9.rs", "src/.git/config", "src/target/file", "src/privatefixtures/a.rs",
                     "Cargo.toml.orig", ".agents/a.md", "docs/private.txt", "scripts/sub/a.py"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                checkout.source_path(name)

    def test_symlink_files_directories_and_source_root_fail(self):
        alias = self.root / "alias"
        alias.symlink_to(self.root, target_is_directory=True)
        with self.assertRaises((OSError, ValueError)):
            checkout.snapshot(alias, self.expected)
        path = self.root / "src/lib.rs"
        path.unlink()
        path.symlink_to(self.root / "README.md")
        with self.assertRaises((OSError, ValueError)):
            self.snapshot()
        path.unlink()
        path.parent.rmdir()
        path.parent.symlink_to(self.root / "examples", target_is_directory=True)
        with self.assertRaises((OSError, ValueError)):
            self.snapshot()

    @unittest.skipUnless(hasattr(os, "mkfifo"), "POSIX FIFO required")
    def test_special_file_does_not_block(self):
        path = self.root / "src/lib.rs"
        path.unlink()
        os.mkfifo(path)
        with self.assertRaises((OSError, ValueError)):
            self.snapshot()

    def test_size_count_total_and_scan_bounds(self):
        for bound in ("MAX_FILE", "MAX_TOTAL", "MAX_FILES", "MAX_ENTRIES"):
            with self.subTest(bound=bound), patch.object(checkout, bound, 1), self.assertRaises(ValueError):
                self.snapshot()

    def test_binary_and_invalid_utf8_rejected(self):
        for data in (b"\0", b"\xff"):
            (self.root / "src/lib.rs").write_bytes(data)
            with self.assertRaises(ValueError):
                self.snapshot()

    def test_candidate_inventory_cannot_approve_itself_and_errors_are_sanitized(self):
        output = io.StringIO()
        with patch.object(checkout, "reviewed_paths", return_value=self.expected), redirect_stdout(output):
            code = checkout.main(["--source-dir", str(self.root / "PRIVATE-missing")])
        self.assertEqual(code, 1)
        self.assertEqual(json.loads(output.getvalue())["status"], "failed")
        self.assertNotIn("PRIVATE", output.getvalue())
        self.assertNotIn(str(self.root), output.getvalue())

    def test_replacement_while_file_is_open_is_detected(self):
        with self.assertRaises(ValueError):
            with checkout.checked_file(self.root, "src/lib.rs") as stream:
                stream.read()
                replacement = self.root / "src/new.rs"
                replacement.write_bytes(b"// replacement\n")
                replacement.replace(self.root / "src/lib.rs")


if __name__ == "__main__":
    unittest.main()
