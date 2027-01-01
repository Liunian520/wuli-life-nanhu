"""Five isolated synthetic loopback HTTP fixture groups; no browser or app."""
import contextlib
import hashlib
import http.server
import io
import json
from pathlib import Path
import tempfile
import threading
import time
import unittest
from unittest.mock import patch

import check_local_preview_http as tool
from verify_local_preview import bundle_digest


class LocalPreviewHTTP(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()
        self.manifest = self.root / "fixture-manifest.json"
        self.payloads = {name: ("synthetic fixed fixture " + name).encode() for name in tool.MIMES}
        self.report = {"schema": 1, "kind": "ordinary-flat-local-preview",
                       "files": [{"name": n, "size": len(b), "sha256": hashlib.sha256(b).hexdigest()}
                                 for n, b in sorted(self.payloads.items())],
                       "startup": {}, "wasm_framing": {}}
        self.report["bundle_sha256"] = bundle_digest(self.report)
        self.manifest.write_text(json.dumps(self.report), encoding="utf-8")
        self.requests = []
        self.behavior = "valid"
        fixture = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                fixture.requests.append(self.path)
                if self.path == tool.MISSING:
                    self.send_response(200 if fixture.behavior == "missing_exists" else 404)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                name = self.path[1:]
                if name not in fixture.payloads:
                    self.send_response(404)
                    self.end_headers()
                    return
                behavior = fixture.behavior
                body = fixture.payloads[name]
                if behavior == "redirect":
                    self.send_response(302)
                    self.send_header("Location", "http://example.invalid/never-follow")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    return
                if behavior == "status":
                    self.send_response(503)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                self.send_response(200)
                mime = sorted(tool.MIMES[name])[0]
                self.send_header("Content-Type", "text/plain" if behavior == "mime" else mime)
                self.send_header("Content-Length", str(len(body) + 1 if behavior == "length" else len(body)))
                if behavior == "ambiguous_length":
                    self.send_header("Content-Length", str(len(body)))
                if behavior != "cache":
                    self.send_header("Cache-Control", "no-store")
                if behavior == "big_header":
                    self.send_header("X-QA-One", "x" * 40000)
                    self.send_header("X-QA-Two", "y" * 30000)
                if behavior == "encoded_transfer":
                    self.send_header("Content-Encoding", "gzip")
                self.end_headers()
                if behavior == "slow":
                    time.sleep(0.5)
                if behavior == "digest":
                    body = b"x" + body[1:]
                if behavior == "truncated":
                    body = body[:-2]
                try:
                    self.wfile.write(body)
                except (OSError, BrokenPipeError):
                    pass

        self.server = http.server.ThreadingHTTPServer((tool.HOST, 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.addCleanup(self.close_server)
        self.port = str(self.server.server_port)

    def close_server(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=3)

    def call(self, port=None, manifest=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = tool.main(["--port", port or self.port, "--preview-manifest", str(manifest or self.manifest)])
        raw = out.getvalue()
        for hidden in (str(self.root), self.port, "127.0.0.1", "index.html", "synthetic fixed fixture"):
            # A short numeric port might coincidentally occur in a digest; only
            # forbid its appearance as an address or labeled port.
            if hidden == self.port:
                self.assertNotIn(": " + self.port, raw)
            else:
                self.assertNotIn(hidden, raw)
        return code, json.loads(raw), raw

    def test_1_explicit_port_and_exact_trusted_manifest(self):
        self.assertEqual(self.call("https://example.invalid")[0], 2)
        self.assertEqual(self.call("65536")[0], 2)
        self.assertEqual(self.call("0")[0], 2)
        self.manifest.write_text("{}", encoding="utf-8")
        self.assertEqual(self.call()[1]["issue"], "invalid_trusted_manifest")
        self.assertEqual(self.requests, [])
        report = dict(self.report)
        report["files"] = report["files"][:-1]
        report["bundle_sha256"] = bundle_digest({k: v for k, v in report.items() if k != "bundle_sha256"})
        self.manifest.write_text(json.dumps(report), encoding="utf-8")
        self.assertEqual(self.call()[1]["issue"], "exact_seven_file_manifest_required")
        self.assertEqual(self.requests, [])

    def test_2_actual_seven_fixed_responses_and_anonymous_no_writes(self):
        before = (self.manifest.read_bytes(), self.manifest.stat().st_mtime_ns)
        code, report, raw = self.call()
        self.assertEqual(code, 0)
        self.assertTrue(report["strict_match"])
        self.assertEqual(report["fixed_files_verified"], 7)
        self.assertTrue(report["fixed_missing_probe_404"])
        self.assertEqual(report["verified_bytes"], sum(map(len, self.payloads.values())))
        self.assertFalse(report["build_or_release_approval"])
        self.assertEqual(self.requests, ["/" + n for n in sorted(tool.MIMES)] + [tool.MISSING])
        self.assertEqual(before, (self.manifest.read_bytes(), self.manifest.stat().st_mtime_ns))
        self.assertEqual(raw, self.call()[2])
        with self.assertRaisesRegex(tool.Rejected, "unexpected_request_target"):
            tool.request(int(self.port), "/not-an-approved-target", (1, "0" * 64))

    def test_3_http_status_redirect_mime_length_and_raw_encoding(self):
        cases = {"status": "unexpected_response_status_no_redirect", "redirect": "unexpected_response_status_no_redirect",
                 "mime": "unexpected_response_mime", "length": "unexpected_response_length",
                 "ambiguous_length": "missing_or_ambiguous_response_header", "encoded_transfer": "unexpected_content_encoding",
                 "big_header": "response_header_limit"}
        for behavior, issue in cases.items():
            with self.subTest(behavior=behavior):
                self.requests.clear()
                self.behavior = behavior
                code, report, _ = self.call()
                self.assertEqual(code, 1)
                self.assertEqual(report["issue"], issue)
                self.assertEqual(len(self.requests), 1)  # no follow-up after failure, no redirects

    def test_4_bytes_no_store_and_fixed_missing_status(self):
        for behavior, issue in (("digest", "response_manifest_mismatch"), ("cache", "missing_no_store"),
                                ("missing_exists", "fixed_missing_probe_not_404")):
            with self.subTest(behavior=behavior):
                self.behavior = behavior
                self.requests.clear()
                code, report, _ = self.call()
                self.assertEqual(code, 1)
                self.assertEqual(report["issue"], issue)
                self.assertEqual(len(self.requests), 8 if behavior == "missing_exists" else 1)

    def test_5_bounded_deadline_and_truncation(self):
        self.behavior = "slow"
        start = time.monotonic()
        with patch.object(tool, "DEADLINE", 0.15):
            code, report, _ = self.call()
        self.assertEqual(code, 1)
        self.assertEqual(report["issue"], "response_deadline")
        self.assertLess(time.monotonic() - start, 1.0)
        self.behavior = "truncated"
        code, report, _ = self.call()
        self.assertEqual(code, 1)
        self.assertIn(report["issue"], {"truncated_response", "local_http_unavailable_or_invalid"})
        oversized = json.loads(json.dumps(self.report))
        oversized["files"][0]["size"] = tool.SCRIPT_LIMIT + 1
        oversized["bundle_sha256"] = bundle_digest({k: v for k, v in oversized.items() if k != "bundle_sha256"})
        self.manifest.write_text(json.dumps(oversized), encoding="utf-8")
        self.requests.clear()
        self.assertEqual(self.call()[1]["issue"], "manifest_file_size_limit")
        self.assertEqual(self.requests, [])


if __name__ == "__main__":
    unittest.main()
