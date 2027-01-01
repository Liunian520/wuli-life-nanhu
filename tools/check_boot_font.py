"""Read-only ordinary static boot-title font preflight.

Checks only the explicit public source index, title.ttf and title-OFL.txt.
No font download, build, embedding, source mutation, publication, or claim
about legal authorization. The existing public packager is not modified.
"""
from __future__ import annotations

from html.parser import HTMLParser
import hashlib
from io import BytesIO
import json
import logging
import re
import struct
import sys

sys.dont_write_bytecode = True
from verify_local_preview import Invalid, Parser, bounded_text, directory, fingerprint, regular

FONT_LIMIT = 128 * 1024
HTML_LIMIT = 2 * 1024 * 1024
NOTICE_LIMIT = 128 * 1024
MARKER = "/*BOOT_FONT*/"
REQUIRED_TABLES = {"head", "maxp", "cmap", "glyf", "loca", "hhea", "hmtx", "name", "OS/2"}


class Title(HTMLParser):
    """Only the named static heading fragment; no other page content."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.active = False
        self.headings = 0
        self.text = []

    def handle_starttag(self, tag, attrs):
        if tag == "h1":
            if self.active:
                raise Invalid("nested static title heading")
            self.headings += 1
            self.active = True

    def handle_endtag(self, tag):
        if tag == "h1":
            self.active = False

    def handle_data(self, data):
        if self.active:
            self.text.append(data)


def title_characters(data):
    try:
        html = data.decode("utf-8")
    except UnicodeError:
        raise Invalid("public source index is not UTF-8") from None
    # The existing packager substitutes this marker; missing/duplicate or
    # misplaced placeholders previously produced silent bad embeds.
    if html.count(MARKER) != 1:
        raise Invalid("expected one boot font placeholder")
    style = html.find("<style>")
    style_end = html.find("</style>", style)
    mark = html.index(MARKER)
    if not 0 <= style < mark < style_end:
        raise Invalid("boot font placeholder is outside the startup style")
    if html.count('<div id="signature"') != 1 or html.count('<div id="loading"') != 1:
        raise Invalid("expected one static boot title fragment")
    start = html.index('<div id="signature"')
    end = html.index('<div id="loading"')
    if end <= start or end - start > 8192:
        raise Invalid("static title fragment boundary invalid")
    parser = Title()
    parser.feed(html[start:end])
    parser.close()
    if parser.headings != 1 or parser.active:
        raise Invalid("expected one closed static title heading")
    points = {ord(c) for c in "".join(parser.text) if not c.isspace() and c.isprintable()}
    if not points or len(points) > 256:
        raise Invalid("static title character set invalid")
    return points


def digest(data):
    return hashlib.sha256(data).hexdigest()


def font_names(font, number):
    result = set()
    for row in font["name"].names:
        if row.nameID == number:
            try:
                value = row.toUnicode()
            except (UnicodeError, ValueError):
                raise Invalid("title font name metadata invalid") from None
            if value.strip():
                result.add(" ".join(value.split()))
    return result


def validate_notice(data, font):
    try:
        notice = data.decode("utf-8-sig")
    except UnicodeError:
        raise Invalid("public title font notice is not UTF-8") from None
    # Names can be joined or spaced differently in font metadata and the
    # corresponding notice. Compare exactly after removing whitespace and
    # case only; all other letters, digits and punctuation remain required.
    def normalized(value):
        return "".join(value.split()).lower()
    lines = {normalized(line) for line in notice.splitlines() if line.strip()}
    if not re.search(r"SIL\s+OPEN\s+FONT\s+LICENSE\s*,?\s*(?:Version\s+)?1\.1", notice, re.IGNORECASE):
        raise Invalid("expected public OFL 1.1 notice structure")
    copyrights = font_names(font, 0)
    if not copyrights or not {normalized(value) for value in copyrights}.intersection(lines):
        raise Invalid("title font copyright metadata does not match notice structure")
    # Metadata consistency only. These are strings, never visited URLs.
    urls = font_names(font, 14)
    descriptions = font_names(font, 13)
    expected_url = any(re.fullmatch(
        r"https?://(?:www\.)?(?:openfontlicense\.org(?:/[^ ]*)?|scripts\.sil\.org/OFL(?:/[^ ]*)?)",
        url, re.IGNORECASE) for url in urls)
    expected_description = any("open font license" in value.lower() for value in descriptions)
    if not (expected_url or expected_description):
        raise Invalid("title font lacks expected OFL metadata association")


def sfnt_directory(data):
    # Check all table extents, even optional tables that the title cmap/
    # glyph parser would otherwise never access.
    if len(data) < 12 or not data.startswith(b"\x00\x01\x00\x00"):
        raise Invalid("expected a TrueType sfnt header")
    count = struct.unpack_from(">H", data, 4)[0]
    directory_end = 12 + 16 * count
    if not 0 < count <= 128 or directory_end > len(data):
        raise Invalid("title font table-directory boundary invalid")
    tags = set()
    extents = []
    for i in range(count):
        tag, _, offset, length = struct.unpack_from(">4sIII", data, 12 + 16 * i)
        if tag in tags or offset < directory_end or offset % 4 or offset + length > len(data):
            raise Invalid("title font table extent or identity invalid")
        tags.add(tag)
        if length:
            extents.append((offset, offset + length))
    extents.sort()
    if any(a[1] > b[0] for a, b in zip(extents, extents[1:])):
        raise Invalid("title font table extents overlap")
    return tags


def check_font(data, points, notice):
    # A hard upper bound on inline base64 input. No actual data URI is
    # assembled, decoded, emitted or published by the preflight.
    if not 0 < len(data) <= FONT_LIMIT:
        raise Invalid("title font exceeds the inline payload bound")
    tags = sfnt_directory(data)
    try:
        from fontTools.ttLib import TTFont
    except ImportError:
        raise Invalid("fontTools is required in the existing local environment") from None
    try:
        # The source is tiny and bounded. Inspect structure and glyph
        # mapping only; no rendering, external fonts, or external URLs.
        with TTFont(BytesIO(data), lazy=False, checkChecksums=2) as font:
            if font.flavor is not None or not REQUIRED_TABLES.issubset(font.keys()):
                raise Invalid("title font lacks expected TrueType tables")
            if set(font.reader.keys()) != {tag.decode("ascii") for tag in tags}:
                raise Invalid("title font table directory disagrees with parser")
            for tag in font.reader.keys():
                _ = font.reader[tag]  # check every table checksum, not just loaded ones
            for tag in REQUIRED_TABLES:
                _ = font[tag]
            if not 16 <= font["head"].unitsPerEm <= 16384 or not font["maxp"].numGlyphs:
                raise Invalid("title font metrics invalid")
            cmap = font.getBestCmap()
            if not cmap:
                raise Invalid("title font has no usable character map")
            names = set(font.getGlyphOrder())
            if len(names) != font["maxp"].numGlyphs:
                raise Invalid("title font glyph count disagrees with metrics")
            for point in points:
                name = cmap.get(point)
                if not name or name == ".notdef" or name not in names:
                    raise Invalid("title font lacks a required static heading glyph")
                if font["glyf"][name].numberOfContours == 0:
                    raise Invalid("required visible title glyph is empty")
            validate_notice(notice, font)
            return {"cmap_entries": len(cmap), "required_title_codepoints": len(points),
                    "glyphs": len(names), "notice_structure_matches": True}
    except Invalid:
        raise
    except Exception:
        # A corrupt table may throw several fontTools-specific exceptions.
        # Never echo arbitrary font metadata, paths or parser tracebacks.
        raise Invalid("title font could not be parsed as expected TrueType structure") from None


def inspect(raw):
    root, root_id = directory(raw)
    paths = {
        "html": root / "web" / "index.html",
        "font": root / "assets" / "title.ttf",
        "notice": root / "web" / "title-OFL.txt",
    }
    # The 29 boundary helper checks explicit local roots, ancestors, regular
    # files, link rejection, bounded reads and snapshot changes.
    limits = {"html": HTML_LIMIT, "font": FONT_LIMIT, "notice": NOTICE_LIMIT}
    attrs = {}
    for key, p in paths.items():
        try:
            attrs[key] = regular(p, limits[key])
        except Invalid:
            raise Invalid(f"public boot {key} file boundary or size failed") from None
    data = {}
    for key, p in paths.items():
        if fingerprint(root.lstat()) != root_id:
            raise Invalid("source root changed during snapshot")
        data[key] = bounded_text(p, attrs[key])
    if fingerprint(root.lstat()) != root_id or any(
        fingerprint(p.lstat()) != fingerprint(attrs[key]) for key, p in paths.items()
    ):
        raise Invalid("source files changed during snapshot")
    points = title_characters(data["html"])
    info = check_font(data["font"], points, data["notice"])
    return {
        "kind": "ordinary-static-boot-font-preflight",
        "schema": 1,
        "placeholder_count": 1,
        "font_bytes": len(data["font"]),
        "inline_base64_payload_bytes": 4 * ((len(data["font"]) + 2) // 3),
        "font_payload_bound": FONT_LIMIT,
        "font_sha256": digest(data["font"]),
        "index_sha256": digest(data["html"]),
        "notice_sha256": digest(data["notice"]),
        **info,
    }


def main(argv=None):
    # Font parser warnings must not expose arbitrary embedded metadata.
    previous = logging.root.manager.disable
    logging.disable(logging.CRITICAL)
    try:
        parser = Parser(prog="check_boot_font.py", description=__doc__)
        parser.add_argument("public_source_root", help="absolute local public project source root")
        args = parser.parse_args(argv)
        print(json.dumps(inspect(args.public_source_root), sort_keys=True, indent=2))
        return 0
    except Invalid as error:
        print(json.dumps({"ok": False, "error": str(error)}))
        return 1
    except Exception:
        print(json.dumps({"ok": False, "error": "public boot source unavailable or changed"}))
        return 1
    finally:
        logging.disable(previous)


if __name__ == "__main__":
    sys.exit(main())
