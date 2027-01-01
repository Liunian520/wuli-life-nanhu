"""Read-only HTTP response proof for a selected ordinary local preview."""
from __future__ import annotations

import argparse
import hashlib
import http.client
import json
import re
import socket
import sys
import threading

from verify_local_preview import read_manifest, SCRIPT_LIMIT, WASM_LIMIT, Invalid

HOST = "127.0.0.1"
PORT = re.compile(r"[0-9]{1,5}")
HEX = re.compile(r"[0-9a-f]{64}")
TIMEOUT = 4.0
DEADLINE = 15.0
CHUNK = 128 * 1024
HEADER_LIMIT = 64 * 1024
MISSING = "/__ordinary_preview_missing_qa__"
MIMES = {
    "index.html": {"text/html"},
    "touch.css": {"text/css"},
    "touch.js": {"text/javascript", "application/javascript"},
    "delivery.js": {"text/javascript", "application/javascript"},
    "controls.js": {"text/javascript", "application/javascript"},
    "mq_js_bundle.js": {"text/javascript", "application/javascript"},
    "nanhu.wasm": {"application/wasm"},
}


class Rejected(Exception):
    """Path-free, content-free failure category."""


def reject(code):
    raise Rejected(code)


def port_number(raw):
    if not isinstance(raw, str) or not PORT.fullmatch(raw):
        reject("explicit_loopback_port_required")
    port = int(raw)
    if not 1 <= port <= 65535:
        reject("explicit_loopback_port_required")
    return port


def expected_rows(path):
    try:
        manifest = read_manifest(path)
    except (Invalid, OSError, UnicodeError, ValueError):
        reject("invalid_trusted_manifest")
    rows = manifest.get("files")
    if not isinstance(rows, list) or len(rows) != len(MIMES):
        reject("exact_seven_file_manifest_required")
    expected = {}
    for row in rows:
        if not isinstance(row, dict) or set(row) != {"name", "size", "sha256"}:
            reject("invalid_manifest_file_record")
        name, size, digest = row["name"], row["size"], row["sha256"]
        if not isinstance(name, str) or name not in MIMES or name in expected:
            reject("exact_seven_file_manifest_required")
        if type(size) is not int or not 0 < size <= (WASM_LIMIT if name == "nanhu.wasm" else SCRIPT_LIMIT):
            reject("manifest_file_size_limit")
        if not isinstance(digest, str) or not HEX.fullmatch(digest):
            reject("invalid_manifest_file_record")
        expected[name] = (size, digest)
    if set(expected) != set(MIMES):
        reject("exact_seven_file_manifest_required")
    return expected, manifest["bundle_sha256"]


class LoopbackConnection(http.client.HTTPConnection):
    def __init__(self, port):
        super().__init__(HOST, port, timeout=TIMEOUT)

    def connect(self):
        # Numeric IPv4 socket only: no DNS, no proxy, no tunnel, no alternate host.
        if self.host != HOST or self._tunnel_host is not None:
            reject("non_loopback_connection")
        s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.sock = s
        try:
            s.settimeout(TIMEOUT)
            s.connect((HOST, self.port))
        except OSError:
            s.close()
            raise


def one_header(response, name):
    values = response.headers.get_all(name, ())
    if len(values) != 1:
        reject("missing_or_ambiguous_response_header")
    return values[0].strip()


def check_headers(response, name, expected_size):
    content_type = one_header(response, "Content-Type").split(";", 1)[0].strip().lower()
    if content_type not in MIMES[name]:
        reject("unexpected_response_mime")
    length = one_header(response, "Content-Length")
    if not re.fullmatch(r"[0-9]{1,9}", length) or int(length) != expected_size:
        reject("unexpected_response_length")
    if response.headers.get_all("Transfer-Encoding"):
        reject("unexpected_transfer_encoding")
    encoding = response.headers.get_all("Content-Encoding", ())
    if encoding and (len(encoding) != 1 or encoding[0].strip().lower() != "identity"):
        reject("unexpected_content_encoding")
    cache = response.headers.get_all("Cache-Control", ())
    if len(cache) != 1 or "no-store" not in {token.strip().lower() for token in cache[0].split(",")}:
        reject("missing_no_store")


