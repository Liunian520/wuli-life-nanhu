"""Read-only identity and framing of flat, ordinary public local Web previews.

No browser, network, Git, build, file writes or publication. This is a snapshot
integrity check, not a WebAssembly semantic validator or a source-build proof.
"""
from __future__ import annotations

import argparse
import hashlib
from html.parser import HTMLParser
import json
import os
from pathlib import Path
import re
import stat
import sys

REQUIRED = {
    "index.html", "touch.css", "touch.js", "delivery.js", "controls.js",
    "mq_js_bundle.js", "nanhu.wasm",
}
OPTIONAL = {
    "CREDITS.txt", "OFL.txt", "title-OFL.txt", "macroquad-LICENSE.txt",
    "miniquad-LICENSE.txt", "project-LICENSE.txt", "ProggyClean-LICENSE.txt",
}
SOURCE_WEB = REQUIRED - {"nanhu.wasm"}
SCRIPT_ORDER = ["mq_js_bundle.js", "touch.js", "delivery.js", "controls.js"]
SCRIPT_LIMIT = 2 * 1024 * 1024
WASM_LIMIT = 96 * 1024 * 1024
MANIFEST_LIMIT = 256 * 1024
CHUNK = 128 * 1024
MAX_SECTIONS = 4096


class Invalid(ValueError):
    """Only controlled messages, never an arbitrary OS path or file content."""


def reparse(st):
    return bool(getattr(st, "st_file_attributes", 0) &
                getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400))


def local_path(raw):
    # Explicit local absolute names only. UNC/device paths, relative paths,
    # and parent traversals are never necessary for the flat preview.
    if not isinstance(raw, (str, os.PathLike)):
        raise Invalid("an explicit local path is required")
    text = os.fspath(raw)
    p = Path(text)
    if not p.is_absolute() or text.startswith(("\\", "//")) or ".." in p.parts:
        raise Invalid("use an absolute local path without parent traversal")
    if p == Path(p.anchor):
        raise Invalid("a volume root is not a preview")
    if os.name == "nt":
        for part in p.parts[1:]:
            if part.endswith((".", " ")) or any(c in part for c in '<>:"|?*'):
                raise Invalid("ambiguous or special local path component")
            if re.fullmatch(r"(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?", part, re.IGNORECASE):
                raise Invalid("reserved local device path is not supported")
        import ctypes
        drive_type = ctypes.windll.kernel32.GetDriveTypeW(ctypes.c_wchar_p(p.anchor))
        if drive_type not in (2, 3, 6):
            raise Invalid("only a local drive is supported")
    return p


def check_ancestors(p):
    # lstat each ancestor from the volume root before descending.
    # A symlink/junction in any component is rejected, not resolved.
    for parent in reversed(p.parents):
        st = parent.lstat()
        if not stat.S_ISDIR(st.st_mode) or reparse(st) or stat.S_ISLNK(st.st_mode):
            raise Invalid("a path component is not an ordinary directory")


def directory(raw):
    p = local_path(raw)
    check_ancestors(p)
    st = p.lstat()
    if not stat.S_ISDIR(st.st_mode) or reparse(st) or stat.S_ISLNK(st.st_mode):
        raise Invalid("preview/source root must be an ordinary directory")
    return p, fingerprint(st)


def fingerprint(st):
    # No path or timestamps appear in a manifest. These values only detect
    # ordinary changes/read races during this invocation.
    return (
        st.st_dev, st.st_ino, st.st_mode, st.st_size, st.st_mtime_ns,
        st.st_ctime_ns, st.st_nlink, getattr(st, "st_file_attributes", 0),
    )


def regular(p, limit):
    check_ancestors(p)
    st = p.lstat()
    if not stat.S_ISREG(st.st_mode) or reparse(st) or stat.S_ISLNK(st.st_mode):
        raise Invalid("a required file is not an ordinary regular file")
    if st.st_nlink != 1:
        raise Invalid("linked files are not accepted")
    if not 0 < st.st_size <= limit:
        raise Invalid("a file is empty or exceeds its size bound")
    return st


def checked_open(p, expected):
    check_ancestors(p)
    flags = os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0)
    fd = os.open(p, flags)
    try:
        st = os.fstat(fd)
        if fingerprint(st) != fingerprint(expected) or reparse(st) or not stat.S_ISREG(st.st_mode):
            raise Invalid("a file changed before it could be read")
        return os.fdopen(fd, "rb")
    except BaseException:
        os.close(fd)
        raise


def unchanged(p, expected, stream):
    if fingerprint(os.fstat(stream.fileno())) != fingerprint(expected):
        raise Invalid("a file changed while being read")
    if fingerprint(p.lstat()) != fingerprint(expected):
        raise Invalid("a file changed while being read")


def bounded_text(p, expected):
    with checked_open(p, expected) as stream:
        data = stream.read(expected.st_size + 1)
        if len(data) != expected.st_size:
            raise Invalid("a file length changed while being read")
        unchanged(p, expected, stream)
    return data


