"""Isolated synthetic fixtures for the five public boot-font preflight gates."""
import contextlib
from io import BytesIO, StringIO
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable
import check_boot_font as c


HTML = (b'<!doctype html><style>/*BOOT_FONT*/</style><div id="signature">'
        b'<h1>A<b>B</b></h1><small>ordinary subtitle</small></div><div id="loading"></div>')
NOTICE = b"Fixture Copyright\nThis Font Software is licensed under the SIL Open Font License, Version 1.1."
OTHER_NOTICE = b"Different Fixture Author\nSIL OPEN FONT LICENSE Version 1.1"


def synthetic_font(chars="AB", large=False, empty=False, license_url="https://openfontlicense.org", copyright="Fixture Copyright"):
    glyphs = [".notdef"] + [f"g{ord(char)}" for char in chars]
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(glyphs)
    fb.setupCharacterMap({ord(char): f"g{ord(char)}" for char in chars})
    shapes = {}
    for name in glyphs:
        pen = TTGlyphPen(None)
        if name != ".notdef" and not empty:
            pen.moveTo((100, 0)); pen.lineTo((400, 0)); pen.lineTo((400, 500))
            pen.lineTo((100, 500)); pen.closePath()
        shapes[name] = pen.glyph()
    fb.setupGlyf(shapes)
    fb.setupHorizontalMetrics({name: (500, 0) for name in glyphs})
    fb.setupHorizontalHeader(ascent=800, descent=-200)
    fb.setupNameTable({"familyName": "Synthetic Fixture", "styleName": "Regular",
                       "fullName": "Synthetic Fixture Regular", "psName": "SyntheticFixture-Regular",
                       "copyright": copyright, "licenseInfoURL": license_url})
    fb.setupOS2(sTypoAscender=800, sTypoDescender=-200, usWinAscent=800, usWinDescent=200)
    fb.setupPost()
    fb.setupMaxp()
    if large:
        custom = newTable("ZZZZ")
        custom.data = b"\0" * c.FONT_LIMIT
        fb.font["ZZZZ"] = custom
    result = BytesIO()
    fb.save(result)
    return result.getvalue()


def invoke(root):
    stdout = StringIO()
    stderr = StringIO()
    with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
        code = c.main([str(root)])
    assert stderr.getvalue() == ""
    return code, json.loads(stdout.getvalue())


class BootFontPreflight(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="nanhu-boot-font-fixture-")
        self.root = Path(self.tmp.name)
        (self.root / "assets").mkdir()
        (self.root / "web").mkdir()
        self.html = self.root / "web/index.html"
        self.font = self.root / "assets/title.ttf"
        self.notice = self.root / "web/title-OFL.txt"
        self.html.write_bytes(HTML)
        self.font.write_bytes(synthetic_font())
        self.notice.write_bytes(NOTICE)

    def tearDown(self):
        self.tmp.cleanup()

    def reject(self):
        code, value = invoke(self.root)
        self.assertEqual(code, 1)
        self.assertIs(value["ok"], False)
        self.assertNotIn(str(self.root), json.dumps(value))

    def test_1_unique_marker_in_static_style(self):
        for html in [HTML.replace(b"/*BOOT_FONT*/", b""),
                     HTML.replace(b"/*BOOT_FONT*/", b"/*BOOT_FONT*//*BOOT_FONT*/"),
                     HTML.replace(b"/*BOOT_FONT*/", b"") + b"/*BOOT_FONT*/",
                     HTML.replace(b"<h1>A", b"<h1><h1>A")]:
            self.html.write_bytes(html)
            self.reject()
        self.html.write_bytes(HTML)
        before = [(p.read_bytes(), p.stat().st_mtime_ns) for p in (self.html, self.font, self.notice)]
        result = subprocess.run([sys.executable, "-B", str(Path(c.__file__).resolve()), str(self.root)],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stderr, "")
        self.assertEqual(json.loads(result.stdout)["placeholder_count"], 1)
        self.assertEqual(before, [(p.read_bytes(), p.stat().st_mtime_ns) for p in (self.html, self.font, self.notice)])

    def test_2_malformed_or_truncated_truetype_is_rejected(self):
        original = self.font.read_bytes()
        bad_extent = bytearray(original)
        bad_extent[20:24] = (len(original) + 32).to_bytes(4, "big")
        for data in (b"not a TrueType font", original[:100], b"OTTO" + original[4:], bytes(bad_extent)):
            self.font.write_bytes(data)
            self.reject()
        self.font.write_bytes(original)
        self.assertEqual(invoke(self.root)[0], 0)

    def test_3_required_static_title_glyphs_and_visible_contours(self):
        self.font.write_bytes(synthetic_font("A"))
        with TTFont(self.font) as valid:
            self.assertNotIn(ord("B"), valid.getBestCmap())
        self.reject()
        self.font.write_bytes(synthetic_font(empty=True))
        self.reject()
        self.font.write_bytes(synthetic_font())
        code, result = invoke(self.root)
        self.assertEqual(code, 0)
        self.assertEqual(result["required_title_codepoints"], 2)  # subtitle isn't BootTitle

    def test_4_valid_but_oversized_inline_font_is_rejected(self):
        data = synthetic_font(large=True)
        with TTFont(BytesIO(data)) as valid:
            self.assertIn(ord("B"), valid.getBestCmap())
        self.assertGreater(len(data), c.FONT_LIMIT)
        self.font.write_bytes(data)
        self.reject()
        self.font.write_bytes(synthetic_font())
        code, result = invoke(self.root)
        self.assertEqual(code, 0)
        self.assertEqual(result["inline_base64_payload_bytes"], 4*((self.font.stat().st_size+2)//3))

    def test_5_structural_notice_and_font_metadata_association(self):
        for notice in [OTHER_NOTICE, b"Fixture Copyright\nUnrelated notice", b"\xff\x00"]:
            self.notice.write_bytes(notice)
            self.reject()
        self.notice.write_bytes(NOTICE)
        self.font.write_bytes(synthetic_font(license_url="https://example.invalid"))
        self.reject()
        self.font.write_bytes(synthetic_font())
        self.assertEqual(invoke(self.root)[0], 0)
        self.font.write_bytes(synthetic_font(copyright="FixtureCopyright"))
        self.assertEqual(invoke(self.root)[0], 0)
        self.font.write_bytes(synthetic_font(copyright="DifferentCopyright"))
        self.reject()
        self.notice.unlink()
        self.reject()


if __name__ == "__main__":
    unittest.main()
