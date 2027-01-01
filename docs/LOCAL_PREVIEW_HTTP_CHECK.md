# Read-only ordinary loopback HTTP preview diagnostic

`tools/check_local_preview_http.py` checks the actual responses of an explicitly
selected **already running, trusted ordinary public local preview** at
127.0.0.1 and the supplied port. It does not launch or serve a preview, open a
browser, run WASM, execute tests, write files, publish or change a server.
Use a known, disposable QA loopback listener, not an unrelated local service.
Provide a trusted fixed seven-file manifest produced by the existing
`verify_local_preview.py` integrity check. This is a transport response
comparison, not application, browser, security or release certification.

```text
python -B tools/check_local_preview_http.py --port <explicit-local-port> --preview-manifest "<absolute-trusted-seven-file-manifest>"
python -B tools/test_check_local_preview_http.py -v
```

Five independent conditions:

1. **Explicit loopback only.** Accept a numeric port, not a URL or host name.
   Connect with an IPv4 socket to the literal 127.0.0.1 only, no DNS, proxy,
   tunnel, credentials, redirect following or remote URL. Validate the
   selected local manifest first with the existing bounded path/manifest helper.
   Reject nonseven, duplicated or unexpected file entries before any HTTP.
2. **Fixed response status and headers.** Request only the known seven public
   preview startup names using literal GET requests. Every must return 200,
   raw `Content-Length` equal to the trusted manifest, expected MIME (either
   standard JavaScript MIME spelling), and no transfer/content compression
   except explicit identity. Ambiguous header fields and redirects fail closed;
   no non-success response body is read.
3. **Actual streamed byte identity.** Read and hash only the declared bounded
   response body, comparing exact size and SHA256 against the corresponding
   trusted manifest entry. A digest is an identity comparison, not a signature,
   source attestation or independent proof of release provenance. This checks
   the served bytes rather than re-reading the preview's local files.
4. **Cache and single known-absent response.** Require `no-store` in every
   successful fixed response. After all seven pass, make exactly one fixed
   harmless missing-name GET (`/__ordinary_preview_missing_qa__`) and expect
   404 without consuming its body. This isn't directory discovery and does not
   probe another location, traversal, access control, real route, or endpoint.
5. **Bounded strict diagnostic.** Use per-socket timeout and hard per-response
   deadline, 128 KiB body chunks, 2 MiB script/text and 96 MiB WASM manifest
   limits, and accepted 64 KiB total response-header budget. The deadline only
   shuts down this diagnostic's own socket, not the server. Stop at first
   failure; never automatically correct or retry. Return 0 only if all
   conditions pass, 1 for a failed local response, 2 for invalid input.
   Stdout JSON contains aggregate counts, trusted bundle identity and fixed
   issue codes only, not actual host/port, path, headers, filenames, response
   data, audio, game information, or private records. The report explicitly
   does not approve a build or release.

The five synthetic fixture groups create/close only their own ephemeral
loopback test server and exercise invalid ports/manifests, exact seven
successful response bodies and the fixed missing response, HTTP status/redirect/
MIME/length/encoding/header limits, content mismatch/no-store/missing status,
and truncated/slow response rejection. No game or browser starts, no external
traffic or installed server changes occur. The tool intentionally contains no
server-launch or deployment feature. Actual ordinary browser QA must still run
separately against the real preview.
