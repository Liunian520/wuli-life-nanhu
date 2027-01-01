"""Read-only aggregate proof for explicitly authorized public local Git reviews."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import threading
from dataclasses import dataclass

SHA = re.compile(r"[0-9a-f]{40}")
PART = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,126}")
ROOTS = {"src", "web", "docs", "tools"}
SENSITIVE = {"pro", "private", "credentials", "secrets", "password", "tokens"}
MAX_PATHS = 256
MAX_REVIEWS = 16
MAX_OUTPUT = 2 * 1024 * 1024


class Rejected(Exception):
    """Only fixed, path-free error categories are printed."""


def reject(reason: str) -> None:
    raise Rejected(reason)


def public_path(path: str) -> str:
    parts = path.split("/")
    if (len(parts) < 2 or len(path) > 512 or parts[0] not in ROOTS
            or any(not PART.fullmatch(part) or part in {".", ".."} for part in parts)
            or any(part.lower().split(".")[0] in SENSITIVE for part in parts)):
        reject("unsafe_public_path")
    return path


def full_sha(value: str) -> str:
    if not SHA.fullmatch(value):
        reject("full_commit_sha_required")
    return value


def local_root(raw: str) -> Path:
    p = Path(raw)
    if not p.is_absolute() or ".." in p.parts:
        reject("unsafe_repository_root")
    if os.name == "nt" and not re.fullmatch(r"[A-Za-z]:", p.drive):
        reject("unsafe_repository_root")
    for entry in reversed((p, *p.parents)):
        info = entry.lstat()
        if (stat.S_ISLNK(info.st_mode) or not stat.S_ISDIR(info.st_mode)
                or getattr(info, "st_file_attributes", 0) & 0x400):
            reject("unsafe_repository_root")
    if os.path.normcase(str(p.resolve(strict=True))) != os.path.normcase(str(p)):
        reject("unsafe_repository_root")
    return p


class Git:
    def __init__(self, repo: str):
        self.repo = local_root(repo)
        # Git plumbing needs only process/path basics; do not inherit token,
        # credential, proxy or Git-override environment values.
        basics = {"PATH", "PATHEXT", "SYSTEMROOT", "WINDIR", "COMSPEC", "TEMP", "TMP", "HOME",
                  "USERPROFILE", "HOMEDRIVE", "HOMEPATH", "LANG", "LC_ALL", "LC_CTYPE"}
        self.env = {k: v for k, v in os.environ.items() if k.upper() in basics}
        self.env.update(GIT_OPTIONAL_LOCKS="0", GIT_TERMINAL_PROMPT="0", GIT_NO_LAZY_FETCH="1",
                        GIT_NO_REPLACE_OBJECTS="1", GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
        result = self.run("rev-parse", "--show-toplevel").decode("utf-8", errors="strict").strip()
        if os.path.normcase(str(Path(result).resolve(strict=True))) != os.path.normcase(str(self.repo)):
            reject("not_public_checkout_root")

    def command(self, *args: str) -> subprocess.CompletedProcess:
        command = ["git", "--no-replace-objects", "-c", "protocol.allow=never", "-C", str(self.repo), *args]
        try:
            child = subprocess.Popen(command, env=self.env, stdin=subprocess.DEVNULL,
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
        except OSError:
            reject("local_git_failed")
        outputs = [bytearray(), bytearray()]
        too_large = threading.Event()
        failed = threading.Event()

        def stop_own_command():
            try:
                if child.poll() is None:
                    child.kill()
            except OSError:
                pass

        def drain(stream, out):
            try:
                with stream:
                    while chunk := stream.read(65536):
                        if len(out) + len(chunk) > MAX_OUTPUT:
                            too_large.set()
                            stop_own_command()
                            break
                        out.extend(chunk)
            except OSError:
                failed.set()
                stop_own_command()

        readers = [threading.Thread(target=drain, args=pair, daemon=True)
                   for pair in zip((child.stdout, child.stderr), outputs)]
        for reader in readers:
            reader.start()
        timed_out = False
        try:
            code = child.wait(timeout=20)
        except subprocess.TimeoutExpired:
            timed_out = True
            stop_own_command()
            code = child.wait()
        for reader in readers:
            reader.join(timeout=5)
        if too_large.is_set():
            reject("git_output_limit")
        if timed_out or failed.is_set() or any(reader.is_alive() for reader in readers):
            reject("local_git_failed")
        return subprocess.CompletedProcess(command, code, bytes(outputs[0]), bytes(outputs[1]))

    def run(self, *args: str) -> bytes:
        result = self.command(*args)
        if result.returncode:
            reject("local_git_failed")
        return result.stdout

    def commit(self, sha: str) -> str:
        full_sha(sha)
        if self.run("cat-file", "-t", sha) != b"commit\n":
            reject("commit_object_required")
        return sha

    def ancestor(self, base: str, head: str) -> None:
        self.commit(base)
        self.commit(head)
        if base == head:
            reject("empty_commit_range")
        status = self.command("merge-base", "--is-ancestor", base, head).returncode
        if status != 0:
            reject("base_not_ancestor" if status == 1 else "local_git_failed")

    def changed(self, base: str, head: str) -> dict[str, str]:
        data = self.run("diff-tree", "--no-commit-id", "-r", "--name-status", "-z", "--no-renames",
                        "--no-ext-diff", "--no-textconv", base, head, "--")
        if not data:
            return {}
        items = data.split(b"\0")
        if items.pop() != b"" or len(items) % 2:
            reject("unexpected_git_record")
        if len(items) // 2 > MAX_PATHS:
            reject("changed_path_limit")
        result = {}
        folded = set()
        for i in range(0, len(items), 2):
            status = items[i].decode("ascii", errors="strict")
            path = items[i + 1].decode("utf-8", errors="strict")
            # Extra paths are deliberately not returned or opened; count only.
            if path.casefold() in folded:
                reject("ambiguous_git_paths")
            if status not in {"A", "M", "D", "T"}:
                reject("unexpected_git_record")
            folded.add(path.casefold())
            result[path] = status
        return result

    def blob(self, commit: str, path: str) -> tuple[str, str] | None:
        public_path(path)
        data = self.run("ls-tree", "-z", "-r", "--full-tree", commit, "--", path)
        if not data:
            return None
        rows = data.split(b"\0")
        if len(rows) != 2 or rows[1] != b"":
            reject("not_regular_public_blob")
        fields, name = rows[0].split(b"\t", 1)
        mode, kind, obj = fields.decode("ascii", errors="strict").split(" ")
        if (name.decode("utf-8", errors="strict") != path or kind != "blob"
                or mode not in {"100644", "100755"} or not SHA.fullmatch(obj)):
            reject("not_regular_public_blob")
        # Only Git tree record mode and object identity, never cat-file contents.
        return mode, obj


@dataclass(frozen=True)
class Review:
    base: str
    head: str
    paths: tuple[str, ...]


def prove(repo: str, cumulative_base: str, cumulative_head: str, reviews: list[Review]) -> dict:
    if not 0 < len(reviews) <= MAX_REVIEWS:
        reject("review_limit")
    all_paths: set[str] = set()
    folded = set()
    for review in reviews:
        full_sha(review.base)
        full_sha(review.head)
        if not review.paths:
            reject("empty_review_allowlist")
        for path in review.paths:
            public_path(path)
            if path.casefold() in folded:
                reject("duplicate_or_overlapping_allowlist")
            folded.add(path.casefold())
            all_paths.add(path)
            if len(all_paths) > MAX_PATHS:
                reject("allowlist_limit")
    git = Git(repo)
    git.ancestor(cumulative_base, cumulative_head)
    result = []
    cumulative_changes = set(git.changed(cumulative_base, cumulative_head))
    for i, review in enumerate(reviews, 1):
        git.ancestor(review.base, review.head)
        changed = set(git.changed(review.base, review.head))
        expected = set(review.paths)
        row = dict(review=i, expected=len(expected), actual=len(changed), missing=len(expected - changed),
                   unexpected=len(changed - expected), old_blob_mismatch=0, new_blob_mismatch=0,
                   nonregular_blob=0, no_actual_scoped_change=0)
        # Read only tree identities for the explicitly approved paths. Never
        # inspect names or object contents for extra changed paths.
        for path in sorted(expected):
            try:
                old_review = git.blob(review.base, path)
                old_cumulative = git.blob(cumulative_base, path)
                new_review = git.blob(review.head, path)
                new_cumulative = git.blob(cumulative_head, path)
            except Rejected as error:
                if str(error) != "not_regular_public_blob":
                    raise
                row["nonregular_blob"] += 1
                continue
            if old_review != old_cumulative:
                row["old_blob_mismatch"] += 1
            if new_review != new_cumulative:
                row["new_blob_mismatch"] += 1
            if old_review == new_review or old_cumulative == new_cumulative:
                row["no_actual_scoped_change"] += 1
        row["strict_match"] = not any(row[key] for key in ("missing", "unexpected", "old_blob_mismatch",
                                                          "new_blob_mismatch", "nonregular_blob", "no_actual_scoped_change"))
        result.append(row)
    total = dict(expected=len(all_paths), actual=len(cumulative_changes), missing=len(all_paths - cumulative_changes),
                 unexpected=len(cumulative_changes - all_paths), reviews=len(reviews),
                 old_blob_mismatch=sum(r["old_blob_mismatch"] for r in result),
                 new_blob_mismatch=sum(r["new_blob_mismatch"] for r in result))
    return dict(schema=1, scope="explicit public local Git commit ranges", reviews=result, cumulative=total,
                strict_match=not (total["missing"] or total["unexpected"]) and all(r["strict_match"] for r in result),
                review_or_release_approval=False)


class SafeParser(argparse.ArgumentParser):
    def error(self, message: str) -> None:
        print(json.dumps({"schema": 1, "rejected": "invalid_arguments"}, sort_keys=True))
        raise SystemExit(2)


def main(argv: list[str] | None = None) -> int:
    parser = SafeParser(description=__doc__)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--cumulative-base", required=True)
    parser.add_argument("--cumulative-head", required=True)
    parser.add_argument("--review", required=True, action="append", nargs="+", metavar="SHA_OR_APPROVED_PATH")
    args = parser.parse_args(argv)
    try:
        if any(len(row) < 3 for row in args.review):
            reject("empty_review_allowlist")
        reviews = [Review(row[0], row[1], tuple(row[2:])) for row in args.review]
        result = prove(args.repo, args.cumulative_base, args.cumulative_head, reviews)
    except Rejected as error:
        print(json.dumps({"schema": 1, "rejected": str(error)}, sort_keys=True))
        return 2
    except (OSError, RuntimeError, UnicodeError, ValueError):
        print(json.dumps({"schema": 1, "rejected": "local_read_failed"}, sort_keys=True))
        return 2
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result["strict_match"] else 1


if __name__ == "__main__":
    sys.exit(main())
