"""Read raw Git objects without executing code from proposed commits.

Run from the public checkout before pushing: python -I tools/check_public_history.py HEAD
Pass each proposed tip (including tags). The scan follows *all* parents.
"""
import os
import re
import subprocess
import sys

ENV = dict(os.environ, GIT_NO_REPLACE_OBJECTS="1", GIT_TERMINAL_PROMPT="0")
LIMIT = 32 * 1024 * 1024
PATH = re.compile(
    rb"(?:^|/)(?:pro(?:/|$)|\.env[^/]*$|pro[_-](?:hook|protocol|entry)\."
    rb"|build[_-]pro\.|nanhu-pro\.|id_(?:rsa|ed25519)$|whut-[^/]*\.png$)"
    rb"|\.(?:pfx|p12|pem|key|jks|keystore|exe|dll|wasm|zip|7z|rar|bundle|mp3|tgz|tar|gz)$",
    re.I,
)
# Match declarations, internal documentation and service access even in renamed files.
PRIVATE = re.compile(
    rb"pro[_]edition|nanhu[_]pro|pro[_]hook|free[_-]?play|pro[/\\](?:mod|license|config)"
    rb"|nanhu[.]pro\b|wuli-life-nanhu[-]pro|sealed[_]payload|signing[_]kid"
    rb"|agent[_]token|license[_]key|liunian[ ]license|/api/v1/(?:agent/)?licen[s]es?\b"
    rb"|lnau[_]|lnlic[1]\.|activate[_]license|license[_]engine"
    + "|畅玩模(?:式)|卡(?:密)".encode(), re.I,
)
CREDENTIAL = re.compile(
    rb"-----BEGIN [A-Z0-9 ]{0,32}PRIVATE KEY-----|github_pat_[\w]{38,}|gh[pousr]_\w{32,}"
    rb"|(?:AKIA|ASIA)[A-Z0-9]{16}|https?://[^/\s:@]+:[^/\s@]{6,}@"
    rb"|(?:api[_-]?key|access[_-]?token|signing[_-]?key|private[_-]?key|client[_-]?secret"
    rb"|password|activation[_-]?code|card[_-]?key)[\s'\"=:>]{1,16}(?!self\.password,)[\w/+.-]{10,}"
    rb"|bearer\s+[\w.-]{16,}", re.I,
)
# Only allow exact inert lines used to register a cfg name or reject private build data.
# Never exempt an entire tool, documentation file, test or historical commit.
ALLOW = {
    b"build.rs": {
        b'println!("cargo:rustc-check-cfg=cfg(pro_' b'edition)");',
    },
    b"tools/build_public_web.py": {
        b'for name in ("NANHU_' b'PRO", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):',
        b'str(Path.home()).encode(), Path.home().as_posix().encode(), b"AGENT_' b'TOKEN",',
        b'b"/api/v1/agent/licen' b'ses/", b"lnau' b'_", b"cn.liunianai.wulilife.nanhu.' b'pro",',
        b'b"license_' b'key", b"nanhu-pro.exe",',
    },
    b"tools/package_standard.py": {
        b'if version.encode() not in data or b"cn.liunianai.wulilife.nanhu.' b'pro" in data:',
        b'b"lnau' b'_", b"AGENT_' b'TOKEN", b"license_' b'key", b"/api/v1/agent/licen' b'ses/")):',
    },
}


def git(*args):
    return subprocess.check_output(["git", *args], env=ENV, stderr=subprocess.DEVNULL).strip(b"\n")


def content(path, data):
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        data = data.decode("utf-16", errors="replace").encode()
    if CREDENTIAL.search(data):
        return "credential"
    if PRIVATE.search(data):
        allowed = ALLOW.get(path, ())
        if not allowed or any(PRIVATE.search(line) and line.strip() not in allowed
                              for line in data.splitlines()):
            return "private-boundary"
    return None


def object_bytes(proc, oid, kind):
    proc.stdin.write(oid + b"\n")
    proc.stdin.flush()
    head = proc.stdout.readline().split()
    if len(head) != 3 or head[:2] != [oid, kind] or int(head[2]) > LIMIT:
        raise ValueError("object rejected")
    data = proc.stdout.read(int(head[2]))
    if len(data) != int(head[2]) or proc.stdout.read(1) != b"\n":
        raise ValueError("truncated input")
    return data


def scan(tips):
    if git("rev-parse", "--is-shallow-repository") != b"false":
        raise ValueError("full checkout required")
    failures, seen, roots = set(), set(), []
    # Only print Git object IDs and rule names. Paths and commit text can contain secrets.
    def report(oid, reason):
        if reason:
            failures.add((oid[:12].decode("ascii"), reason))

    with subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env=ENV) as proc:
        try:
            for tip in tips:
                oid = git("rev-parse", "--verify", "--end-of-options", tip)
                while git("cat-file", "-t", oid.decode()) == b"tag":
                    tag = object_bytes(proc, oid, b"tag")
                    report(oid, content(None, tag))
                    oid = tag.splitlines()[0].split()[1]
                roots.append(git("rev-parse", "--verify", oid.decode() + "^{commit}").decode())
            commits = git("rev-list", *roots).splitlines()
            if not commits:
                raise ValueError("empty range")
            for commit in commits:
                report(commit, content(None, object_bytes(proc, commit, b"commit")))
                entries = git("ls-tree", "-rz", "--full-tree", commit.decode())
                for entry in entries.split(b"\0"):
                    if not entry:
                        continue
                    info, path = entry.split(b"\t", 1)
                    mode, kind, oid = info.split()
                    if (oid, path) in seen:
                        continue
                    seen.add((oid, path))
                    if kind != b"blob" or mode not in (b"100644", b"100755"):
                        report(oid, "unsupported-entry")
                        continue
                    if PATH.search(path.replace(b"\\", b"/")) or content(None, path):
                        report(oid, "restricted-path")
                    data = object_bytes(proc, oid, b"blob")
                    report(oid, content(path, data))
                    if data.startswith((b"PK\x03\x04", b"MZ\x90\0", b"\0asm",
                                        b"version https://git-lfs.github.com/spec/")):
                        report(oid, "opaque-artifact")
        finally:
            proc.stdin.close()
            proc.stdout.close()
    if proc.returncode:
        raise ValueError("object reader failed")
    for oid, rule in sorted(failures)[:20]:
        print(f"Rejected {oid} ({rule})")
    print(f"Checked {len(commits)} commits, {len(seen)} blob/path pairs, {len(failures)} findings")
    return int(bool(failures))


if __name__ == "__main__":
    try:
        sys.exit(scan(sys.argv[1:] or ["HEAD"]))
    except (ValueError, OSError, subprocess.CalledProcessError):
        sys.exit("Public history check incomplete. Verify full history and object sizes.")
