# Read-only flat ordinary local preview integrity

`tools/verify_local_preview.py` inspects an explicitly selected, already built
**standard public raw local preview**. It does not build, serve, open a
browser, connect to a network, publish, upload, execute WebAssembly, or write
any file. JSON is printed to stdout; the exit status is nonzero for a
failed check. It is independent of the cache guard and browser regression
tools.

Use an absolute preview directory. Keep saved manifests **outside** the
preview directory (the tool rejects unexpected entries):

```text
python -B tools/verify_local_preview.py inspect "<absolute-preview-directory>"
python -B tools/verify_local_preview.py inspect "<absolute-preview-directory>" > "<absolute-output-manifest.json>"
python -B tools/verify_local_preview.py verify "<absolute-preview-directory>" "<absolute-expected-manifest.json>"
python -B tools/verify_local_preview.py inspect "<absolute-preview-directory>" --source-web "<absolute-source-web-directory>"
python -B tools/test_verify_local_preview.py -v
```

Five checks are intentionally distinct:

1. **Flat file boundary.** Seven required names only: index.html,
   touch.css, touch.js, delivery.js, controls.js, mq_js_bundle.js and
   nanhu.wasm. The only optional entries are known public credit/license
   text files. Unknown names, subdirectories, relative and parent
   traversal paths, symlinks, reparse points/junctions, hardlinked files,
   empty or oversized files fail before their contents are opened.
   On Windows paths must be on a local drive; ambiguous/reserved path
   components are rejected. The inspected directory and files are
   rechecked before/after reading; this is a snapshot check, not a
   concurrent-filesystem security boundary. On other systems use a
   local filesystem, not a network mount.
2. **Reproducible digest.** The manifest reports sorted file names,
   exact byte lengths and SHA256 values. A canonical JSON representation
   with sorted keys and no incidental formatting yields a deterministic
   combination SHA256. No timestamps, local paths, usernames, or machine
   identity are reported. A copied bundle with identical contents has
   the same digest.
3. **Expected-manifest verification.** An explicitly supplied, trusted
   prior manifest is checked for bounded size, duplicate JSON keys,
   supported kind/schema, unexpected fields, self-consistent combination
   hash, and exact comparison against the current snapshot. A digest is
   an identity check, not a signature or proof of authorship. Obtain the
   expected manifest from a trusted build/artifact record. It does not
   write or repair a missing/modified artifact.
4. **WASM framing only.** The v1 binary header, bounded varuint32 section
   lengths, required application section presence, unique standard
   sections and end-of-file boundaries are checked while hashing
   bounded chunks; no function, export names, game code or semantic
   execution is inspected. The 96 MiB size and 4,096-section ceilings
   are explicit local-preview bounds, not WebAssembly limits. This is
   **not** complete WASM validation, a security review, or proof that
   the application launches.
5. **Static startup graph and optional source-Web identity.** Exactly one
   local stylesheet and the four expected startup scripts appear in
   their existing order, with safe version-query tokens. The controls
   script has one local raw WASM start reference; the delivery file
   must be the uncompressed flat variant. The query tokens are recorded,
   not treated as cryptographic hashes. If `--source-web` is supplied,
   only the six named HTML/CSS/JS source files are read and must match
   their preview hashes/lengths. This does not read other source assets,
   prove the WASM was built from that source tree, inspect dynamic
   browser requests, or attest a release/version publication. It only
   checks the copied web files against the directory explicitly provided.
   Source matching is an extra condition of that invocation's success;
   it does not change the deterministic preview manifest.

The test suite creates its own isolated temporary data, including a no-op
WASM framing sample and a real local hardlink/junction (symlink on POSIX).
It verifies read-only snapshots, deterministic manifests, rejected tampering,
malformed framing, local dependency checks and optional source comparison.
It does not launch an application. Existing packaged/compressed or private
builds are deliberately outside this raw-local-preview format.
