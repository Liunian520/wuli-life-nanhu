# Ordinary static startup presentation

These five changes apply exclusively to the **initial loading presentation**:
the decorative boot DOM and its display-only progress/elapsed controller.
They do not change actual resource transfers, integrity checks, admission,
startup percentages, retry decisions, application controls, game modes or
WASM. The existing delivery implementation from its resource-manifest
placeholder onward is unchanged.

1. Each startup inset has a zero fallback when its external safe-area
   variable is absent. The existing variables are used unchanged when present.
2. Title and progress stay in their original flow positions at normal sizes.
   Tiny/enlarged text can instead flow vertically without overlap; text wraps
   and the initial boot region scrolls **only if its measured content actually
   overflows**. Only this overflowing presentation acquires pointer/keyboard
   scrolling. Resizing until content fits, the canvas acquiring its existing
   first mode attribute, or removal of the presentation/elapsed node releases
   that interaction. No canvas control or admission code is modified.
3. Repeated identical visible progress states avoid redundant text, width and
   ARIA attribute writes. Existing actual percentage rounding and backwards
   retry values are retained; the display never advances on a synthetic timer.
4. The display-only 200ms elapsed clock is stopped while the document is
   hidden, resumes from the original `performance.now()` wall elapsed time,
   and retires with the presentation. This does not stop or resume any
   resource work and does not simulate progress.
5. The existing named progressbar is associated with its existing detail
   text for assistive technology. The value and displayed copy are unchanged.

## Isolated presentation verification

```text
node tools/test_boot_presentation.cjs
node tools/test_boot_presentation.cjs "<optional-old-local-web-source-directory>"
```

Use an existing Node/Playwright environment and an installed Edge browser.
The fixture extracts **only** the initial boot markup/style and the
presentation prefix before the delivery-file placeholder; it refuses a
prefix containing loader/network/WASM calls. It opens an isolated blank DOM
with the existing viewport meta, disables GPU/background networking,
blocks HTTP/WebSocket requests, never starts the application and never
writes screenshots, user data or saves.

The real browser checks normal title/progress rectangles and actual click
target, missing inset variables, stress text enlargement and tiny viewports,
wheel/keyboard/emulated touch scroll, resize release, presentation-end
attribute and individual elapsed-node removal, DOM mutation counts, real
elapsed timer callback counts, and the Chromium accessibility tree.
Visibility and presentation-end transitions are synthetic fixture events,
not evidence of real external device focus or successful actual application
loading. Full ordinary public browser startup/entry regression remains a
separate release validation step.
