"""Five synthetic local toolchain diagnostics; no fake executable is launched."""
import contextlib
import hashlib
import importlib.metadata
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import check_local_qa_toolchain as tool


class Toolchain(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()
        self.bin = self.root / "toolchains" / "installed" / "bin"
        self.bin.mkdir(parents=True)
        self.lib = self.bin.parent / "lib" / "rustlib" / tool.TARGET / "lib"
        self.lib.mkdir(parents=True)
        for name in ("rustc", "cargo", "cargo-clippy", "clippy-driver"):
            (self.bin / tool.exe_name(name)).write_bytes(b"synthetic-executable-marker-not-launched")
        for name in ("std", "core", "alloc"):
            (self.lib / f"lib{name}-0123abcd.rlib").write_bytes(b"synthetic-library")
        self.node = self.root / tool.exe_name("node")
        self.node.write_bytes(b"synthetic-node-marker-not-launched")
        self.metadata = self.root / "package.json"
        self.metadata.write_text(json.dumps({"name": "playwright-core", "version": "1.66.0",
                                             "scripts": {"install": "NEVER RUN SYNTHETIC SCRIPT"}}), encoding="utf-8")
        self.calls = []
        self.rust_version = "1.96.0"
        self.cargo_version = "1.96.0"
        self.clippy_version = "0.1.96"
        self.wasm_path = str(self.lib)

    def runner(self, exe, args, bin_dir):
        self.calls.append((exe.name, tuple(args)))
        args = tuple(args)
        if exe.name == tool.exe_name("rustc") and args == ("--version", "--verbose"):
            return f"rustc {self.rust_version} (synthetic)\nhost: synthetic\nrelease: {self.rust_version}"
        if exe.name == tool.exe_name("cargo") and args == ("--version",):
            return f"cargo {self.cargo_version} (synthetic)"
        if exe.name == tool.exe_name("cargo-clippy") and args == ("--version",):
            return f"clippy {self.clippy_version} (synthetic)"
        if exe.name == tool.exe_name("rustc") and args == ("--print", "target-libdir", "--target", tool.TARGET):
            return self.wasm_path
        if exe.name == tool.exe_name("node") and args == ("--version",):
            return "v22.15.0"
        self.fail("unapproved probe command")

    @staticmethod
    def python_probe():
        return dict(ok=True, python="3.10.0", pillow="10.4.0", fonttools="4.59.2", metadata_only=True)

    def report(self, expected="1.96.0", **overrides):
        return tool.inspect(str(overrides.get("rust_bin", self.bin)), expected, str(overrides.get("node", self.node)),
                            str(overrides.get("metadata", self.metadata)), runner=self.runner,
                            python_probe=overrides.get("python_probe", self.python_probe))

    def test_1_explicit_direct_installed_version_probes(self):
        report = self.report()
        self.assertTrue(report["strict_match"])
        self.assertTrue(report["checks"]["direct_rust_versions"]["direct_installed_layout"])
        self.assertEqual(len(self.calls), 5)
        other = self.root / ".cargo" / "bin"
        other.mkdir(parents=True)
        self.calls.clear()
        report = self.report(rust_bin=other)
        self.assertFalse(report["strict_match"])
        self.assertEqual(report["checks"]["direct_rust_versions"]["issue"], "direct_rust_toolchain_required")
        self.assertEqual(self.calls, [(tool.exe_name("node"), ("--version",))])
        with self.assertRaisesRegex(tool.Issue, "explicit_stable_rust_version_required"):
            self.report(expected="stable")

    def test_2_expected_rust_mismatch_and_release_family(self):
        report = self.report(expected="1.100.0")
        self.assertFalse(report["strict_match"])
        self.assertFalse(report["checks"]["explicit_rust_expectation"]["expected_matches"])
        self.assertTrue(report["checks"]["explicit_rust_expectation"]["same_release_family"])
        self.cargo_version = "1.95.0"
        self.assertFalse(self.report()["checks"]["explicit_rust_expectation"]["same_release_family"])
        self.cargo_version = "1.96.0"
        self.clippy_version = "0.1.95"
        self.assertFalse(self.report()["checks"]["explicit_rust_expectation"]["same_release_family"])
        self.assertFalse(report["build_or_release_approval"])

    def test_3_target_metadata_no_build(self):
        (self.lib / "libstd-0123abcd.rlib").unlink()
        report = self.report()
        self.assertFalse(report["strict_match"])
        self.assertFalse(report["checks"]["installed_wasm_target"]["std"])
        self.assertTrue(report["checks"]["installed_wasm_target"]["core"])
        self.wasm_path = str(self.root)
        self.assertEqual(self.report()["checks"]["installed_wasm_target"]["issue"], "unexpected_target_directory")

    def test_4_node_package_only_bounded_metadata(self):
        ok = self.report()["checks"]["installed_node_playwright_metadata"]
        self.assertEqual(ok["node"], "22.15.0")
        self.assertEqual(ok["playwright_version"], "1.66.0")
        self.assertTrue(ok["package_metadata_only"])
        self.metadata.write_text('{"name":"playwright-core","name":"bad","version":"1.66.0"}', encoding="utf-8")
        self.assertEqual(self.report()["checks"]["installed_node_playwright_metadata"]["issue"], "invalid_package_metadata")
        self.metadata.write_bytes(b"x" * (tool.MAX_METADATA + 1))
        self.assertEqual(self.report()["checks"]["installed_node_playwright_metadata"]["issue"], "package_metadata_limit")
        self.node.unlink()
        self.assertFalse(self.report()["checks"]["installed_node_playwright_metadata"]["ok"])

    def test_5_python_metadata_and_anonymous_no_writes(self):
        def installed(name):
            if name == "Pillow":
                return "10.4.0"
            raise importlib.metadata.PackageNotFoundError(name)
        with patch.object(importlib.metadata, "version", side_effect=installed):
            row = tool.python_metadata()
        self.assertFalse(row["ok"])
        self.assertEqual(row["pillow"], "10.4.0")
        self.assertIsNone(row["fonttools"])
        before = [(hashlib.sha256(p.read_bytes()).hexdigest(), p.stat().st_mtime_ns)
                  for p in (self.metadata, self.node, self.bin / tool.exe_name("rustc"))]
        report = self.report(python_probe=lambda: row)
        self.assertFalse(report["strict_match"])
        self.assertFalse(report["build_or_release_approval"])
        raw = json.dumps(report, sort_keys=True)
        for secret in (str(self.root), "NEVER RUN SYNTHETIC SCRIPT", "synthetic-executable-marker"):
            self.assertNotIn(secret, raw)
        after = [(hashlib.sha256(p.read_bytes()).hexdigest(), p.stat().st_mtime_ns)
                 for p in (self.metadata, self.node, self.bin / tool.exe_name("rustc"))]
        self.assertEqual(before, after)
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit):
            tool.main(["--unknown", str(self.root)])
        self.assertNotIn(str(self.root), out.getvalue())


if __name__ == "__main__":
    unittest.main()
