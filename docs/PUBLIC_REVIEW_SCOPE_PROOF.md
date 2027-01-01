# Read-only public review scope and blob proof

`tools/verify_public_review_scope.py` checks **explicitly authorized public
local Git commit ranges**. The repository must be an explicitly selected local
checkout root and all commits must already be available locally. This is not a
discovery, build, release, permission, approval, or Git write tool. It does not
read blob contents, stage, reset, checkout, commit, fetch, push, merge or change
repository rules. Do not provide a private source tree, private commit, account,
credential, or broad unrelated repository. A human must already know the public
commit identities and intended public paths. It cannot independently prove
public visibility, provenance, signer identity, or CI status.

```text
python -B tools/verify_public_review_scope.py --repo "<absolute-public-checkout>" --cumulative-base <full40hexSHA> --cumulative-head <full40hexSHA> --review <full40hexBaseSHA> <full40hexHeadSHA> docs/example.md tools/example.py --review <full40hexBaseSHA> <full40hexHeadSHA> web/example.js
python -B tools/test_verify_public_review_scope.py -v
```

The five independent conditions:

1. **Explicit immutable identities.** Only full lowercase SHA-1 commit IDs,
   actual local commit objects and nonempty ancestor ranges are accepted.
   Shorthand, branch names, non-commit objects and implicit refs are rejected.
   A review need not share the cumulative commit ancestry when an equivalent
   patch was separately applied; the old/new blob checks below still apply.
   The explicitly supplied checkout root and ancestors must be regular local
   directories, not a symlink/junction. Root must match Git's own checkout
   root. Git subprocesses inherit only required process/path basics, not token,
   credential, proxy or Git override variables. Optional locks, lazy fetch and
   protocol access are disabled. Each read-only subprocess has timeout and
   2 MiB separate stdout/stderr caps; excess ends that own query, not a user task.
2. **Exact declared review scopes.** Supply each independent review's explicit
   expected file paths under `src/`, `web/`, `docs/` or `tools/`. No implicit
   globs, parent traversal, private/sensitive-looking path segments, duplicate
   case-folded paths, overlapping review allowlists, or unexpected roots.
   Compare changed-path counts/sets from commit metadata only and fail any
   missing or unexpected change. Extra path identities are not printed or
   opened; only counted. At most 16 reviews and 256 cumulative supplied/changed
   paths are supported. These are fixture limits, not Git limits.
3. **Exact old blob prerequisites.** For each approved path, the independent
   review base and cumulative base must have the same ordinary blob identity
   and mode, or both be absent. This catches wrong dependency bases before
   claiming a review is equivalent. A mismatching old blob fails strictly;
   the tool does not guess a patch adaptation or approve a conflict resolution.
4. **Exact final reviewed coverage.** For each approved path, review head and
   cumulative head must have identical ordinary blob identity and mode, or
   both be absent after an actual deletion. Both ranges must actually change
   the file. Only regular Git blob modes 100644/100755 are accepted at either
   end; links, submodule/tree entries or type ambiguity fail. The cumulative
   changed path set must equal the union of all disjoint reviewed scopes.
5. **Anonymous strict result.** Exit 0 only for all conditions; exit 1 on a
   valid comparison with any scope/blob/mode failure; exit 2 for invalid input
   or failed local Git queries. Deterministic aggregate counts and review
   ordinals go to stdout, not filenames, private paths, commit IDs, object
   contents, actual blob IDs, credentials or command output. No implicit
   threshold, repair, network, or auto-approval. The report's explicit
   `review_or_release_approval` remains false even if strict proof passes.

It compares committed tree identities, not working-tree edits, so a separate
normal clean checkout/status check remains necessary before any submission.
It does not read/write the index or modify a working tree, and does not prove
source quality, tests, map correctness, or publication. The five fixture groups
build only isolated synthetic repositories, exercise exact/mismatched base/head
and mode, changed path union, missing/deleted/extra rules, output limits and
anonymous determinism, and demonstrate preserved test index/working bytes/mtime.
