"""Launch a local desktop test against the loopback ranking database."""
import json
from pathlib import Path
import subprocess
import sys
import threading
import urllib.request
from wsgiref.simple_server import make_server
import leaderboard as lb


def main():
    exe = (lb.ROOT / "target/release/nanhu.exe" if len(sys.argv) == 1
           else Path(sys.argv[1]).resolve())
    if not exe.is_file() or exe.suffix.lower() != ".exe":
        raise SystemExit("Build the desktop game first.")
    lb.DB.parent.mkdir(exist_ok=True)
    lb.init(lb.DB)
    try:
        server = make_server("127.0.0.1", 19792, lb.app)
    except OSError:
        # An older test server may only know the original two boards.
        url = "http://127.0.0.1:19792" + lb.PREFIX + "library_defense"
        with urllib.request.urlopen(url, timeout=2) as response:
            if not json.load(response).get("ok"):
                raise SystemExit("Local test port is busy.")
        server = None
    if server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        subprocess.run([str(exe), "--local-board"], cwd=exe.parent, check=True)
    finally:
        if server:
            server.shutdown()
            server.server_close()


if __name__ == "__main__":
    main()
