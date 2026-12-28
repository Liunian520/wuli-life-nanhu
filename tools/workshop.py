"""Scaffold one pack or check a proposed catalog against a Git commit."""
import argparse
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PACKS = ROOT / "workshop/packs"


def create(author, slug):
    owner = author.lower()
    for token, size in ((owner, 39), (slug, 32)):
        if len(token) > size or not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", token):
            raise ValueError("use an ASCII account and a lowercase slug, separated by single hyphens")
    key = owner + "." + slug
    path = PACKS / (key + ".json")
    data = dict(api=1, id=key, version="1.0.0", author=author, license="MIT",
                title="广场漫游", summary="从博学广场走到主楼。", limit=0,
                steps=[dict(place="boxue", travel="any", hold=0),
                       dict(place="main", travel="walk", hold=2)])
    with path.open("x", encoding="utf8", newline="\n") as out:
        json.dump(data, out, indent=2, ensure_ascii=False)
        out.write("\n")
    print(path.relative_to(ROOT))


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def check_update(old, new, name):
    if old == new:
        return
    if old["id"] != new["id"] or old["author"].lower() != new["author"].lower():
        raise ValueError(f"{name}: keep id and author stable")
    if tuple(map(int, new["version"].split("."))) <= tuple(map(int, old["version"].split("."))):
        raise ValueError(f"{name}: increase version when changing the pack")


def check(base):
    if base:
        commit = git("rev-parse", "--verify", "--end-of-options", base + "^{commit}").decode().strip()
        for raw in git("ls-tree", "-rz", "--name-only", commit, "--", "workshop/packs").split(b"\0"):
            if not raw:
                continue
            name = raw.decode("utf8")
            if not (ROOT / name).is_file():
                print("Review removal:", name)
                continue
            previous = json.loads(git("show", commit + ":" + name))
            check_update(previous, json.loads((ROOT / name).read_bytes()), name)
    print("Checking workshop manifests and game integration", flush=True)
    subprocess.run(["cargo", "test", "--locked", "--release", "workshop"], check=True, cwd=ROOT)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    new = commands.add_parser("new")
    new.add_argument("author")
    new.add_argument("slug")
    commands.add_parser("check").add_argument("--base", help="e.g. upstream/main")
    args = parser.parse_args()
    try:
        if args.command == "new":
            create(args.author, args.slug)
        else:
            check(args.base)
    except (OSError, KeyError, ValueError, subprocess.CalledProcessError) as exc:
        parser.exit(1, f"{exc}\n")