class WasmReader:
    """Hash a single bounded stream while checking section framing."""

    def __init__(self, stream, size):
        self.stream, self.remaining = stream, size
        self.digest = hashlib.sha256()

    def take(self, n):
        if n > self.remaining:
            raise Invalid("WASM framing is truncated")
        data = self.stream.read(n)
        if len(data) != n:
            raise Invalid("WASM framing is truncated")
        self.remaining -= n
        self.digest.update(data)
        return data

    def varuint(self):
        value = 0
        for i in range(5):
            byte = self.take(1)[0]
            if i == 4 and byte > 0x0F:
                raise Invalid("WASM section length exceeds varuint32")
            value |= (byte & 0x7F) << (7 * i)
            if not byte & 0x80:
                return value
        raise Invalid("WASM section length is not terminated")

    def skip(self, n):
        if n > self.remaining:
            raise Invalid("WASM section exceeds the file boundary")
        while n:
            amount = min(n, CHUNK)
            self.take(amount)
            n -= amount

    def scan(self):
        if self.take(8) != b"\0asm\1\0\0\0":
            raise Invalid("expected a WebAssembly v1 binary header")
        sections = set()
        count = 0
        essential = {1, 3, 7, 10}
        while self.remaining:
            if count >= MAX_SECTIONS:
                raise Invalid("WASM section-count bound exceeded")
            section = self.take(1)[0]
            if section > 13:
                raise Invalid("unknown WASM section id")
            if section and section in sections:
                raise Invalid("duplicate WASM standard section")
            length = self.varuint()
            if section in essential and length == 0:
                raise Invalid("empty required WASM section")
            self.skip(length)
            if section:
                sections.add(section)
            count += 1
        if not essential.issubset(sections):
            raise Invalid("WASM lacks expected application section framing")
        return {"version": 1, "sections": count, "standard_ids": sorted(sections)}


def scan_wasm(p, expected):
    with checked_open(p, expected) as stream:
        reader = WasmReader(stream, expected.st_size)
        info = reader.scan()
        if stream.read(1):
            raise Invalid("WASM file grew while being read")
        unchanged(p, expected, stream)
        return reader.digest.hexdigest(), info


class Startup(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.scripts = []
        self.styles = []

    def handle_starttag(self, tag, attrs):
        if tag not in {"script", "link"}:
            return
        names = [name for name, _ in attrs]
        if len(names) != len(set(names)):
            raise Invalid("duplicate startup resource attribute")
        a = dict(attrs)
        if tag == "script" and "src" in a:
            self.scripts.append(a["src"])
        if tag == "link":
            rel = (a.get("rel") or "").lower()
            if rel == "stylesheet":
                self.styles.append(a.get("href"))
            elif rel == "icon" and a.get("href") == "data:,":
                pass
            else:
                raise Invalid("unexpected static startup link")


def token(value, name):
    if not isinstance(value, str):
        raise Invalid("missing startup resource reference")
    pattern = rf"(?:\./)?{re.escape(name)}\?v=([A-Za-z0-9_.-]{{1,64}})"
    match = re.fullmatch(pattern, value)
    if not match:
        raise Invalid("unsafe or mismatched startup resource reference")
    return match.group(1)


def startup_graph(data):
    try:
        html = data["index.html"].decode("utf-8")
        controls = data["controls.js"].decode("utf-8")
        delivery = data["delivery.js"].decode("utf-8")
    except UnicodeError:
        raise Invalid("startup files must use UTF-8") from None
    parser = Startup()
    parser.feed(html)
    parser.close()
    if len(parser.styles) != 1 or len(parser.scripts) != len(SCRIPT_ORDER):
        raise Invalid("startup dependency count differs")
    result = {"style": {"file": "touch.css", "version_token": token(parser.styles[0], "touch.css")},
              "scripts": [{"file": name, "version_token": token(value, name)}
                          for name, value in zip(SCRIPT_ORDER, parser.scripts)]}
    refs = re.findall(r"\bstart\(\s*(['\"])([^'\"]*\.wasm[^'\"]*)\1\s*\)", controls)
    if len(refs) != 1 or controls.count("nanhu.wasm") != 1:
        raise Invalid("expected exactly one raw WASM startup reference")
    result["wasm"] = {"file": "nanhu.wasm", "version_token": token(refs[0][1], "nanhu.wasm")}
    if delivery.count("/*PUBLIC_ASSETS*/") != 1 or not re.search(
        r"\bconst\s+files\s*=\s*/\*PUBLIC_ASSETS\*/null\s*;", delivery
    ):
        raise Invalid("expected the flat raw local delivery variant")
    result["delivery"] = "raw"
    return result


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True,
                      allow_nan=False).encode("ascii")


