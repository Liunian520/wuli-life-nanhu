# Ordinary foley: bounded reusable synthesis and rain-film contact

Five ordinary non-musical audio changes, independent of recorded music,
movement, collision, locations, and non-ordinary mode behavior:

1. Paper open/close caches two immutable lazy noise/filter/envelope templates.
   Each request still produces fresh owned PCM at the current gain, applying
   gain before the original rustle and edge multiplications. Both templates
   together contain 5,760 entries, each three f32 values (69,120 bytes).
2. Five ordinary successful-activity cues cache the fixed clamped, enveloped
   prefix before gain, so repeated ordinary photos/notes/meals/parcels/stamps
   skip waveform/filter work without changing completion events or volume.
   Maximum payload: 17,880 f32 values (71,520 bytes).
3. Ten ordinary roaming cues cache gain-independent texture/envelope pairs,
   preserving the original final multiplication, clamp and literal endpoint
   zeros. Maximum payload: 43,560 pairs (348,480 bytes). The regular ordinary
   source bank remains capped at four; no vehicle behavior changes.
4. Natural ambience still synthesizes a new seeded waveform each time. The
   existing durations are divisible by twelve; the inner five-sixths of the
   old edge envelope is exactly one. Rain does not consume its slow secondary
   filter and the bird-like call consumes neither filter. Skip only those
   unused operations, retaining the precise random-number sequence and original
   output. No additional ambience storage.
5. On a real contact that has already been produced by the existing footstep
   logic, the **original contact remains unchanged**. The ordinary
   sightseeing/daily sound scheduler may add a quiet original 80ms step or
   110ms landing rain-film noise only while ordinary, audible and in Rain,
   excluding the existing known indoor predicate and nontrivial water contact.
   This is a virtual weather accent, not a recording or verified real-world
   surface/shelter claim. Unknown contact sample lengths fail closed.
   There is no new contact tracker, action, travel, or replay.
   The original step recordings and shared step calculation are unchanged.
   A separate capacity-one native/browser bank drops a busy overlay instead
   of evicting or queueing a normal cue. Mute, pause, focus loss, and leaving
   ordinary roaming use the existing ordinary silence path. Natural end
   releases the source, independently of the regular four ordinary sources.
   The two new fixed waveforms are also lazy (18,240 bytes maximum payload).

All fixed cache payloads together are bounded at 507,360 bytes (~0.484 MiB),
excluding fixed vector/allocator bookkeeping. No cache key depends on a
session, position, account, gain, or user data. Each entry is initialized on
first actual use, so unopened activities allocate nothing. Existing source
copies are still owned normally by the audio output; no queue or retained
per-event PCM is added. This is a structural reduction in repeated CPU
synthesis; it is not a frame-rate or listening-quality claim.

## Verification

The Rust tests keep the original sample generators as independent references
and compare every sample bit-for-bit across multiple finite gains (and
existing non-finite behavior where applicable) and multiple ambient seeds.
They also check template identity, sum of payload bounds, all existing
ambient edge indices, the actual eight contact asset lengths and five
existing playback rates, original landing length, gate exclusion, bounded
original rain PCM, and native isolated capacity-one retirement without an
audio device.

The isolated WebAudio bridge check uses real browser AudioContext sources,
synthetic ordinary bridge inputs, no game progression and no media/network
requests:

```text
node tools/test_web_rain_contact.cjs
```

It checks the independent capacity-one rain source and unchanged four-source
ordinary bank, repeated rain rejection while busy, original ordinary eviction
only on its own fifth cue, invalid pointer/length/ordinary-mode/focus gating,
both natural release and forced silence. For a baseline ordinary controls.js
without rain-contact support, pass its local file path and `--old` to test
the prior bank behavior. This fixture is not proof of actual normal game UI
activation, camera paths, real device focus, or human hearing. The actual
ordinary public preview must separately verify the unchanged old contact
and the added rain-only cue, pause/mute cancellation and no replay.
