"""Read-only diagnostic of explicitly selected installed local QA toolchain."""
from __future__ import annotations

import argparse
import importlib.metadata
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys

SEMVER = re.compile(r"[0-9]{1,4}\.[0-9]{1,4}\.[0-9]{1,4}(?:[-+][A-Za-z0-9.-]{1,32})?")
PY_VERSION = re.compile(r"(?:[0-9]{1,4}\.){1,3}[0-9]{1,4}[A-Za-z0-9.+-]{0,32}")
STABLE_RUST = re.compile(r"1\.[0-9]{1,4}\.[0-9]{1,4}")
MAX_METADATA = 128 * 1024
MAX_OUTPUT = 64 * 1024
TARGET = "wasm32-unknown-unknown"


class Issue(Exception):
    """Fixed non-sensitive diagnostic code."""


def fail(reason):
    raise Issue(reason)


def local_path(raw, directory=False):
    p = Path(raw)
    if not p.is_absolute() or ".." in p.parts or (os.name == "nt" and not re.fullmatch(r"[A-Za-z]:", p.drive)):
        fail("unsafe_local_path")
    try:
        for entry in reversed((p, *p.parents)):
            info = entry.lstat()
            if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & 0x400:
                fail("linked_local_path")
            if entry != p or directory:
                if not stat.S_ISDIR(info.st_mode):
                    fail("unexpected_local_type")
            elif not stat.S_ISREG(info.st_mode):
                fail("unexpected_local_type")
        if os.path.normcase(str(p.resolve(strict=True))) != os.path.normcase(str(p)):
            fail("unsafe_local_path")
    except FileNotFoundError:
        fail("local_item_missing")
    except OSError:
        fail("local_item_unavailable")
    return p


def exe_name(name):
    return name + (".exe" if os.name == "nt" else "")


def direct_rust_bin(raw):
    p = local_path(raw, directory=True)
    # Direct installed toolchain layout; never invoke generic PATH shims or
    # cargo/bin rustup proxies. The caller must choose a trusted installed bin.
    if (p.name.lower() != "bin" or p.parent.parent.name.lower() != "toolchains"
            or not (p.parent / "lib" / "rustlib").is_dir()):
        fail("direct_rust_toolchain_required")
    if p.parent.name.lower() in {".cargo", "cargo", ".rustup", "rustup"}:
        fail("direct_rust_toolchain_required")
    local_path(str(p.parent / "lib" / "rustlib"), directory=True)
    return p


def fixed_command(exe, args, rust_bin):
    # Absolute previously validated executable only. No shell, user script,
    # arbitrary command, package manager, proxy, or install operation.
    basics = {"SYSTEMROOT", "WINDIR", "COMSPEC", "TEMP", "TMP", "LANG", "LC_ALL", "LC_CTYPE"}
    env = {k: v for k, v in os.environ.items() if k.upper() in basics}
    dirs = [str(exe.parent)]
    if rust_bin:
        dirs.append(str(rust_bin))
    if os.name == "nt" and os.environ.get("SystemRoot"):
        dirs.append(str(Path(os.environ["SystemRoot"]) / "System32"))
    env["PATH"] = os.pathsep.join(dirs)
    env.update(CARGO_NET_OFFLINE="true", RUSTUP_NO_UPDATE_CHECK="1", RUSTUP_AUTO_INSTALL="0")
    try:
        result = subprocess.run([str(exe), *args], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, env=env, timeout=10, check=False)
    except (OSError, subprocess.TimeoutExpired):
        fail("installed_version_probe_failed")
    if result.returncode or len(result.stdout) > MAX_OUTPUT or len(result.stderr) > MAX_OUTPUT:
        fail("installed_version_probe_failed")
    try:
        return result.stdout.decode("utf-8", errors="strict").strip()
    except UnicodeError:
        fail("invalid_version_output")


def version_line(output, prefix):
    first = output.splitlines()[0] if output else ""
    match = re.match(rf"^{re.escape(prefix)}\s+({SEMVER.pattern})(?:\s|$)", first)
    if not match:
        fail("invalid_version_output")
    return match.group(1)


def rust_versions(bin_dir, runner):
    versions = {}
    for name, prefix, args in (("rustc", "rustc", ["--version", "--verbose"]),
                               ("cargo", "cargo", ["--version"]),
                               ("cargo-clippy", "clippy", ["--version"])):
        exe = local_path(str(bin_dir / exe_name(name)))
        versions[name] = version_line(runner(exe, args, bin_dir), prefix)
    # Driver existence is required, but not started.
    local_path(str(bin_dir / exe_name("clippy-driver")))
    return versions


def minor(v):
    return tuple(int(x) for x in re.match(r"^(\d+)\.(\d+)\.(\d+)", v).groups())


def consistency(versions, expected):
    rust, cargo, clippy = (minor(versions[n]) for n in ("rustc", "cargo", "cargo-clippy"))
    # Clippy 0.1.N tracks Rust 1.N; Rust and Cargo release families should agree.
    coherent = (versions["rustc"] == versions["cargo"] and rust == cargo and rust[0] == 1
                and clippy[:2] == (0, 1) and clippy[2] == rust[1])
    return dict(ok=coherent and versions["rustc"] == expected, expected_rust=expected,
                installed_rust=versions["rustc"], installed_cargo=versions["cargo"],
                installed_clippy=versions["cargo-clippy"], same_release_family=coherent,
                expected_matches=versions["rustc"] == expected)