def request(port, target, expected=None):
    # Only fixed literal request targets can reach the socket.
    if target != MISSING and target not in {"/" + n for n in MIMES}:
        reject("unexpected_request_target")
    if (target == MISSING) != (expected is None):
        reject("unexpected_request_target")
    conn = LoopbackConnection(port)
    expired = threading.Event()
    raw_socket = None
    deadline_socket = None

    def stop_own_socket():
        expired.set()
        s = deadline_socket or raw_socket or conn.sock
        if s is not None:
            try:
                s.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass
            s.close()

    timer = threading.Timer(DEADLINE, stop_own_socket)
    timer.daemon = True
    timer.start()
    response = None
    try:
        conn.connect()
        raw_socket = conn.sock
        # A duplicate remains usable for shutdown even if HTTPConnection
        # transfers the original socket to a response file on HTTP/1.0.
        deadline_socket = raw_socket.dup()
        conn.request("GET", target, headers={"Accept-Encoding": "identity", "Connection": "close"})
        response = conn.getresponse()
        if sum(len(k) + len(v) + 4 for k, v in response.headers.items()) > HEADER_LIMIT:
            reject("response_header_limit")
        if expired.is_set():
            reject("response_deadline")
        # Never follow redirects or consume unknown/non-success bodies.
        if target == MISSING:
            if response.status != 404:
                reject("fixed_missing_probe_not_404")
            return 0
        if response.status != 200:
            reject("unexpected_response_status_no_redirect")
        size, wanted = expected
        check_headers(response, target[1:], size)
        sha = hashlib.sha256()
        total = 0
        while total < size:
            data = response.read(min(CHUNK, size - total))
            if expired.is_set():
                reject("response_deadline")
            if not data:
                reject("truncated_response")
            total += len(data)
            sha.update(data)
        if total != size or sha.hexdigest() != wanted:
            reject("response_manifest_mismatch")
        return total
    except (socket.timeout, TimeoutError):
        reject("response_deadline")
    except (OSError, http.client.HTTPException):
        reject("response_deadline" if expired.is_set() else "local_http_unavailable_or_invalid")
    finally:
        timer.cancel()
        if response is not None:
            response.close()
        conn.close()
        if raw_socket is not None:
            raw_socket.close()
        if deadline_socket is not None:
            deadline_socket.close()


def inspect(port, manifest_path):
    port = port_number(port)
    expected, bundle = expected_rows(manifest_path)
    completed, received = 0, 0
    try:
        for name in sorted(MIMES):
            received += request(port, "/" + name, expected[name])
            completed += 1
        request(port, MISSING)
    except Rejected as error:
        return dict(schema=1, kind="ordinary-local-preview-http", strict_match=False, issue=str(error),
                    fixed_files_verified=completed, verified_bytes=received, build_or_release_approval=False)
    return dict(schema=1, kind="ordinary-local-preview-http", strict_match=True,
                fixed_files_verified=completed, verified_bytes=received, loopback_only=True,
                mime_length_no_store_verified=True, trusted_bundle_sha256=bundle,
                fixed_missing_probe_404=True, build_or_release_approval=False)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        reject("invalid_arguments")


def main(argv=None):
    try:
        parser = Parser(description=__doc__)
        parser.add_argument("--port", required=True, help="explicit local 127.0.0.1 port")
        parser.add_argument("--preview-manifest", required=True, help="explicit trusted fixed seven-file manifest")
        args = parser.parse_args(argv)
        report = inspect(args.port, args.preview_manifest)
    except Rejected as error:
        print(json.dumps({"schema": 1, "strict_match": False, "issue": str(error),
                          "build_or_release_approval": False}, sort_keys=True))
        return 2
    except Exception:
        print(json.dumps({"schema": 1, "strict_match": False, "issue": "local_diagnostic_unavailable",
                          "build_or_release_approval": False}, sort_keys=True))
        return 2
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0 if report["strict_match"] else 1


if __name__ == "__main__":
    sys.exit(main())
