"""Read-only anonymous comparison of explicitly selected ordinary fixed PNG sets."""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import stat
import sys
import warnings
from dataclasses import dataclass

from PIL import Image, ImageChops

MAX_PAIRS = 512
MAX_GROUPS = 32
MAX_FILE = 16 * 1024 * 1024
MAX_TOTAL_BYTES = 1024 * 1024 * 1024
MAX_PIXELS = 8_000_000
MAX_CHUNKS = 4096
MAX_TOTAL_PIXELS = 600_000_000
NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,126}\.png", re.IGNORECASE)
RESERVED = {"CON", "PRN", "AUX", "NUL", *(f"COM{i}" for i in range(1, 10)), *(f"LPT{i}" for i in range(1, 10))}
Image.MAX_IMAGE_PIXELS = MAX_PIXELS
warnings.filterwarnings("error", category=Image.DecompressionBombWarning)


class Rejected(Exception):
    """Only fixed, path-free rejection categories are emitted."""


def reject(reason: str) -> None:
    raise Rejected(reason)


def reparse(info: os.stat_result) -> bool:
    return bool(getattr(info, "st_file_attributes", 0) & 0x400) or stat.S_ISLNK(info.st_mode)


def signature(info: os.stat_result) -> tuple[int, ...]:
    return (info.st_dev, info.st_ino, info.st_mode, info.st_nlink, info.st_size,
            info.st_mtime_ns, info.st_ctime_ns)


def directory(raw: str) -> Path:
    path = Path(raw)
    if not path.is_absolute() or ".." in path.parts:
        reject("unsafe_directory")
    if os.name == "nt" and not re.fullmatch(r"[A-Za-z]:", path.drive):
        reject("unsafe_directory")
    for part in reversed((path, *path.parents)):
        info = part.lstat()
        if reparse(info) or not stat.S_ISDIR(info.st_mode):
            reject("unsafe_directory")
    if os.path.normcase(str(path.resolve(strict=True))) != os.path.normcase(str(path)):
        reject("unsafe_directory")
    return path


@dataclass(frozen=True)
class Entry:
    path: Path
    info: os.stat_result


def inventory(root: Path) -> dict[str, Entry]:
    result: dict[str, Entry] = {}
    folded: set[str] = set()
    with os.scandir(root) as files:
        for row in files:
            if len(result) >= MAX_PAIRS:
                reject("pair_limit")
            if (not NAME.fullmatch(row.name) or row.name.casefold() in folded
                    or row.name.split(".")[0].upper() in RESERVED):
                reject("unexpected_entry")
            info = (root / row.name).lstat()  # Windows DirEntry omits inode/link count.
            if reparse(info) or not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                reject("unsafe_entry")
            if not 0 < info.st_size <= MAX_FILE:
                reject("file_size_limit")
            folded.add(row.name.casefold())
            result[row.name] = Entry(root / row.name, info)
    if not result:
        reject("empty_set")
    return result


def same_inventory(root: Path, before: dict[str, Entry], dir_info: os.stat_result) -> None:
    directory(str(root))
    after = inventory(root)
    if signature(root.lstat()) != signature(dir_info) or set(before) != set(after):
        reject("set_changed_during_read")
    if any(signature(before[k].info) != signature(after[k].info) for k in before):
        reject("set_changed_during_read")


def read(entry: Entry) -> bytes:
    expected = signature(entry.info)
    if signature(entry.path.lstat()) != expected:
        reject("file_changed_during_read")
    flags = os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0)
    fd = os.open(entry.path, flags)
    with os.fdopen(fd, "rb") as stream:
        if signature(os.fstat(stream.fileno())) != expected:
            reject("file_changed_during_read")
        data = stream.read(entry.info.st_size + 1)
        if len(data) != entry.info.st_size or signature(os.fstat(stream.fileno())) != expected:
            reject("file_changed_during_read")
    if signature(entry.path.lstat()) != expected:
        reject("file_changed_during_read")
    return data