def wasm_target(bin_dir, runner):
    compiler = local_path(str(bin_dir / exe_name("rustc")))
    reported = runner(compiler, ["--print", "target-libdir", "--target", TARGET], bin_dir)
    expected = bin_dir.parent / "lib" / "rustlib" / TARGET / "lib"
    root = local_path(reported, directory=True)
    if os.path.normcase(str(root)) != os.path.normcase(str(expected)):
        fail("unexpected_target_directory")
    seen = {"std": False, "core": False, "alloc": False}
    with os.scandir(root) as items:
        for i, item in enumerate(items):
            if i >= 512:
                fail("target_metadata_limit")
            for name in seen:
                if re.fullmatch(rf"lib{name}-[A-Za-z0-9]+\.rlib", item.name):
                    local_path(str(root / item.name))
                    seen[name] = True
    return dict(ok=all(seen.values()), target=TARGET, std=seen["std"], core=seen["core"], alloc=seen["alloc"])


def read_metadata(raw):
    p = local_path(raw)
    if p.name != "package.json":
        fail("explicit_package_metadata_required")
    before = p.stat()
    if not 0 < before.st_size <= MAX_METADATA:
        fail("package_metadata_limit")
    with p.open("rb") as stream:
        data = stream.read(before.st_size + 1)
        after = os.fstat(stream.fileno())
    local_path(str(p))
    final = p.stat()
    identity = lambda s: (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_ctime_ns)
    if before.st_size != len(data) or identity(before) != identity(after) or identity(before) != identity(final):
        fail("package_metadata_changed")
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                fail("invalid_package_metadata")
            result[key] = value
        return result
    try:
        obj = json.loads(data, object_pairs_hook=unique)
        name, version = obj.get("name"), obj.get("version")
        if name not in {"playwright", "playwright-core"} or not isinstance(version, str) or not SEMVER.fullmatch(version):
            fail("invalid_package_metadata")
        return name, version
    except (ValueError, UnicodeError, AttributeError):
        fail("invalid_package_metadata")


def node_metadata(node, metadata, runner):
    p = local_path(node)
    if p.name.lower() != exe_name("node"):
        fail("direct_node_required")
    output = runner(p, ["--version"], None)
    if not output.startswith("v") or not SEMVER.fullmatch(output[1:]):
        fail("invalid_version_output")
    name, v = read_metadata(metadata)
    return dict(ok=True, node=output[1:], playwright_package=name, playwright_version=v,
                package_metadata_only=True)


def python_metadata():
    versions = {"python": ".".join(str(x) for x in sys.version_info[:3])}
    for package, key in (("Pillow", "pillow"), ("fonttools", "fonttools")):
        try:
            value = importlib.metadata.version(package)
            versions[key] = value if PY_VERSION.fullmatch(value) else None
        except importlib.metadata.PackageNotFoundError:
            versions[key] = None
    return dict(ok=all(v is not None for v in versions.values()), **versions, metadata_only=True)


def outcome(fn):
    try:
        return fn()
    except Issue as error:
        return {"ok": False, "issue": str(error)}
    except (OSError, RuntimeError, ValueError, UnicodeError):
        return {"ok": False, "issue": "local_probe_failed"}


def inspect(rust_bin, expected, node, metadata, runner=fixed_command, python_probe=python_metadata):
    if not STABLE_RUST.fullmatch(expected):
        fail("explicit_stable_rust_version_required")
    try:
        installed = direct_rust_bin(rust_bin)
        versions = rust_versions(installed, runner)
        rust = {"ok": True, **versions, "direct_installed_layout": True}
    except Issue as error:
        installed = None
        versions = None
        rust = {"ok": False, "issue": str(error)}
    compare = consistency(versions, expected) if versions else {"ok": False, "issue": "rust_version_unavailable", "expected_rust": expected}
    wasm = outcome(lambda: wasm_target(installed, runner)) if installed else {"ok": False, "issue": "rust_toolchain_unavailable"}
    node_result = outcome(lambda: node_metadata(node, metadata, runner))
    python_result = outcome(python_probe)
    checks = {"direct_rust_versions": rust, "explicit_rust_expectation": compare, "installed_wasm_target": wasm,
              "installed_node_playwright_metadata": node_result, "installed_python_metadata": python_result}
    return dict(schema=1, checks=checks, strict_match=all(x["ok"] for x in checks.values()),
                expected_version_supplied_not_remote_ci=True, build_or_release_approval=False)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        print(json.dumps({"schema": 1, "issue": "invalid_arguments", "strict_match": False}, sort_keys=True))
        raise SystemExit(2)


def main(argv=None):
    parser = Parser(description=__doc__)
    parser.add_argument("--rust-bin", required=True)
    parser.add_argument("--expected-rust", required=True)
    parser.add_argument("--node", required=True)
    parser.add_argument("--playwright-metadata", required=True)
    args = parser.parse_args(argv)
    try:
        result = inspect(args.rust_bin, args.expected_rust, args.node, args.playwright_metadata)
    except Issue as error:
        print(json.dumps({"schema": 1, "strict_match": False, "issue": str(error)}, sort_keys=True))
        return 2
    print(json.dumps(result, sort_keys=True, indent=2))
    return 0 if result["strict_match"] else 1


if __name__ == "__main__":
    sys.exit(main())
