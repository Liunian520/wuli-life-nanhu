"""Enforce release-size and asset budgets on the actual Windows and WASM builds."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import zlib

# Bytes, not rounded MiB. Allow modest compiler / linker variation. Rebaseline
# explicitly after a measured review, never from the candidate's own results.
LIMITS = {
    "exe": 31_800_000, "exe_deflate": 26_400_000,
    "wasm": 28_200_000, "wasm_deflate": 24_300_000,
    "assets": 22_900_000, "raid": 5_850_000, "field": 11_200_000,
    "web_shell": 195_000,
}
MAX_ASSET_GROWTH = 128 * 1024
MAX_NEW_ASSET = 256 * 1024


def deflated(path):
    # The standard ZIP writer uses level 8 with raw DEFLATE.
    encoder = zlib.compressobj(8, wbits=-15)
    size = 0
    with path.open("rb") as file:
        while True:
            chunk = file.read(256 * 1024)
            if not chunk:
                break
            size += len(encoder.compress(chunk))
    return size + len(encoder.flush())


def asset_sizes(root):
    return {p.relative_to(root).as_posix(): p.stat().st_size
            for p in (root / "assets").rglob("*") if p.is_file()}


def baseline(root, revision):
    commit = subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", revision + "^{commit}"],
        cwd=root, text=True).strip()
    raw = subprocess.check_output(
        ["git", "ls-tree", "-rlz", commit, "--", "assets"], cwd=root)
    result = {}
    for row in raw.split(b"\0"):
        if row:
            meta, name = row.split(b"\t", 1)
            result[name.decode("utf8")] = int(meta.split()[-1])
    return result


def measure(root, exe, wasm, sizes):
    result = {"assets": sum(sizes.values()), "raid": 0, "field": 0}
    for key, path, magic in (("exe", exe, b"MZ"), ("wasm", wasm, b"\0asm\x01\0\0\0")):
        with path.open("rb") as file:
            if file.read(len(magic)) != magic:
                raise ValueError("Invalid release binary: " + str(path))
        result[key] = path.stat().st_size
        result[key + "_deflate"] = deflated(path)
    # Match the literal, deduplicated resources used by build_public_web.py.
    packs = set()
    for file in (root / "src/invasion").rglob("*.rs"):
        packs.update(re.findall(r'raid_asset!\("((?:field/)?[\w.-]+)"\)',
                                file.read_text(encoding="utf8")))
    for name in packs:
        result["field" if name.startswith("field/") else "raid"] += sizes["assets/" + name]
    if not result["field"] or not result["raid"]:
        raise ValueError("Missing standalone resource packs")
    result["web_shell"] = sum(f.stat().st_size for f in (root / "web").iterdir()
                              if f.suffix in (".js", ".html", ".css"))
    return result


def violations(metrics, sizes, previous):
    problems = [f"{key}: {metrics[key]} > {cap} bytes"
                for key, cap in LIMITS.items() if metrics[key] > cap]
    if previous is not None:
        growth = sum(sizes.values()) - sum(previous.values())
        if growth > MAX_ASSET_GROWTH:
            problems.append(f"assets grew by {growth} bytes (limit {MAX_ASSET_GROWTH})")
        for name, size in sizes.items():
            if size > MAX_NEW_ASSET and name not in previous:
                # A lossless replacement must reduce size at the same logical path.
                stem = name.rsplit(".", 1)[0]
                if any(k.rsplit(".", 1)[0] == stem and n >= size and k not in sizes
                       for k, n in previous.items()):
                    continue
                problems.append(f"new asset above {MAX_NEW_ASSET} bytes: {name}")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", help="target branch commit for per-PR growth checks")
    parser.add_argument("--exe", type=Path, default=Path("target/release/nanhu.exe"))
    parser.add_argument("--wasm", type=Path,
                        default=Path("target/wasm32-unknown-unknown/release/nanhu.wasm"))
    args = parser.parse_args()
    root = Path.cwd()
    sizes = asset_sizes(root)
    previous = baseline(root, args.base) if args.base else None
    metrics = measure(root, args.exe, args.wasm, sizes)
    print(json.dumps(metrics, sort_keys=True))
    problems = violations(metrics, sizes, previous)
    for issue in problems:
        print("Performance budget exceeded: " + issue, file=sys.stderr)
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