def bundle_digest(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def names_in(root):
    return {child.name for child in root.iterdir()}


def inspect_preview(raw):
    root, initial_root = directory(raw)
    names = names_in(root)
    if not REQUIRED.issubset(names) or not names.issubset(REQUIRED | OPTIONAL):
        raise Invalid("preview must have exactly the required flat files and known optional credits")
    # Validate every name and file type before opening any contents.
    attrs = {name: regular(root / name, WASM_LIMIT if name == "nanhu.wasm" else SCRIPT_LIMIT)
             for name in sorted(names)}
    rows, content, info = [], {}, None
    for name, st in attrs.items():
        if fingerprint(root.lstat()) != initial_root:
            raise Invalid("preview directory changed before read")
        if name == "nanhu.wasm":
            sha, info = scan_wasm(root / name, st)
        else:
            data = bounded_text(root / name, st)
            sha = hashlib.sha256(data).hexdigest()
            if name in SOURCE_WEB:
                content[name] = data
        rows.append({"name": name, "size": st.st_size, "sha256": sha})
    # Detect a changed directory or any concurrently replaced entry before
    # producing the manifest. It describes a snapshot, not later integrity.
    if names_in(root) != names or fingerprint(root.lstat()) != initial_root:
        raise Invalid("preview inventory changed while being read")
    for name, st in attrs.items():
        if fingerprint((root / name).lstat()) != fingerprint(st):
            raise Invalid("preview file changed while being read")
    report = {"schema": 1, "kind": "ordinary-flat-local-preview", "files": rows,
              "startup": startup_graph(content), "wasm_framing": info}
    report["bundle_sha256"] = bundle_digest(report)
    return report


def reject_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise Invalid("duplicate manifest key")
        result[key] = value
    return result


def reject_constant(_):
    raise Invalid("non-finite manifest number")


def read_manifest(raw):
    p = local_path(raw)
    check_ancestors(p)
    st = regular(p, MANIFEST_LIMIT)
    data = bounded_text(p, st)
    try:
        value = json.loads(data, object_pairs_hook=reject_pairs, parse_constant=reject_constant)
    except (UnicodeError, json.JSONDecodeError, RecursionError):
        raise Invalid("invalid expected manifest JSON") from None
    if not isinstance(value, dict):
        raise Invalid("expected manifest must be an object")
    if set(value) != {"schema", "kind", "files", "startup", "wasm_framing", "bundle_sha256"}:
        raise Invalid("manifest fields differ")
    if type(value["schema"]) is not int or value["schema"] != 1 or value["kind"] != "ordinary-flat-local-preview":
        raise Invalid("unsupported manifest schema or kind")
    claimed = value["bundle_sha256"]
    if not isinstance(claimed, str) or not re.fullmatch(r"[0-9a-f]{64}", claimed):
        raise Invalid("invalid manifest bundle hash")
    body = {key: item for key, item in value.items() if key != "bundle_sha256"}
    try:
        actual = bundle_digest(body)
    except (ValueError, TypeError, RecursionError):
        raise Invalid("invalid manifest value") from None
    if actual != claimed:
        raise Invalid("manifest bundle hash does not match its contents")
    return value


def compare_manifest(report, expected):
    if canonical(report) != canonical(expected):
        raise Invalid("preview differs from the expected manifest")


def verify_source_web(raw, report):
    root, initial_root = directory(raw)
    # Only the six explicit source web files are opened. No source repository
    # inventory, Git history, other assets or private material is read.
    attrs = {name: regular(root / name, SCRIPT_LIMIT) for name in sorted(SOURCE_WEB)}
    actual = {row["name"]: row for row in report["files"]}
    for name, st in attrs.items():
        if fingerprint(root.lstat()) != initial_root:
            raise Invalid("source web directory changed before read")
        data = bounded_text(root / name, st)
        if st.st_size != actual[name]["size"] or hashlib.sha256(data).hexdigest() != actual[name]["sha256"]:
            raise Invalid("source web files differ from the preview")
    if fingerprint(root.lstat()) != initial_root or any(
        fingerprint((root / name).lstat()) != fingerprint(st) for name, st in attrs.items()
    ):
        raise Invalid("source web snapshot changed while being read")


class Parser(argparse.ArgumentParser):
    def error(self, _):
        raise Invalid("invalid arguments; use --help")


def main(argv=None):
    try:
        parser = Parser(prog="verify_local_preview.py", description=__doc__)
        sub = parser.add_subparsers(dest="command", required=True, parser_class=Parser)
        for name in ("inspect", "verify"):
            cmd = sub.add_parser(name)
            cmd.add_argument("preview", help="explicit absolute raw local preview directory")
            if name == "verify":
                cmd.add_argument("manifest", help="absolute expected manifest JSON file")
            cmd.add_argument("--source-web", help="optional absolute directory of six source web files")
        args = parser.parse_args(argv)
        # Verify the expected sidecar before reading preview contents.
        expected = read_manifest(args.manifest) if args.command == "verify" else None
        report = inspect_preview(args.preview)
        if args.source_web:
            verify_source_web(args.source_web, report)
        if expected is not None:
            compare_manifest(report, expected)
        print(json.dumps(report, sort_keys=True, indent=2, ensure_ascii=True))
        return 0
    except Invalid as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=True))
        return 1
    except Exception:
        # OS errors may contain private paths. Do not echo them.
        print(json.dumps({"ok": False, "error": "preview or manifest is unavailable or changed"}))
        return 1


if __name__ == "__main__":
    sys.exit(main())