def verify_png_framing(data: bytes) -> None:
    # Pillow verifies chunk CRCs and decoded content below; additionally require
    # bounded chunk framing, an initial IHDR and exact IEND at physical EOF.
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        reject("invalid_png")
    pos, chunks, idat = 8, 0, False
    while pos <= len(data) - 12:
        chunks += 1
        if chunks > MAX_CHUNKS:
            reject("png_chunk_limit")
        length = int.from_bytes(data[pos:pos + 4], "big")
        kind = data[pos + 4:pos + 8]
        end = pos + 12 + length
        if end > len(data) or not all(65 <= c <= 90 or 97 <= c <= 122 for c in kind):
            reject("invalid_png")
        if chunks == 1 and (kind != b"IHDR" or length != 13):
            reject("invalid_png")
        if chunks > 1 and kind == b"IHDR":
            reject("invalid_png")
        if kind == b"IDAT":
            idat = True
        if kind == b"IEND":
            if length or end != len(data) or not idat:
                reject("invalid_png")
            return
        pos = end
    reject("invalid_png")


def decode(data: bytes) -> Image.Image:
    verify_png_framing(data)
    try:
        with Image.open(io.BytesIO(data), formats=["PNG"]) as image:
            if image.format != "PNG" or image.mode not in {"RGB", "RGBA"} or getattr(image, "n_frames", 1) != 1:
                reject("unsupported_png")
            width, height = image.size
            if not width or not height or width * height > MAX_PIXELS:
                reject("pixel_limit")
            image.verify()
        with Image.open(io.BytesIO(data), formats=["PNG"]) as image:
            image.load()
            return image.convert("RGBA")
    except Rejected:
        raise
    except (OSError, ValueError, SyntaxError, Image.DecompressionBombError, Image.DecompressionBombWarning):
        reject("invalid_png")
    raise AssertionError("unreachable")


def pixel_delta(left: Image.Image, right: Image.Image) -> tuple[int, int]:
    diff = ImageChops.difference(left, right)
    channels = diff.split()
    maximum = channels[0]
    for channel in channels[1:]:
        maximum = ImageChops.lighter(maximum, channel)
    unchanged = maximum.histogram()[0]
    return left.width * left.height - unchanged, maximum.getextrema()[1]


