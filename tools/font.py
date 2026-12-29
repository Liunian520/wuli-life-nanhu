"""Rebuild the game font or check its coverage offline with --check."""
import argparse
import json
from io import BytesIO
from pathlib import Path
import re
import subprocess
from urllib.parse import quote

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
FONT = ROOT / "assets/campus.ttf"


def required(include_pro: bool = False):
    chars = set(map(chr, range(32, 127)))
    # Include nested modules, formatted literals, sign textures and map names.
    roots = [ROOT / "src"]
    if include_pro and (ROOT / "pro").is_dir():
        roots.append(ROOT / "pro")
    for base in roots:
        for path in base.rglob("*.rs"):
            text = path.read_text(encoding="utf8")
            for literal in re.findall(r'"((?:[^"\\\r\n]|\\.)*)"', text):
                chars.update(c for c in literal if c.isprintable())
    for pack in (ROOT / "workshop/packs").glob("*.json"):
        data = json.loads(pack.read_text(encoding="utf8"))
        for field in ("title", "summary"):
            chars.update(data[field])
    return chars


def verify(font, chars):
    cmap = font.getBestCmap()
    missing = sorted(c for c in chars if cmap.get(ord(c), ".notdef") == ".notdef")
    if missing:
        raise SystemExit("内置字体缺字 " + "".join(missing))
    print(f"字体检查通过，所需 {len(chars)} 个字符，已收录 {len(cmap)} 个字符")


def fetch(url):
    return subprocess.check_output(["curl.exe", "--max-time", "60", "--retry", "2", "-fsSL", url])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true", help="只检查本地字形")
    parser.add_argument("--include-pro", action="store_true", help="额外扫描本地私有 pro/ 目录字符")
    args = parser.parse_args()
    chars = required(include_pro=args.include_pro)
    if args.check:
        verify(TTFont(FONT), chars)
        return
    # Preserve existing glyphs for menus and signs. Only send the sorted
    # character set to the font service, never source strings.
    if FONT.exists():
        chars.update(map(chr, TTFont(FONT).getBestCmap()))
    css = fetch("https://fonts.googleapis.com/css2?family=Noto+Sans+SC:wght@500&text="
                + quote("".join(sorted(chars)), safe="")).decode()
    url = re.search(r"url\((https://fonts\.gstatic\.com/[^)]+)\)", css)[1]
    font = TTFont(BytesIO(fetch(url)))
    font.flavor = None
    if "glyf" not in font or font["OS/2"].usWeightClass != 500:
        raise SystemExit("字体格式或字重不匹配")
    # Long text requests can return the entire CJK font. Embed just the
    # required set in the executable and the WebAssembly module.
    if len(font.getBestCmap()) > len(chars) * 2:
        from fontTools import subset
        sub = subset.Subsetter()
        sub.populate(text="".join(sorted(chars)))
        sub.subset(font)
    tmp = FONT.with_suffix(".tmp")
    font.save(tmp)
    with TTFont(tmp) as saved:
        verify(saved, chars)
    tmp.replace(FONT)


if __name__ == "__main__":
    main()
