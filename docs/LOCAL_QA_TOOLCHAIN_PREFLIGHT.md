# Read-only installed ordinary QA toolchain preflight

Local Rust versus a separately chosen expected review toolchain can differ;
late remote Clippy failures do not imply the local build failed. This optional
local diagnostic checks explicitly selected, already installed **trusted local
executables and metadata** before ordinary verification. It does not query CI,
choose a toolchain, install/download/upgrade, change lint settings, execute a
project script, run a build, write files, clear caches, publish or authorize a
review. Supply the expected full stable Rust version yourself based on separately
verified policy; the command never infers or fetches a current CI version.

```text
python -B tools/check_local_qa_toolchain.py --rust-bin "<absolute-already-installed-toolchain-bin>" --expected-rust 1.96.0 --node "<absolute-installed-node-executable>" --playwright-metadata "<absolute-installed-playwright-package.json>"
python -B tools/test_check_local_qa_toolchain.py -v
```

The Rust bin must be a directly installed `toolchains/<name>/bin` with the
adjacent `lib/rustlib` layout, not `.cargo/bin` PATH rustup proxy, symlink or
junction. Pass the resolved direct installed Node executable and direct local
Playwright or Playwright-core package metadata, not a shim/junction path. The
caller must trust these existing tools; this is not executable authentication.

Five independent conditions:

1. **Direct local installed Rust tools.** Fixed absolute-path `rustc --version
   --verbose`, `cargo --version`, `cargo-clippy --version` only, and existing
   clippy-driver file. No shell, arbitrary args or PATH discovery. Rustup
   proxies are refused by the direct installed layout restriction. No inherited
   proxy/token/project Git or Cargo overrides; process PATH limited to direct
   selected installed bin and Windows system directory, offline/no-auto-install
   environment flags. Probe timeout and accepted output size are bounded.
2. **Explicit Rust expectation.** Rust version must equal the independently
   supplied stable version exactly; Rust/Cargo versions must agree and Clippy
   0.1.N must match Rust 1.N release family. Report both installed and requested
   version and mismatch, not asserted latest/remote CI. Inconsistency fails the
   diagnostic; do not change lint severity or automatically remedy it.
3. **Existing WASM target.** Fixed `rustc --print target-libdir --target
   wasm32-unknown-unknown` query must resolve the direct selected toolchain's
   expected target library directory. Only directory/file metadata is checked
   for installed std/core/alloc rlibs. No compiler invocation on source, target
   installation, or dependency download.
4. **Installed Node/Playwright metadata.** Fixed direct `node --version` and
   bounded read-only `package.json` metadata (name and semantic version only)
   for explicitly selected local Playwright/Playwright-core. Reject duplicate
   JSON keys or unsupported names. It does not run Node source, scripts,
   `require`, package manager, launch a browser or assert actual UI behavior.
5. **Running Python and installed metadata.** Report the invoking Python release
   and local Pillow/FontTools distribution metadata versions without importing
   or executing those third-party modules. Missing/unsupported metadata fails;
   no pip or dependency installation. Version strings are format-bounded.

The only output is anonymous stdout JSON with versions/condition states, not
paths, environment secrets, package/script text or subcommand outputs. Exit 0
only when all five pass, exit 1 for missing, unavailable or inconsistent probes,
exit 2 for invalid arguments/expected version. In particular an explicit
version mismatch remains nonzero even if all other dependencies exist. A pass
is not an attestation of a successful compile, usable browser, CI compatibility,
release authorization, or permission to auto-fix. Existing actual native/WASM,
browser and rendered-image tests remain necessary. The five synthetic fixtures
use injected fixed outputs and local synthetic metadata only; they never launch
the fixture marker executables.
