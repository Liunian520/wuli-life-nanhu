"""Five isolated synthetic ordinary-render report fixtures; no application launch."""
import contextlib
import hashlib
import io
import json
import os
import subprocess
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image, PngImagePlugin
import verify_ordinary_render_pairs as tool


class OrdinaryPairs(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()
        self.a = self.root / "before"
        self.b = self.root / "after"
        self.a.mkdir()
        self.b.mkdir()

    def png(self, root, name="item.png", colour=(10, 20, 30, 255), size=(4, 3), meta=None):
        file = root / name
        with Image.new("RGBA", size, colour) as image:
            metadata = PngImagePlugin.PngInfo()
            if meta is not None:
                metadata.add_text("fixture", meta)
            image.save(file, pnginfo=metadata)
        return file

    def report(self, diagnostic=None):
        return tool.summarize([(str(self.a), str(self.b))], diagnostic)

    def cli(self, extra=()):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = tool.main(["--pair", str(self.a), str(self.b), *extra])
        raw = out.getvalue()
        self.assertNotIn(str(self.root), raw)
        self.assertNotIn("item.png", raw)
        return code, json.loads(raw), raw

    def test_1_strict_anonymous_pair_set(self):
        self.png(self.a)
        self.png(self.b)
        self.png(self.a, "baseline_only.png")
        self.png(self.b, "candidate_only.png")
        code, report, raw = self.cli()
        self.assertEqual(code, 1)
        self.assertEqual(report["total"]["missing"], 1)
        self.assertEqual(report["total"]["extra"], 1)
        self.assertEqual(report["total"]["pairs"], 1)
        self.assertNotIn("baseline_only", raw)
        self.assertNotIn("candidate_only", raw)
        self.assertEqual(self.cli()[2], raw)
        with self.assertRaisesRegex(tool.Rejected, "duplicate_directory"):
            tool.summarize([(str(self.a), str(self.b)), (str(self.a), str(self.b))])

    def test_2_boundary_links_limits_and_invalid_png(self):
        p = self.png(self.a)
        q = self.png(self.b)
        with patch.object(tool, "MAX_FILE", p.stat().st_size - 1):
            self.assertEqual(self.cli()[1]["rejected"], "file_size_limit")
        with patch.object(tool, "MAX_TOTAL_BYTES", p.stat().st_size):
            self.assertEqual(self.cli()[1]["rejected"], "total_byte_limit")
        with patch.object(tool, "MAX_PIXELS", 2):
            self.assertEqual(self.cli()[1]["rejected"], "pixel_limit")
        with patch.object(tool, "MAX_TOTAL_PIXELS", 15):
            self.assertEqual(self.cli()[1]["rejected"], "total_pixel_limit")
        os.link(p, self.a / "linked.png")
        self.assertEqual(self.cli()[1]["rejected"], "unsafe_entry")
        (self.a / "linked.png").unlink()
        try:
            (self.a / "symlink.png").symlink_to(q)
        except OSError:
            print("LIMIT symbolic-link creation unavailable; real hardlink fixture passed")
        else:
            self.assertEqual(self.cli()[1]["rejected"], "unsafe_entry")
            (self.a / "symlink.png").unlink()
        link = self.root / "dir-link"
        if os.name == "nt":
            created = subprocess.run(["cmd.exe", "/d", "/c", "mklink", "/J", str(link), str(self.a)],
                                     capture_output=True, check=False)
            self.assertEqual(created.returncode, 0, "synthetic junction creation failed")
            try:
                with self.assertRaisesRegex(tool.Rejected, "unsafe_directory"):
                    tool.summarize([(str(link), str(self.b))])
            finally:
                os.rmdir(link)  # one fixture-owned junction, no descent
        else:
            link.symlink_to(self.a, target_is_directory=True)
            try:
                with self.assertRaisesRegex(tool.Rejected, "unsafe_directory"):
                    tool.summarize([(str(link), str(self.b))])
            finally:
                link.unlink()
        (self.a / "unexpected.txt").write_text("synthetic")
        self.assertEqual(self.cli()[1]["rejected"], "unexpected_entry")
        (self.a / "unexpected.txt").unlink()
        valid = p.read_bytes()
        p.write_bytes(valid + b"trailing")
        self.assertEqual(self.cli()[1]["rejected"], "invalid_png")
        p.write_bytes(valid[:-2])
        self.assertEqual(self.cli()[1]["rejected"], "invalid_png")
        p.write_bytes(valid)
        with patch.object(tool, "MAX_CHUNKS", 1):
            self.assertEqual(self.cli()[1]["rejected"], "png_chunk_limit")
        p.write_bytes(b"not a PNG")
        q.write_bytes(b"not a PNG")
        self.assertEqual(self.cli()[1]["rejected"], "invalid_png")
        with self.assertRaisesRegex(tool.Rejected, "unsafe_directory"):
            tool.summarize([(str(self.a / ".." / "before"), str(self.b))])

    def test_3_encoded_vs_decoded_and_no_writes(self):
        a = self.png(self.a, meta="one")
        b = self.png(self.b, meta="two")
        self.png(self.a, "same.png")
        self.png(self.b, "same.png")
        def snapshot():
            return [(str(f), hashlib.sha256(f.read_bytes()).hexdigest(), f.stat().st_mtime_ns)
                    for root in (self.a, self.b) for f in sorted(root.iterdir())]
        before = snapshot()
        code, report, raw = self.cli()
        self.assertEqual(code, 0)
        self.assertEqual(report["total"]["encoded_identical"], 1)
        self.assertEqual(report["total"]["decoded_identical"], 2)
        self.assertEqual(report["total"]["changed_pixels"], 0)
        self.assertEqual(before, snapshot())
        self.assertNotEqual(a.read_bytes(), b.read_bytes())
        self.assertEqual(self.cli()[2], raw)

    def test_4_pixel_delta_and_dimension_differences(self):
        self.png(self.a)
        b = self.png(self.b)
        with Image.open(b) as src:
            changed = src.copy()
        with changed:
            changed.putpixel((0, 0), (10, 20, 30, 254))  # alpha-only
            changed.putpixel((1, 0), (18, 20, 30, 255))
            changed.save(b)
        self.png(self.a, "shape.png")
        self.png(self.b, "shape.png", size=(5, 3))
        _, report, _ = self.cli()
        total = report["total"]
        self.assertEqual(total["changed_pixels"], 2)
        self.assertEqual(total["compared_pixels"], 12)
        self.assertEqual(total["max_channel_delta"], 8)
        self.assertEqual(total["dimensions_changed"], 1)
        self.assertEqual(total["changed_fraction"], 2 / 12)
        self.assertFalse(report["strict_equal"])

    def test_5_diagnostics_never_relax_strict_exit(self):
        self.png(self.a)
        self.png(self.b, colour=(11, 20, 30, 255))
        code, report, _ = self.cli(("--diagnostic-max-changed-pixels", "12", "--diagnostic-max-channel-delta", "1"))
        self.assertEqual(code, 1)
        self.assertTrue(report["diagnostic_only"]["all_within"])
        self.assertFalse(report["strict_equal"])
        code, report, _ = self.cli(("--diagnostic-max-changed-pixels", "11", "--diagnostic-max-channel-delta", "1"))
        self.assertEqual(code, 1)
        self.assertFalse(report["diagnostic_only"]["all_within"])
        self.assertEqual(self.cli(("--diagnostic-max-changed-pixels", "12"))[0], 2)
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as exit_code:
            tool.main(["--unexpected", str(self.root)])
        self.assertEqual(exit_code.exception.code, 2)
        self.assertNotIn(str(self.root), out.getvalue())


if __name__ == "__main__":
    unittest.main()