def summarize(pairs: list[tuple[str, str]], diagnostic: tuple[int, int] | None = None) -> dict:
    if not 0 < len(pairs) <= MAX_GROUPS:
        reject("group_limit")
    groups = []
    seen_roots: set[str] = set()
    total_bytes = total_pixels = count = 0
    for index, (base, candidate) in enumerate(pairs, 1):
        left_root, right_root = directory(base), directory(candidate)
        roots = {os.path.normcase(str(left_root)), os.path.normcase(str(right_root))}
        if len(roots) != 2 or roots & seen_roots:
            reject("duplicate_directory")
        seen_roots |= roots
        left_dir, right_dir = left_root.lstat(), right_root.lstat()
        left, right = inventory(left_root), inventory(right_root)
        common = set(left) & set(right)
        missing, extra = len(set(left) - common), len(set(right) - common)
        count += max(len(left), len(right))
        if count > MAX_PAIRS:
            reject("pair_limit")
        total_bytes += sum(x.info.st_size for table in (left, right) for x in table.values())
        if total_bytes > MAX_TOTAL_BYTES:
            reject("total_byte_limit")
        row = dict(group=index, pairs=len(common), missing=missing, extra=extra,
                   encoded_identical=0, decoded_identical=0, pixel_changed=0,
                   dimensions_changed=0, compared_pixels=0, changed_pixels=0,
                   max_channel_delta=0, worst_pair_changed_pixels=0)
        # Missing and extra entries are counted only; do not open unmatched images.
        for name in sorted(common):
            a, b = read(left[name]), read(right[name])
            encoded_equal = hashlib.sha256(a).digest() == hashlib.sha256(b).digest()
            with decode(a) as ai, decode(b) as bi:
                total_pixels += ai.width * ai.height + bi.width * bi.height
                if total_pixels > MAX_TOTAL_PIXELS:
                    reject("total_pixel_limit")
                if encoded_equal:
                    row["encoded_identical"] += 1
                if ai.size != bi.size:
                    row["dimensions_changed"] += 1
                    continue
                changed, delta = pixel_delta(ai, bi)
                row["compared_pixels"] += ai.width * ai.height
                row["changed_pixels"] += changed
                row["max_channel_delta"] = max(row["max_channel_delta"], delta)
                row["worst_pair_changed_pixels"] = max(row["worst_pair_changed_pixels"], changed)
                row["pixel_changed" if changed else "decoded_identical"] += 1
        same_inventory(left_root, left, left_dir)
        same_inventory(right_root, right, right_dir)
        row["strict_equal"] = not (missing or extra or row["pixel_changed"] or row["dimensions_changed"])
        if diagnostic is not None:
            row["diagnostic_within_explicit_limits"] = (not (missing or extra or row["dimensions_changed"])
                and row["worst_pair_changed_pixels"] <= diagnostic[0] and row["max_channel_delta"] <= diagnostic[1])
        groups.append(row)
    keys = ("pairs", "missing", "extra", "encoded_identical", "decoded_identical", "pixel_changed",
            "dimensions_changed", "compared_pixels", "changed_pixels")
    total = {key: sum(row[key] for row in groups) for key in keys}
    total["max_channel_delta"] = max(row["max_channel_delta"] for row in groups)
    total["worst_pair_changed_pixels"] = max(row["worst_pair_changed_pixels"] for row in groups)
    total["changed_fraction"] = total["changed_pixels"] / total["compared_pixels"] if total["compared_pixels"] else None
    report = dict(schema=1, scope="explicit ordinary fixed PNG pairs", strict_equal=all(row["strict_equal"] for row in groups),
                  groups=groups, total=total)
    if diagnostic is not None:
        report["diagnostic_only"] = dict(max_changed_pixels_per_pair=diagnostic[0], max_channel_delta=diagnostic[1],
                                        all_within=all(row["diagnostic_within_explicit_limits"] for row in groups))
    return report


class SafeParser(argparse.ArgumentParser):
    def error(self, message: str) -> None:
        # argparse otherwise echoes unrecognized path arguments.
        print(json.dumps({"schema": 1, "rejected": "invalid_arguments"}, sort_keys=True))
        raise SystemExit(2)


def main(argv: list[str] | None = None) -> int:
    parser = SafeParser(description=__doc__)
    parser.add_argument("--pair", nargs=2, action="append", required=True, metavar=("BASELINE_DIR", "CANDIDATE_DIR"))
    parser.add_argument("--diagnostic-max-changed-pixels", type=int)
    parser.add_argument("--diagnostic-max-channel-delta", type=int)
    args = parser.parse_args(argv)
    diagnostic = None
    pixels, delta = args.diagnostic_max_changed_pixels, args.diagnostic_max_channel_delta
    if pixels is not None or delta is not None:
        if pixels is None or delta is None or not 0 <= pixels <= MAX_PIXELS or not 0 <= delta <= 255:
            print(json.dumps({"schema": 1, "rejected": "invalid_diagnostic_limits"}, sort_keys=True))
            return 2
        diagnostic = (pixels, delta)
    try:
        report = summarize(args.pair, diagnostic)
    except Rejected as error:
        print(json.dumps({"schema": 1, "rejected": str(error)}, sort_keys=True))
        return 2
    except (OSError, RuntimeError, ValueError):
        print(json.dumps({"schema": 1, "rejected": "local_read_failed"}, sort_keys=True))
        return 2
    print(json.dumps(report, sort_keys=True, indent=2))
    return 0 if report["strict_equal"] else 1


if __name__ == "__main__":
    sys.exit(main())
