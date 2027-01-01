# Offline ordinary Web QA log consistency audit

This optional read-only diagnostic is for archived stdout produced by the
existing five-suite ordinary public Web regression runner
(`tools/test_ordinary_web.cjs`). It is separate from executing the runner,
validating the preview's files, or monitoring compiler caches.

```text
python -B tools/audit_ordinary_web_log.py "<absolute-archived-log>" --wasm-sha256 "<trusted-64-hex-WASM-hash>"
python -B tools/audit_ordinary_web_log.py "<absolute-archived-log>" --preview-manifest "<absolute-trusted-preview-manifest>"
python -B tools/test_audit_ordinary_web_log.py -v
```

The tool relies on the existing local-preview integrity helper for explicit
absolute local file paths, no links, snapshot checks and strictly read
manifest JSON. It reads the explicitly selected log (maximum 2 MiB,
256 KiB per line) and optional expected-manifest file only. No browser,
application, compiler, tests, network, file writes, publishing, or test
approval is performed. Results/errors are JSON on stdout; an inconsistent
log returns nonzero. The diagnostic never prints raw evidence rows,
original log text, images, raw PCM, private paths, or location information.

The five checks address recorded verification-evidence omissions:

1. **Complete ordered run.** The existing final ordinary runner format
   requires the exact sequence ambient, photo, menu, paper, rain, and the
   unique final suite-completion marker. Blank lines are permitted; unknown
   lines, missing blocks, duplicated markers, concatenated or trailing
   evidence are not. A row saying PASS alone does not imply completion.
2. **Artifact identity.** Every suite must contain exactly its recorded
   preview WASM SHA256, equal to the explicitly supplied trusted hash or
   the WASM hash in a structurally self-consistent trusted preview
   manifest. No current WASM or preview file is opened by this audit.
3. **Request and error evidence.** Each suite's recorded-media count must
   be zero and its expected detail error arrays empty. The report
   separately sums optional foreign attempts blocked by the runner and
   local requests; this does not claim that the application never attempts
   optional external requests, nor independently observe any network flow.
4. **Profile and proof coverage.** The known ambient keyboard/touch and
   separate synthetic-event profiles, photo keyboard/touch upload evidence,
   four menu profiles and expected resize frame states, paper source
   release/cancellation evidence and ordinary clear/rain contact groups
   must be present. Summary records must match detail records. A genuine
   tab-focus observation and a synthetic visibility/blur event are not
   interchangeable; a normal pause source can end before the cancellation
   call, so the report distinguishes actual active stop counts.
5. **Strict record format.** Duplicate JSON keys, non-finite values,
   unexpected fields/records, inconsistent summary values and malformed
   or oversized logs fail closed. The diagnostic emits a log SHA256 and
   aggregate coverage counts, not source evidence text.

Schema 1 corresponds to the existing five-suite runner's archived stdout
format after the isolated fresh-context synthetic blur check was added.
An earlier runner or a changed future record format requires a deliberate
schema update, not a silent skip or an artificial fabricated pass. A
consistent log does **not** independently attest that a test was actually
executed, that a process exited successfully, that the artifact was
approved, or that a release can be published. Keep the original process
exit status, test output, artifact identity and review evidence separately.

The unit test creates only synthetic log-format examples (not real tests).
The five failure groups include partial/duplicate logs, mixed WASM
identities, recorded-media/error evidence, missing profile/equality proof,
and malformed/duplicate JSON. Actual ordinary runner logs and a real
partial failed run can be audited separately using the trusted build
identity; the audit must not transform those original files.
