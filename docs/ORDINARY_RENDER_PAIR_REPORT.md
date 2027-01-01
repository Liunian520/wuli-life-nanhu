# Read-only anonymous ordinary fixed-render comparisons

`tools/verify_ordinary_render_pairs.py` compares **explicitly selected existing
ordinary synthetic/render-test PNG directories**, not a project tree, browser
profile, camera roll, real map survey, or general image collection. It never
renders, launches, writes, copies, modifies, publishes, accesses the network or
reports any image content, image coordinate, filename, path, or image hash.
It requires installed Pillow; run with `python -B` to avoid bytecode writes.

```text
python -B tools/verify_ordinary_render_pairs.py --pair "<absolute-ordinary-baseline-dir>" "<absolute-ordinary-candidate-dir>"
python -B tools/verify_ordinary_render_pairs.py --pair "<baseline-A>" "<candidate-A>" --pair "<baseline-B>" "<candidate-B>"
python -B tools/test_verify_ordinary_render_pairs.py -v
```

Supply pairs in the same order for a reproducible anonymous report. Each must
be a separate absolute flat directory of ordinary fixed PNG frames; no automatic
source discovery, recursive scanning or missing-frame inference is performed.

Five distinct checks:

1. **Pair completeness.** Compare literal PNG basenames within each explicitly
   supplied directory pair; ambiguous case-fold names and duplicate directory
   groups are rejected. Missing and extra counts fail strict equality. The
   report labels groups with their supplied ordinal only, not filenames or
   identifiers derived from filenames. Unmatched frames are never opened.
2. **Bounded local reads.** Each root and ancestor is checked; symlinks,
   junctions/reparse points, hardlinks, unexpected entries, unsafe paths,
   oversized files and ambiguous names are rejected. Recheck file identity,
   size, mtime, ctime and directory inventory around reads. 32 group pairs,
   512 cumulative frame pairs, 16 MiB/frame and 1 GiB cumulative encoded
   size, 8 million pixels/frame and 600 million total decoded pixels are
   explicit local fixture bounds. This is not a concurrent-filesystem
   security boundary; compare immutable archives only. Invalid PNG,
   animated/multiframe, and non-RGB/RGBA PNG are rejected. Require bounded PNG
   chunk framing (4,096 chunks), initial IHDR and exact IEND at physical EOF.
3. **Encoded vs decoded equality.** Count SHA-identical encoded frames
   separately from strict decoded RGBA pixel identity. A metadata or
   compression-only change may have an identical decoded image; an opaque RGB
   PNG and matching RGBA PNG are compared as RGBA. No color management or
   perceptual metric is used. Actual per-file hashes are never printed.
4. **Anonymous quantitative difference.** Count changed comparable pixels,
   overall fraction, maximum absolute channel delta (including alpha), worst
   pair changed pixel count, and separately count dimension changes. Missing,
   extra or dimension mismatch cannot be treated as identical. No heatmap,
   pixel coordinates, cropping, pixels, labels or screenshot files are emitted.
5. **Strict gate and explicit diagnostics.** Exit 0 only when every supplied pair
   set and every comparable decoded pixel is strictly equal; exit 1 on a valid
   comparison with any difference, exit 2 for rejected input. Optional
   `--diagnostic-max-changed-pixels N --diagnostic-max-channel-delta D` records
   both explicit limits and whether the group/pair maxima fit them, but **never
   changes strict exit status**. Both numbers are required, never inferred.
   There is no visual-quality decision, baseline update, acceptance/release
   authorization, or automatic tolerance. JSON is deterministic aggregate data
   printed to stdout only; redirect outside the compared roots if desired.

The tool complements ordinary browser interaction checks and flat preview
startup-file integrity; it neither replaces them nor attests a successful build.
The five synthetic test groups cover set completeness/no identity output, local
read boundary/size and corruption checks (actual hardlink and junction on Windows; file symlink may be
unavailable), encoded vs decoded equality and read-only snapshots, pixel/alpha
and dimension differences, and the unchanged strict exit under diagnostics.
