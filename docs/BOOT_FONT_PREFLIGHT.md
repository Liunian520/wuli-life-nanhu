# Read-only ordinary boot-title font preflight

Run this independent check before building a public Web preview whose static
loading title will use the existing bundled title font. It reads only these
three named, explicitly selected public source files:

- `web/index.html` (the boot font placeholder and static heading fragment)
- `assets/title.ttf` (the existing bundled title font)
- `web/title-OFL.txt` (the corresponding supplied public notice)

```text
python -B tools/check_boot_font.py "<absolute-local-public-source-root>"
python -B tools/test_check_boot_font.py -v
```

It uses the existing local FontTools dependency (also used by the existing
project font maintenance tool) and the local-preview integrity tool's
read-only file-boundary helpers. It does not install dependencies, download
or copy external fonts, read other project assets, launch a browser,
modify the source/preview, embed a font, build, publish or upload. The
actual public builder is unchanged; this is an optional explicit preflight
before that workflow. Results/errors are JSON on stdout with exit status
nonzero on a rejected input. Paths, source heading characters and original
copyright metadata text are not printed.

The five checks address gaps in the old static boot-font substitution:

1. **Placeholder identity.** Exactly one `/*BOOT_FONT*/` marker in the
   initial source style block is required. Missing/duplicated or misplaced
   markers cannot silently omit or duplicate the inline font.
2. **TrueType structure.** Check the sfnt header, bounded unique table
   directory, table extents/alignment/no overlap and table checksums,
   expected TrueType tables, basic metrics/glyph count and parseability.
   This is a local structural preflight, not a comprehensive font sanitizer
   or browser rendering guarantee.
3. **Static heading coverage.** Parse only the existing named boot title
   fragment's single h1 and its inline badge, not the game UI or other text.
   Every visible codepoint must have a non-.notdef, nonempty glyph in the
   font's best cmap. This does not verify handwriting aesthetics or all
   game UI text.
4. **Inline payload bound.** Title font input is limited to 128 KiB
   (131,072 bytes); the exact base64 payload length is reported without
   creating a data URI. This is an explicit local startup budget, not
   a general TrueType format limit.
5. **Supplied notice structure.** The public notice must contain the
   expected SIL Open Font License 1.1 structure, with a copyright metadata
   line associated with the supplied font and its OFL metadata. The
   comparison normalizes only whitespace and case; other letters, digits
   and punctuation must still match. This is a metadata/notice format
   association, **not** legal advice, a license-grant proof, or a
   conclusion about authorization. It does not follow URLs.

The isolated test suite generates tiny synthetic font fixtures without
using external fonts. The old substitution accepted missing/duplicate
markers, damaged bytes, a valid font with a missing title glyph, a
valid oversized font and an existing mismatched synthetic notice.
The five preflight test groups reject those cases and accept known
structurally valid input; fixture and source bytes are not modified by
the preflight. The actual existing public title font is small and covers
the existing static boot heading, so this is a regression prevention
gate, not a claim of a current missing glyph or licensing problem.
