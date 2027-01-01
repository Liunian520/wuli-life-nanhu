# Ordinary public Web regression checks

These five independent browser contracts make the ordinary sightseeing checks
repeatable on a **built standard public local preview**. The tests do not build,
upload, publish, alter the application source, or use a signed-in browser
profile. Provide a directory containing the existing local index, standard
WASM, and JavaScript/CSS files (flat uncompressed preview). Do not point at
a private build or personal browser directory.

**Prerequisites:** the tested standard preview must include the existing
ordinary photo center-crop/readback, responsive menu geometry, nature
ambience, ordinary photo/map foley, paper-source cancellation/disconnection,
and the ordinary contact sounds. An older build lacking any of these
features is not a supported baseline and may correctly fail a contract.
The tool does not create, backfill, or skip a missing application feature.

Use Node.js, Playwright with WebSocket routing support (tested with 1.66),
and a local Edge browser; Chrome is also selectable via `RENDER_BROWSER`.
Install dependencies using your project's normal environment, not from
this script. Run one suite at a time if the machine is compiling:

```text
node tools/ordinary_web/fixture_test.cjs
node tools/test_ordinary_web.cjs <public-local-web-directory>
node tools/test_ordinary_web.cjs <public-local-web-directory> photo
```

The optional final argument is `photo`, `menu`, `ambient`, `paper`, or
`rain`. Without it, all five execute sequentially. Each test uses a temporary
Playwright browser/context with no reused storage, a server bound only to
127.0.0.1 and an explicit standard-preview file allowlist, frozen bounded asset
snapshots (WASM SHA256 printed), blocked external HTTP
and WebSocket connections, disabled background browser networking, and blocked
recorded media requests. Synthetic preferences are only in the test profile.
Other unavailable optional resources are not served. Before ordinary gameplay
input, the test requires the positive nature-ambience witness, an import enabled
only for ordinary sightseeing/daily play. No raw image, audio,
real-world location, save file, or browser history is written or exported;
only checks and aggregate summaries on stdout. Redirect stdout if desired.
The test runner returns nonzero on a regression.

1. **photo:** actual ordinary photo capture in keyboard and touch contexts,
   exact 480x270 RGBA center-crop result against the actual framebuffer readback,
   five successful textures in each profile, one muted success, no resume
   replay. Synthetic blur is explicitly an event dispatch, not physical
   device focus or listening quality.
2. **menu:** actual title/pause and ordinary map open/close on desktop,
   landscape touch and portrait touch; existing UI hit handling through
   resize and restore. A moving title must render distinguishable frames;
   no equality or frame-rate claim is made about live scenery. Only hashes
   of title/pause images, not image files, are retained in printed summaries.
3. **ambient:** native WebAudio browser-source scheduling for original
   ordinary rain and leaf ambience, bounded sample/peak/gain evidence in
   ordinary play, mute/pause and no replay, synthetic blur. Actual tab focus
   loss is tested when a headless environment exposes it and otherwise
   reported as a limitation. Synthetic blur runs in separate fresh contexts so it does not rely on unproven headless focus restoration; no listening-quality claim.
4. **paper:** actual ordinary paper-map opening/closing and photo cue,
   natural source completion/disconnection, active source stop on genuine
   application mute or pause actions, synthetic blur and no resume replay.
   A short source can naturally complete before automated pause; the
   recorded silence call proves cancellation was attempted, not artificial
   proof that it stopped in time.
5. **rain:** ordinary clear/rain scheduling reaches each context; generic
   movement and landing each submit valid contact PCM in both contexts.
   This is a regression check, not a new rain-specific sound design or
   an actual map survey. It does not inspect virtual positions.

No external traffic is allowed through the fixture; attempted optional
cloud requests are counted as blocked rather than described as successfully
sent. An attempted recorded-media request fails the suite. All PCM analysis
uses summaries from in-process browser buffers and is not a recording or
human listening test. These tests intentionally cover only ordinary play,
not other game modes, and are not a substitute for native/WASM compile and
render validation.
