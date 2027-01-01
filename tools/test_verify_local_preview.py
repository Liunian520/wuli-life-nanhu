"""Isolated fixtures for the five local preview integrity capabilities."""
import contextlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
import verify_local_preview as v


HTML = b"""<!doctype html><html><head>
<link rel="stylesheet" href="./touch.css?v=7">
<link rel="icon" href="data:,">
<script src="./mq_js_bundle.js?v=a"></script>
<script src="./touch.js?v=b"></script>
<script src="./delivery.js?v=c"></script>
<script src="./controls.js?v=d"></script>
</head></html>"""
CONTROLS = b"start('./nanhu.wasm?v=fixture');"
DELIVERY = b"const files = /*PUBLIC_ASSETS*/null;"
HEADER = b"\0asm\1\0\0\0"


def section(kind, body):
    n = len(body)
    parts = bytearray()
    while n >= 128:
        parts.append((n & 127) | 128)
        n >>= 7
    parts.append(n)
    return bytes([kind]) + bytes(parts) + body


# A self-contained no-op public fixture module. Only its framing is inspected.
TYPE = section(1, bytes([1, 0x60, 0, 0]))
FUNCTION = section(3, bytes([1, 0]))
EXPORT = section(7, bytes([1, 1, ord("f"), 0, 0]))
CODE = section(10, bytes([1, 2, 0, 0x0B]))
WASM = HEADER + TYPE + FUNCTION + EXPORT + CODE


def preview(root):
    root.mkdir()
    files = {"index.html": HTML, "controls.js": CONTROLS, "delivery.js": DELIVERY,
             "touch.css": b"body{}", "touch.js": b"// touch",
             "mq_js_bundle.js": b"// graphics", "nanhu.wasm": WASM}
    for name, data in files.items():
        (root / name).write_bytes(data)
    return root


def run_cli(*args):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        result = v.main(list(map(str, args)))
    return result, json.loads(out.getvalue())


def snapshots(root):
    return {item.name: (item.read_bytes(), item.stat().st_mtime_ns)
            for item in root.iterdir() if item.is_file() and not item.is_symlink()}


