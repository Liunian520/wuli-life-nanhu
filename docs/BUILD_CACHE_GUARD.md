# Read-only Windows build-cache guard

The PowerShell 7+ Windows diagnostic is for contributors who use a custom Cargo target directory or want to check disk and cache state before building. It reports a **snapshot**, not authorization to start a build, stop a process or delete a directory. It never starts or stops a compiler, creates or removes a cache file, or changes the caller's environment. Any actual cleanup is a separate operation requiring explicit scope, a fresh check, and user confirmation.

Five maintenance capabilities:

1. **Explicit scope and repository boundaries.** Supply absolute local paths for the Git/Cargo repository, an allowed target scope, and a target strictly inside that scope. The tool rejects a volume root, the repo itself, out-of-scope siblings, ambiguous or parent path components, alternate data streams, and any junction/reparse component before descent. Use matching path case; a case mismatch is conservatively rejected for case-sensitive Windows directories. A not-yet-created final target can be reported, never created. Git is read with no pager, optional locks, external fsmonitor, untracked-cache writes or trace2 targets. Unknown Git environment overrides (including redirect and trace-to-file variables) block inspection without exposing their values.
2. **Two disk-space thresholds and repeated check.** Default minimum available space is 20 GiB on the target volume and 6 GiB on the system volume. Both are checked before and after the inventory; either low or failed probe blocks the ready snapshot. Values can be configured explicitly as positive GiB bounds.
3. **Active compiler ambiguity.** Cargo, rustc, rustdoc, Clippy and linker process metadata is checked twice. Exact normalized target-path references and known parent/child relations identify active builds. Any unresolved build process, unavailable probe, or change observed during the check blocks the ready snapshot and dry-run review eligibility. The tool never kills or starts processes, and emits only counts, not command lines or process identifiers.
4. **Explicit retired-artifact verification.** If an archive root and manifest are both supplied, only those explicitly scoped, regular files are hashed. The manifest must name the current Git HEAD and SHA-256 values. Paths must be relative, inside that archive, outside the target, with no parent segments, duplicate names, alternate data streams or reparse components. Invalid/missing entries, hash mismatch, dirty repo or unknown activity prevent cache-review eligibility. The small manifest is bounded to 1 MiB and 1–64 entries. The report exposes only verification status/counts, not raw hash input or absolute paths.
5. **Known generated cache inventory, no cleanup action.** An existing target must have the Cargo cache-marker signature. The diagnostic counts only the standard debug/release and wasm32-unknown-unknown incremental directories and target-local tmp, without traversing links or reading unknown target trees, executable artifacts, other repositories or system/user caches. A traversal/probe failure blocks eligibility. Eligible **review candidates** are relative paths and byte counts only, not an instruction or clearance to remove them. A low-space snapshot may identify inspectable cache candidates after other independent validations, but still blocks starting a build. No deletion logic exists in this utility.

## Usage

From the repository, supply exact local scope paths, not a whole drive. The following is illustrative; replace the scope with your explicitly owned build workspace.

~~~
$repo = (Get-Item -LiteralPath .).FullName
$scope = (Get-Item -LiteralPath 'D:\my-project-build').FullName
$target = Join-Path $scope 'target'
pwsh -NoProfile -File tools/build_cache_guard.ps1 -RepoRoot $repo -ScopeRoot $scope -TargetRoot $target
~~~

To verify retired build artifacts, optionally add both -ArchiveRoot and -ArchiveManifest (absolute paths). Example manifest schema:

~~~json
{"version":1,"commit":"<current Git HEAD>","files":[{"path":"bin/app.exe","sha256":"<64 hexadecimal digits>"},{"path":"web/app.wasm","sha256":"<64 hexadecimal digits>"}]}
~~~

Archive filenames are relative to the declared archive root. The report does not disclose the absolute scope, repository path, machine identity, connected app environment or process command lines. It reports only its relative target, status, thresholds/counts, archive verification summary and known relative cache paths. Exit 0 means ready on the observed snapshot; exit 2 is blocked/fail-closed. The report always declares noDeletionPerformed and noBuildAuthorization. Even a ready snapshot is not proof that another build or filesystem change cannot occur afterward; it does not guarantee external concurrent behavior. An eligible review list never authorizes deletion.

The script is intentionally Windows-only. It has no apply, force, cleanup or process-termination mode. PowerShell module probe injection is solely for simulated tests; a simulated report is explicitly labeled and is not a live diagnostic.

## Isolated tests

~~~
pwsh -NoProfile -File tools/test_build_cache_guard.ps1
~~~

The tests create a small fake Git repo, Cargo target and binary/hash manifest in a unique temp fixture, also smoke the live Windows disk/CIM probes against that fixture (never the owner’s target), simulate disk and process states, and assert five independent capability groups: path containment/literal special characters/case/Git redirection/CLI redaction, separate drive thresholds and changing samples, active ancestry and unknown process fail-closed, archive mismatch/escape/duplicate/dirty tree/reparse rejection, marker and bounded inventory including real archive and target junction (and file symbolic link when permitted by Windows). The fixture compares every file hash and last-write timestamp before/after an ordinary report, including the fixture Git index, and verifies that the protected binary, synthetic generated caches and outside sentinel remain byte-identical. Git trace-to-file environment pollution is rejected without creating the trace file. Only the test's own exact validated temp fixture is removed afterward; the diagnostic itself is read-only. No Rust or Web build is required.
