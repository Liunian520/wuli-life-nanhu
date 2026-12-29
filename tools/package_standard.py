"""Create the standard Windows, local Web and map attachments for a release."""
import base64
import hashlib
from pathlib import Path
import re
import zipfile

from build_public_web import ROOT, WEB_FILES

OUT = ROOT / "output/standard"


def archive(path, files):
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=8) as z:
        for name, data in files.items():
            z.writestr(name, data)
    with zipfile.ZipFile(path) as z:
        if z.testzip() or z.namelist() != list(files) or any(z.read(n) != b for n, b in files.items()):
            raise ValueError(f"Archive verification failed for {path.name}")


def main():
    version = re.search(r'^version = "([\d.]+)"', (ROOT / "Cargo.toml").read_text("utf8"), re.M)[1]
    prefix = f"nanhu-v{version}-"
    exe = (ROOT / "target/release/nanhu.exe").read_bytes()
    wasm = (ROOT / "target/wasm32-unknown-unknown/release/nanhu.wasm").read_bytes()
    web = {name: (ROOT / "web" / name).read_bytes() for name in WEB_FILES}
    if (ROOT / "edition.txt").read_bytes().strip() != b"standard" or not exe.startswith(b"MZ"):
        raise ValueError("Expected a standard Windows build")
    if not wasm.startswith(b"\0asm") or version.encode() not in web["controls.js"]:
        raise ValueError("Check the Web build and its version")
    controls = web["controls.js"]
    code = re.search(rb'BASE_RELEASE: .*? = \((\d+),', (ROOT / "src/update.rs").read_bytes())[1]
    if (re.findall(rb"'X-App-Version-Code':\s*'(\d+)'", controls) != [code, code]
            or re.findall(rb"'X-App-Version-Name':\s*'([0-9.]+)'", controls) != [version.encode()] * 2
            or b'id="fps"' not in web["index.html"] or b"nanhu_open_about" not in controls):
        raise ValueError("Inconsistent release or missing Web UI")
    for data in (exe, wasm):
        if any(marker in data for marker in (
                str(Path.home()).encode(), Path.home().as_posix().encode(),
                b"lnau_", b"AGENT_TOKEN", b"license_key", b"/api/v1/agent/licenses/")):
            raise ValueError("Private build data in standard package")
        if any(file.read_bytes() in data for file in (
                *ROOT.glob("web/*.mp3"), *ROOT.glob("assets/whut-*.png")) if file.stat().st_size):
            raise ValueError("Local-only artwork or recording in standard package")
        if "关于项目".encode() not in data:
            raise ValueError("Missing About page in build")
        if version.encode() not in data or b"cn.liunianai.wulilife.nanhu.pro" in data:
            raise ValueError("Unexpected version or edition")
        for model in ("guest", "mj"):
            if (ROOT / f"assets/visitors/{model}.mesh").read_bytes() not in data:
                raise ValueError(f"Missing visitor: {model}")

    OUT.mkdir(parents=True, exist_ok=True)
    windows = OUT / (prefix + "Windows-x64.zip")
    browser = OUT / (prefix + "Web.zip")
    chart = OUT / (prefix + "map.html")
    license_text = (ROOT / "LICENSE").read_bytes()
    archive(windows, {"nanhu.exe": exe, "edition.txt": b"standard\n", "LICENSE": license_text,
                      **{k: web[k] for k in ("CREDITS.txt", "OFL.txt", "title-OFL.txt")}})
    archive(browser, {**web, "nanhu.wasm": wasm, "LICENSE": license_text})
    picture = base64.b64encode((ROOT / "docs/map.png").read_bytes()).decode("ascii")
    chart.write_bytes(f"""<!doctype html>
<html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>武理人生-南湖 · 游戏地图 v{version}</title>
<style>
body{{margin:0;background:#102829;color:white;font:16px system-ui}}
header{{display:flex;align-items:center;gap:12px;flex-wrap:wrap;padding:12px 4vw}}
button{{font:inherit;color:#102829;border:0;background:#b8ece2;padding:6px 14px;border-radius:6px}}
main{{height:calc(100dvh - 80px);overflow:auto}}
img{{display:block;margin:auto;width:100%;height:100%;object-fit:contain}}
</style>
<header><strong>武理人生-南湖 · 游戏地图 v{version}</strong>
<button onclick="zoom(-1)" aria-label="缩小">−</button><button onclick="zoom(0)">适应窗口</button>
<button onclick="zoom(1)" aria-label="放大">＋</button></header>
<main><img alt="普通漫游地图，游戏内按 M 查看" src="data:image/png;base64,{picture}"></main>
<script>
let scale=1;
function zoom(step){{
  const view=document.querySelector('main'), img=view.firstChild;
  const next=step?Math.max(1,Math.min(5,scale+step*0.5)):1;
  const x=(view.scrollLeft+view.clientWidth/2)/scale,y=(view.scrollTop+view.clientHeight/2)/scale;
  img.style.width=img.style.height=next*100+'%';
  view.scrollTo(next*x-view.clientWidth/2,next*y-view.clientHeight/2);
  scale=next;
}}
</script></html>""".encode())
    (OUT / "SHA256SUMS.txt").write_bytes("".join(
        f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n"
        for p in (windows, browser, chart)
    ).encode())


if __name__ == "__main__":
    main()
