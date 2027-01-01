"""Synthetic regressions. Never use real credentials or a contributor checkout here."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCANNER = Path(__file__).resolve().with_name("check_public_history.py")


class BoundaryTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Synthetic fixture")
        self.git("config", "commit.gpgsign", "false")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def add(self, path, data, message="fixture"):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)
        self.git("add", "-f", "--", path)
        self.git("commit", "-qm", message)

    def verify(self, code, redacted=b""):
        p = subprocess.run([sys.executable, "-I", str(SCANNER), "HEAD"], cwd=self.root,
                           capture_output=True, env=dict(os.environ, PYTHONUTF8="1"))
        self.assertEqual(p.returncode, code)
        self.assertIn(b"findings", p.stdout)
        if redacted:
            self.assertNotIn(redacted, p.stdout + p.stderr)

    def test_intermediate_commit_and_redaction(self):
        secret = b"lnau" + b"_" + b"X" * 32
        self.add("readme", b"safe")
        self.verify(0)
        self.add("readme", secret)
        self.add("readme", b"safe")
        self.verify(1, secret)

    def test_hidden_file(self):
        self.add("nested/PrO/example.txt", b"safe")
        self.verify(1)

    def test_renamed_source(self):
        self.add("a.txt", b"#[cfg(pro_" + b"edition)]")
        self.verify(1)

    def test_commit_text(self):
        self.add("a", b"safe", "AGENT_" + "TOKEN=synthetic-only")
        self.verify(1, b"synthetic-only")

    def test_no_file_exemption(self):
        self.add("tools/package_standard.py", b"licen" + b"se_key = 'synthetic-only'")
        self.verify(1, b"synthetic-only")

    def test_merge_parent(self):
        self.add("a", b"safe")
        self.git("switch", "-qc", "other")
        self.add("b", b"fake " + b"-----BEGIN " + b"PRIVATE KEY-----")
        self.git("switch", "-q", "-")
        self.git("merge", "-q", "--no-edit", "-s", "ours", "other")
        self.verify(1)


if __name__ == "__main__":
    unittest.main()