class PreviewIntegrity(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="nanhu-preview-integrity-fixture-")
        self.root = Path(self.temp.name)
        self.site = preview(self.root / "preview")

    def tearDown(self):
        self.temp.cleanup()

    def reject(self, site=None):
        code, result = run_cli("inspect", site or self.site)
        self.assertEqual(code, 1)
        self.assertIs(result["ok"], False)
        self.assertNotIn(str(self.root), json.dumps(result))

    def test_1_fixed_inventory_and_regular_file_boundary(self):
        before = snapshots(self.site)
        self.assertEqual(run_cli("inspect", self.site)[0], 0)
        self.assertEqual(before, snapshots(self.site))
        invoked = subprocess.run([sys.executable, "-B", str(Path(v.__file__).resolve()),
                                  "inspect", str(self.site)], capture_output=True, text=True)
        self.assertEqual(invoked.returncode, 0)
        self.assertEqual(invoked.stderr, "")
        self.assertEqual(json.loads(invoked.stdout)["kind"], "ordinary-flat-local-preview")
        self.assertEqual(before, snapshots(self.site))
        # Existing unknown file is never opened; even unreadable/linked
        # material cannot become part of the preview by discovery.
        extra = self.site / "unknown-private-fixture.txt"
        extra.write_bytes(b"DO NOT READ")
        self.reject()
        self.assertEqual(extra.read_bytes(), b"DO NOT READ")
        extra.unlink()
        (self.site / "subdirectory").mkdir()
        self.reject()
        (self.site / "subdirectory").rmdir()
        required = self.site / "index.html"
        required.rename(self.site / "different.html")
        self.reject()
        (self.site / "different.html").rename(required)
        self.reject(Path("relative-fixture"))
        self.reject(self.site / ".." / "preview")
        if os.name == "nt":
            self.reject(self.root / "preview.")
            self.reject(self.root / "preview ")
            self.reject(self.root / "NUL.txt")
            self.reject(self.root / "preview:stream")
        # A legitimate public credit text is the only allowed optional class.
        (self.site / "CREDITS.txt").write_bytes(b"test public credits")
        self.assertEqual(run_cli("inspect", self.site)[0], 0)
        target = self.root / "outside"
        target.write_bytes(HTML)
        required.unlink()
        os.link(target, required)
        self.reject()
        self.assertEqual(target.read_bytes(), HTML)
        required.unlink()
        required.write_bytes(HTML)
        # Windows may deny symlink creation for non-admin processes. A real
        # junction still exercises reparse-point rejection on that platform.
        link = self.root / "preview-link"
        if os.name == "nt":
            completed = subprocess.run(
                ["cmd.exe", "/d", "/c", "mklink", "/J", str(link), str(self.site)],
                capture_output=True, check=False)
            self.assertEqual(completed.returncode, 0, "fixture junction creation failed")
            try:
                self.reject(link)
            finally:
                os.rmdir(link)  # remove the lone test-owned junction, never descend
        else:
            link.symlink_to(self.site, target_is_directory=True)
            try:
                self.reject(link)
            finally:
                link.unlink()

    def test_2_deterministic_hash_manifest_across_copies(self):
        before = snapshots(self.site)
        code, a = run_cli("inspect", self.site)
        self.assertEqual(code, 0)
        copy = self.root / "different-copy"
        shutil.copytree(self.site, copy)
        os.utime(copy / "touch.js", (1, 1))
        code, b = run_cli("inspect", copy)
        self.assertEqual(code, 0)
        self.assertEqual(v.canonical(a), v.canonical(b))
        self.assertEqual(before, snapshots(self.site))
        self.assertEqual([row["name"] for row in a["files"]], sorted(v.REQUIRED))
        (copy / "touch.js").write_bytes(b"// changed")
        code, c = run_cli("inspect", copy)
        self.assertEqual(code, 0)
        self.assertNotEqual(c["bundle_sha256"], a["bundle_sha256"])
        self.assertNotIn(str(self.root), json.dumps(a))

    def test_3_expected_manifest_is_strict_and_tamper_detecting(self):
        original = v.inspect_preview(self.site)
        manifest = self.root / "expected.json"
        manifest.write_text(json.dumps(original), encoding="utf-8")
        before = snapshots(self.site)
        self.assertEqual(run_cli("verify", self.site, manifest)[0], 0)
        self.assertEqual(before, snapshots(self.site))
        (self.site / "touch.css").write_bytes(b"body{color:red}")
        self.assertEqual(run_cli("verify", self.site, manifest)[0], 1)
        (self.site / "touch.css").write_bytes(b"body{}")
        manifest.write_text('{"schema":1,"schema":2}', encoding="utf-8")
        self.assertEqual(run_cli("verify", self.site, manifest)[0], 1)
        for change in ("forged", "unknown", "nested", "bool", "wrong_size"):
            value = json.loads(json.dumps(original))
            if change == "forged":
                value["bundle_sha256"] = "0" * 64
            else:
                if change == "unknown":
                    value["unknown"] = 0
                elif change == "nested":
                    value["files"][0]["unknown"] = True
                elif change == "bool":
                    value["schema"] = True
                else:
                    value["files"][0]["size"] += 1
                value.pop("bundle_sha256")
                value["bundle_sha256"] = v.bundle_digest(value)
            manifest.write_text(json.dumps(value), encoding="utf-8")
            self.assertEqual(run_cli("verify", self.site, manifest)[0], 1)
        manifest.write_bytes(b" " * (v.MANIFEST_LIMIT + 1))
        self.assertEqual(run_cli("verify", self.site, manifest)[0], 1)
        # Missing path yields controlled JSON; no local path leaks in errors.
        code, result = run_cli("verify", self.site, self.root / "missing.json")
        self.assertEqual(code, 1)
        self.assertNotIn(str(self.root), json.dumps(result))

    def test_4_wasm_header_and_bounded_section_framing(self):
        wasm = self.site / "nanhu.wasm"
        invalid = [
            b"", b"bad", bytes([0, 97, 115, 109, 2, 0, 0, 0]) + TYPE,
            WASM[:-1], WASM + bytes([14, 0]), WASM + TYPE,
            HEADER + TYPE + FUNCTION + EXPORT,  # missing code framing
            HEADER + section(1, b"") + FUNCTION + EXPORT + CODE,
            WASM + bytes([0, 0x80, 0x80, 0x80, 0x80, 0x80]),
            WASM + bytes([0, 0xff, 0xff, 0xff, 0xff, 0x10]),
            WASM + bytes([0, 100]),  # forged length crosses end
            WASM + section(0, b"fixture") * (v.MAX_SECTIONS + 1),
        ]
        for data in invalid:
            wasm.write_bytes(data)
            self.reject()
        wasm.write_bytes(WASM + section(0, b"foo") + section(0, b"bar"))
        code, result = run_cli("inspect", self.site)
        self.assertEqual(code, 0)
        self.assertEqual(result["wasm_framing"]["standard_ids"], [1, 3, 7, 10])
        self.assertEqual(result["wasm_framing"]["sections"], 6)

    def test_5_local_startup_graph_and_optional_source_identity(self):
        code, initial = run_cli("inspect", self.site)
        self.assertEqual(code, 0)
        self.assertEqual([x["file"] for x in initial["startup"]["scripts"]], v.SCRIPT_ORDER)
        self.assertEqual(initial["startup"]["wasm"]["version_token"], "fixture")
        index = self.site / "index.html"
        for data in [
            HTML.replace(b"./touch.js", b"https://example.invalid/touch.js"),
            HTML.replace(b"./touch.js", b"../touch.js"),
            HTML.replace(b"touch.js?v=b", b"touch.js?v=b&v=other"),
            HTML.replace(b"touch.js?v=b", b"touch.js?v="),
            HTML.replace(b"./touch.js?v=b", b"./delivery.js?v=c"),
            HTML.replace(b"src=\"./touch.js", b"src=\"x\" src=\"./touch.js"),
            HTML.replace(b"<link rel=\"icon\"", b"<link rel=\"preload\""),
        ]:
            index.write_bytes(data)
            self.reject()
        index.write_bytes(HTML)
        controls = self.site / "controls.js"
        controls.write_bytes(CONTROLS + CONTROLS)
        self.reject()
        controls.write_bytes(b"start('https://example.invalid/nanhu.wasm?v=x');")
        self.reject()
        controls.write_bytes(CONTROLS)
        delivery = self.site / "delivery.js"
        delivery.write_bytes(b"const files = /*PUBLIC_ASSETS*/{};")
        self.reject()
        delivery.write_bytes(DELIVERY)
        source = self.root / "web-source"
        source.mkdir()
        for name in v.SOURCE_WEB:
            shutil.copyfile(self.site / name, source / name)
        # Extra source material is never part of the inspected file set.
        (source / "unrelated-fixture.txt").write_bytes(b"outside source file scope")
        code, matched = run_cli("inspect", self.site, "--source-web", source)
        self.assertEqual(code, 0)
        self.assertEqual(matched, initial)
        (source / "touch.js").write_bytes(b"// mismatch")
        self.assertEqual(run_cli("inspect", self.site, "--source-web", source)[0], 1)
        self.assertEqual((source / "unrelated-fixture.txt").read_bytes(), b"outside source file scope")


if __name__ == "__main__":
    unittest.main()
