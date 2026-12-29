"""Build the public browser bundle in isolation. Does not upload anything."""
import base64
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "output" / "public-web"
TARGET = "wasm32-unknown-unknown"
WEB_FILES = (
    "index.html", "touch.css", "touch.js", "delivery.js", "controls.js", "mq_js_bundle.js",
    "CREDITS.txt", "OFL.txt", "title-OFL.txt", "macroquad-LICENSE.txt",
    "miniquad-LICENSE.txt",
)


def build(work):
    # build.rs detects optional local assets even on standard builds.
    src = work / "source"
    src.mkdir()
    for name in ("Cargo.toml", "Cargo.lock", "build.rs"):
        shutil.copyfile(ROOT / name, src / name)
    exclude = shutil.ignore_patterns(
        "whut-*.png", "*.mp3", "*.tmp", "*.pem", "*.pfx", "*.key",
        ".env*", ".git", "target", "pro",
    )
    for name in ("src", "vendor", "assets", "workshop/packs"):
        shutil.copytree(ROOT / name, src / name, ignore=exclude)
    (src / "web").mkdir()
    for name in WEB_FILES:
        shutil.copyfile(ROOT / "web" / name, src / "web" / name)
    env = os.environ.copy()
    # The public release can stream the invasion-only resources after the
    # title loads. Ordinary cargo builds still embed every asset for offline use.
    pack = bytearray()
    offsets = []
    assets = set()
    for file in (src / "src/invasion").rglob("*.rs"):
        assets.update(re.findall(r'raid_asset!\("([\w.-]+)"\)', file.read_text(encoding="utf8")))
    if not assets:
        raise ValueError("No invasion resources found")
    for name in sorted(assets):
        content = (src / "assets" / name).read_bytes()
        offsets.append(f"{name}:{len(pack)}:{len(content)}")
        pack.extend(content)
    env["NANHU_WEB_PACK"] = ",".join(offsets)
    for name in ("NANHU_PRO", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
        env.pop(name, None)
    env["CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS"] = " ".join(
        f"--remap-path-prefix={origin}=/build"
        for origin in dict.fromkeys([str(src), src.as_posix(), str(Path.home()), Path.home().as_posix()])
    )
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--target", TARGET,
         "--target-dir", str(work / "build")],
        cwd=src, env=env, check=True,
    )
    wasm = (work / "build" / TARGET / "release" / "nanhu.wasm").read_bytes()
    if not wasm.startswith(b"\0asm\1\0\0\0"):
        raise ValueError("Missing WebAssembly header")
    files = {name: (src / "web" / name).read_bytes() for name in WEB_FILES}
    files["nanhu.wasm"] = wasm
    files["raid.bin"] = bytes(pack)
    marker = b"'embedded-raid-assets'"
    if files["controls.js"].count(marker) != 1:
        raise ValueError("Missing raid bundle reference")
    files["controls.js"] = files["controls.js"].replace(marker, f"'{digest(pack)}'".encode())
    files["project-LICENSE.txt"] = (ROOT / "LICENSE").read_bytes()
    files["ProggyClean-LICENSE.txt"] = (src / "vendor/macroquad/LICENSE-ProggyClean").read_bytes()
    return files


def digest(data):
    return hashlib.sha256(data).hexdigest()


def stamp(files, parent, child):
    url = child + "?v=" + digest(files[child])[:16]
    text, count = re.subn(
        re.escape(child) + r"\?v=[\w.-]+", url, files[parent].decode("utf8")
    )
    if count != 1:
        raise ValueError(f"Expected one versioned {child} reference in {parent}")
    files[parent] = text.encode("utf8")


def package(files, folder):
    # Use versioned paths, since the edge may ignore query parameters.
    assets = {}
    for name in ("nanhu.wasm", "raid.bin"):
        data = files[name]
        compressed = gzip.compress(data, compresslevel=6, mtime=0)
        size = (len(compressed) + 2) // 3
        parts = []
        for i in range(3):
            chunk = compressed[i * size:(i + 1) * size]
            key = f"{name.split('.')[0]}-{i}-{digest(chunk)[:16]}.bin"
            files[key] = chunk
            parts.append(key)
        assets[name] = dict(hash=digest(data), size=len(data), parts=parts, compressed=len(compressed))
    title = base64.b64encode((ROOT / "assets/title.ttf").read_bytes())
    files["index.html"] = files["index.html"].replace(
        b"/*BOOT_FONT*/",
        b"@font-face{font-family:BootTitle;src:url(data:font/ttf;base64," + title + b");font-display:swap}",
    )
    marker = b"/*PUBLIC_ASSETS*/null"
    if files["delivery.js"].count(marker) != 1:
        raise ValueError("Missing delivery manifest placeholder")
    files["delivery.js"] = files["delivery.js"].replace(marker, json.dumps(assets).encode())
    stamp(files, "controls.js", "nanhu.wasm")
    for name in ("mq_js_bundle.js", "touch.css", "touch.js", "delivery.js", "controls.js"):
        stamp(files, "index.html", name)
    blocked = (
        str(Path.home()).encode(), Path.home().as_posix().encode(), b"AGENT_TOKEN",
        b"/api/v1/agent/licenses/", b"lnau_", b"cn.liunianai.wulilife.nanhu.pro",
        b"license_key", b"nanhu-pro.exe",
    )
    site = folder / "site"
    site.mkdir(parents=True)
    manifest = {}
    for name, data in sorted(files.items()):
        if any(marker in data for marker in blocked):
            raise ValueError(f"Non-public content in {name}")
        (site / name).write_bytes(data)
        manifest[name] = digest(data)
    (folder / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf8")
    checksums = "".join(f"{value}  {name}\n" for name, value in manifest.items())
    (folder / "checksums").write_bytes(checksums.encode())
    with tarfile.open(folder / "site.tar.gz", "w:gz", compresslevel=6) as archive:
        for name in manifest:
            # Do not distribute local account names or original file times.
            member = tarfile.TarInfo(name)
            member.size = len(files[name])
            with (site / name).open("rb") as stream:
                archive.addfile(member, stream)
    return digest(checksums.encode())[:16]


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
        work = Path(tmp)
        bundle = work / "bundle"
        version = package(build(work), bundle)
        dest = OUTPUT / version
        if dest.exists():
            for item in bundle.rglob("*"):
                if item.is_file() and item.name != "site.tar.gz":
                    if (dest / item.relative_to(bundle)).read_bytes() != item.read_bytes():
                        raise ValueError(f"Existing bundle has changed: {dest}")
        else:
            bundle.rename(dest)
        print(f"Public web release {version} in {dest}")


if __name__ == "__main__":
    main()
