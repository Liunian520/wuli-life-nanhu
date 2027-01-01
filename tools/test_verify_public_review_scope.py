"""Five synthetic Git fixture groups; never touches the actual checkout's index."""
import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import verify_public_review_scope as tool


class PublicReview(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name).resolve()
        self.git("init", "-q")
        self.git("config", "user.name", "Synthetic Fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "core.autocrlf", "false")
        self.git("config", "commit.gpgsign", "false")
        self.write("docs/alpha.txt", "fixture old A")
        self.write("tools/beta.py", "fixture old B")
        self.base = self.commit()
        self.write("docs/alpha.txt", "fixture new A")
        self.review_a = self.commit()
        self.git("checkout", "--detach", self.base)
        self.write("tools/beta.py", "fixture new B")
        self.review_b = self.commit()
        self.git("checkout", "--detach", self.base)
        self.git("cherry-pick", self.review_a, self.review_b)
        self.cumulative = self.git("rev-parse", "HEAD").decode().strip()
        self.reviews = [tool.Review(self.base, self.review_a, ("docs/alpha.txt",)),
                        tool.Review(self.base, self.review_b, ("tools/beta.py",))]

    def git(self, *args, input_data=None):
        env = {k: v for k, v in os.environ.items() if not k.upper().startswith("GIT_")}
        env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", GIT_TERMINAL_PROMPT="0")
        result = subprocess.run(["git", "-c", "protocol.allow=never", "-C", str(self.repo), *args], input=input_data, env=env,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        self.assertEqual(result.returncode, 0, "synthetic Git command failed")
        return result.stdout

    def write(self, path, data):
        p = self.repo / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(data, encoding="utf-8")

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-qm", "synthetic local fixture")
        return self.git("rev-parse", "HEAD").decode().strip()

    def report(self, reviews=None, head=None, base=None):
        return tool.prove(str(self.repo), base or self.base, head or self.cumulative,
                          reviews if reviews is not None else self.reviews)

    def cli(self, reviews=None, head=None):
        args = ["--repo", str(self.repo), "--cumulative-base", self.base,
                "--cumulative-head", head or self.cumulative]
        for review in reviews if reviews is not None else self.reviews:
            args += ["--review", review.base, review.head, *review.paths]
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = tool.main(args)
        raw = out.getvalue()
        for private in (str(self.repo), "docs/alpha.txt", "tools/beta.py", "fixture new A", self.base):
            self.assertNotIn(private, raw)
        return code, json.loads(raw), raw

    def test_1_full_commit_identity_ancestry_and_public_root(self):
        with self.assertRaisesRegex(tool.Rejected, "full_commit_sha_required"):
            self.report(head="HEAD")
        with self.assertRaisesRegex(tool.Rejected, "base_not_ancestor"):
            self.report(base=self.review_b, head=self.review_a)
        with self.assertRaisesRegex(tool.Rejected, "empty_commit_range"):
            self.report(head=self.base)
        with self.assertRaisesRegex(tool.Rejected, "not_public_checkout_root"):
            tool.prove(str(self.repo / "docs"), self.base, self.cumulative, self.reviews)
        tree = self.git("rev-parse", "HEAD^{tree}").decode().strip()
        with self.assertRaisesRegex(tool.Rejected, "commit_object_required"):
            self.report(head=tree)
        bad = [tool.Review(self.base, self.review_a, ("pro/hidden.txt",))]
        self.assertEqual(self.cli(bad)[1]["rejected"], "unsafe_public_path")
        with patch.object(tool, "MAX_OUTPUT", 2):
            self.assertEqual(self.cli()[1]["rejected"], "git_output_limit")

    def test_2_explicit_allowlists_and_exact_union(self):
        code, report, _ = self.cli()
        self.assertEqual(code, 0)
        self.assertEqual(report["cumulative"]["expected"], 2)
        self.assertEqual(report["cumulative"]["actual"], 2)
        self.assertFalse(report["review_or_release_approval"])
        code, report, _ = self.cli([self.reviews[0]])
        self.assertEqual(code, 1)
        self.assertEqual(report["cumulative"]["unexpected"], 1)
        extra = [tool.Review(self.base, self.review_a, ("docs/alpha.txt", "docs/unseen.txt")), self.reviews[1]]
        code, report, _ = self.cli(extra)
        self.assertEqual(code, 1)
        self.assertEqual(report["reviews"][0]["missing"], 1)
        self.assertEqual(report["cumulative"]["missing"], 1)
        duplicate = [self.reviews[0], tool.Review(self.base, self.review_b, ("docs/ALPHA.txt",))]
        self.assertEqual(self.cli(duplicate)[1]["rejected"], "duplicate_or_overlapping_allowlist")
        self.write("docs/extra.txt", "unexpected fixture file")
        head = self.commit()
        code, report, raw = self.cli(head=head)
        self.assertEqual(code, 1)
        self.assertEqual(report["cumulative"]["unexpected"], 1)
        self.assertNotIn("extra.txt", raw)
        self.git("checkout", "--detach", self.base)
        (self.repo / "docs" / "alpha.txt").unlink()
        deleted = self.commit()
        report = self.report([tool.Review(self.base, deleted, ("docs/alpha.txt",))], head=deleted)
        self.assertTrue(report["strict_match"])
        self.assertEqual(report["cumulative"]["actual"], 1)

    def test_3_old_base_and_new_head_blob_mismatches(self):
        self.git("checkout", "--detach", self.base)
        self.write("docs/alpha.txt", "alternate old fixture A")
        alt_base = self.commit()
        self.write("docs/alpha.txt", "fixture new A")
        alt_review = self.commit()
        review = [tool.Review(alt_base, alt_review, ("docs/alpha.txt",)), self.reviews[1]]
        report = self.report(review)
        self.assertEqual(report["cumulative"]["old_blob_mismatch"], 1)
        self.assertEqual(report["cumulative"]["new_blob_mismatch"], 0)
        self.assertFalse(report["strict_match"])
        self.git("checkout", "--detach", self.cumulative)
        self.write("docs/alpha.txt", "other synthetic final A")
        bad_head = self.commit()
        report = self.report(head=bad_head)
        self.assertEqual(report["cumulative"]["old_blob_mismatch"], 0)
        self.assertEqual(report["cumulative"]["new_blob_mismatch"], 1)
        self.assertFalse(report["strict_match"])

    def test_4_regular_modes_and_nonregular_objects(self):
        self.git("checkout", "--detach", self.cumulative)
        self.git("update-index", "--chmod=+x", "docs/alpha.txt")
        self.git("commit", "-qm", "synthetic executable mode difference")
        mode_head = self.git("rev-parse", "HEAD").decode().strip()
        self.assertEqual(self.report(head=mode_head)["cumulative"]["new_blob_mismatch"], 1)
        self.git("checkout", "--detach", self.base)
        obj = self.git("hash-object", "-w", "--stdin", input_data=b"synthetic link target").decode().strip()
        self.git("update-index", "--cacheinfo", f"120000,{obj},docs/alpha.txt")
        self.git("commit", "-qm", "synthetic link object mode")
        link_head = self.git("rev-parse", "HEAD").decode().strip()
        report = self.report([tool.Review(self.base, link_head, ("docs/alpha.txt",))], head=link_head)
        self.assertEqual(report["reviews"][0]["nonregular_blob"], 1)
        self.assertFalse(report["strict_match"])

    def test_5_deterministic_anonymous_read_only_and_no_approval(self):
        # The checkout deliberately contains an unrelated uncommitted edit.
        # Proof examines only specified commit trees; no status/index rewrite.
        self.write("docs/alpha.txt", "uncommitted synthetic value")
        def snapshot():
            files = (self.repo / ".git" / "index", self.repo / "docs" / "alpha.txt", self.repo / "tools" / "beta.py")
            return [(hashlib.sha256(p.read_bytes()).hexdigest(), p.stat().st_mtime_ns) for p in files]
        before = snapshot()
        code, report, raw = self.cli()
        self.assertEqual(code, 0)
        self.assertEqual(raw, self.cli()[2])
        self.assertEqual(before, snapshot())
        self.assertFalse(report["review_or_release_approval"])
        self.assertNotIn("uncommitted", raw)
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as error:
            tool.main(["--unexpected", str(self.repo)])
        self.assertEqual(error.exception.code, 2)
        self.assertNotIn(str(self.repo), out.getvalue())


if __name__ == "__main__":
    unittest.main()
