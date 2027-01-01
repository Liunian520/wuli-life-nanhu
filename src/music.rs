//! One soundtrack per application, independent of fast travel or restarting a round.
use super::*;
mod arsenal;
mod firearms;
mod foley;
mod footsteps;
mod mechanics;
use foley::recording;
mod sniper;
mod steel;
pub(crate) use firearms::GunCue;
const DEFAULT_VOLUME: u8 = 8;
const LIMIT: u8 = 30;
pub(crate) const TRACK_COUNT: u8 = 2;
const TRACK_NAMES: [&str; 2] = ["南湖主题曲", "经典校歌"];

#[cfg(not(target_arch = "wasm32"))]
fn track_bytes(track: u8) -> &'static [u8] {
    match track % TRACK_COUNT {
        0 if cfg!(nanhu_bgm) => NANHU_TRACK,
        0 => TRACK,
        _ if cfg!(local_track) => TRACK,
        _ => NANHU_TRACK,
    }
}

#[derive(Clone, Copy)]
struct Mix {
    volume: u8,
    muted: bool,
    gain: f32,
}
impl Default for Mix {
    fn default() -> Self {
        Self {
            volume: DEFAULT_VOLUME,
            muted: false,
            gain: 0.,
        }
    }
}
impl Mix {
    fn adjust(&mut self, delta: i8) {
        if delta == 0 {
            self.muted = !self.muted;
        } else {
            let value = if self.muted { 0 } else { self.volume };
            let level = value.saturating_add_signed(delta).min(LIMIT);
            self.muted = level == 0;
            if !self.muted {
                self.volume = level;
            }
        }
    }
    fn step(&mut self, dt: f32, paused: bool, map: bool) {
        if paused || self.muted {
            self.gain = 0.;
            return;
        }
        let target = self.volume as f32 * if map { 0.005 } else { 0.01 };
        let ramp = dt.clamp(0., 0.1) * 0.115;
        self.gain += (target - self.gain).clamp(-ramp, ramp);
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct Output {
    sink: rodio::Sink,
    active_track: u8,
    vocal: Option<(rodio::Sink, f32)>,
    motor: Option<rodio::Sink>,
    wind: Option<rodio::Sink>,
    handle: rodio::OutputStreamHandle,
    _stream: rodio::OutputStream,
}
#[cfg(all(not(target_arch = "wasm32"), not(local_track)))]
const TRACK: &[u8] = &[];
#[cfg(all(not(target_arch = "wasm32"), local_track))]
const TRACK: &[u8] = include_bytes!("../web/zhuoyue.mp3");
#[cfg(all(not(target_arch = "wasm32"), not(nanhu_bgm)))]
const NANHU_TRACK: &[u8] = &[];
#[cfg(all(not(target_arch = "wasm32"), nanhu_bgm))]
const NANHU_TRACK: &[u8] = include_bytes!("../web/bgm_nanhu.mp3");
#[cfg(not(target_arch = "wasm32"))]
impl Output {
    fn open(track: u8) -> Option<Self> {
        let (stream, handle) = rodio::OutputStream::try_default().ok()?;
        let sink = rodio::Sink::try_new(&handle).ok()?;
        sink.pause();
        sink.set_volume(0.);
        let bytes = track_bytes(track);
        if !bytes.is_empty() {
            sink.append(rodio::Decoder::new_looped(std::io::Cursor::new(bytes)).ok()?);
        }
        Some(Self {
            vocal: None,
            motor: rodio::Sink::try_new(&handle).ok(),
            wind: None,
            handle,
            sink,
            active_track: track % TRACK_COUNT,
            _stream: stream,
        })
    }
    fn vocal(&mut self, cue: Option<(f32, f32)>) {
        use invasion::song::{RATE, recording};
        // One controllable source. Joining halfway, muted frames, freeze and
        // reconnects must resume at the boss's current syllable, never at zero.
        if let Some((sink, start)) = &self.vocal {
            if let Some((t, gain)) = cue
                && (start + sink.get_pos().as_secs_f32() - t).abs() < 0.14
            {
                sink.set_volume(gain);
                return;
            }
            sink.stop();
            self.vocal = None;
        }
        if let Some((t, gain)) = cue
            && let Ok(sink) = rodio::Sink::try_new(&self.handle)
        {
            let offset = (t * RATE as f32) as usize;
            if let Some(tail) = recording().get(offset..)
                && !tail.is_empty()
            {
                sink.set_volume(gain);
                sink.append(rodio::buffer::SamplesBuffer::new(
                    1,
                    RATE,
                    vocal_samples(tail, offset),
                ));
                self.vocal = Some((sink, t));
            }
        }
    }
    fn wind(&mut self, gain: f32) {
        use rodio::Source;
        if gain <= 0. {
            if let Some(sink) = &self.wind {
                sink.pause();
            }
            return;
        }
        if self.wind.is_none()
            && let Ok(sink) = rodio::Sink::try_new(&self.handle)
        {
            sink.set_volume(0.);
            sink.append(
                rodio::buffer::SamplesBuffer::new(1, WIND_RATE, wind_loop()).repeat_infinite(),
            );
            self.wind = Some(sink);
        }
        if let Some(sink) = &self.wind {
            sink.set_volume(gain);
            sink.play();
        }
    }
    fn switch_track(&mut self, track: u8, gain: f32) {
        let next = track % TRACK_COUNT;
        if next == self.active_track {
            return;
        }
        let bytes = track_bytes(next);
        if bytes.is_empty() {
            return;
        }
        self.sink.stop();
        if let Ok(sink) = rodio::Sink::try_new(&self.handle)
            && let Ok(src) = rodio::Decoder::new_looped(std::io::Cursor::new(bytes))
        {
            sink.append(src);
            sink.set_volume(gain);
            if gain > 0. {
                sink.play();
            } else {
                sink.pause();
            }
            self.sink = sink;
            self.active_track = next;
        }
    }
    fn reset_drive(&mut self) {
        if let Some(sink) = self.motor.take() {
            sink.stop();
        }
        self.motor = rodio::Sink::try_new(&self.handle).ok();
    }
    fn drive(&mut self, gain: f32, speed: f32, waveform: fn() -> Vec<f32>) {
        use rodio::Source;
        let Some(sink) = &self.motor else { return };
        if gain <= 0. {
            if !sink.is_paused() {
                sink.pause();
            }
            return;
        }
        sink.set_volume(gain);
        sink.set_speed(speed);
        if sink.empty() {
            sink.append(rodio::buffer::SamplesBuffer::new(1, RATE, waveform()).repeat_infinite());
        }
        sink.play();
    }
    fn thump(&self, samples: Vec<f32>) {
        self.play_pcm(samples, RATE);
    }
    fn play_pcm(&self, samples: Vec<f32>, rate: u32) {
        let _ = self
            .handle
            .play_raw(rodio::buffer::SamplesBuffer::new(1, rate, samples));
    }
    fn play(&self, gain: f32, _track: u8) -> bool {
        self.sink.set_volume(gain);
        if gain > 0. {
            self.sink.play()
        } else {
            self.sink.pause()
        }
        !self.sink.empty()
    }
}

#[cfg(target_arch = "wasm32")]
struct Output {
    vocal: Vec<f32>,
    motor: Vec<f32>,
    wind: Vec<f32>,
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_music(gain: f32, enabled: i32, track: i32) -> i32;
    fn nanhu_vocal(data: *const f32, count: usize, rate: u32, gain: f32, offset: f32);
    fn nanhu_thump(data: *const f32, count: usize, rate: u32);
    fn nanhu_wind(data: *const f32, count: usize, rate: u32, gain: f32);
    fn nanhu_motor(data: *const f32, count: usize, rate: u32, gain: f32, speed: f32);
}
#[cfg(target_arch = "wasm32")]
impl Output {
    fn open(_track: u8) -> Option<Self> {
        Some(Self {
            vocal: Vec::new(),
            motor: Vec::new(),
            wind: Vec::new(),
        })
    }
    fn switch_track(&mut self, _track: u8, _gain: f32) {}
    fn vocal(&mut self, cue: Option<(f32, f32)>) {
        use invasion::song::{RATE, recording};
        if self.vocal.is_empty() {
            if cue.is_none() {
                return;
            }
            self.vocal = vocal_samples(recording(), 0);
        }
        let (t, gain) = cue.unwrap_or_default();
        // The browser copies the slice synchronously when starting a voice.
        unsafe { nanhu_vocal(self.vocal.as_ptr(), self.vocal.len(), RATE, gain, t) }
    }
    fn wind(&mut self, gain: f32) {
        if self.wind.is_empty() {
            if gain <= 0. {
                return;
            }
            self.wind = wind_loop();
        }
        // The adapter copies once on start. The helicopter owns its own loop.
        unsafe { nanhu_wind(self.wind.as_ptr(), self.wind.len(), WIND_RATE, gain) }
    }
    fn reset_drive(&mut self) {
        // The Web Audio adapter stops its loop immediately on zero gain.
        unsafe { nanhu_motor(self.motor.as_ptr(), self.motor.len(), RATE, 0., 1.) }
        self.motor.clear();
    }
    fn drive(&mut self, gain: f32, speed: f32, waveform: fn() -> Vec<f32>) {
        if self.motor.is_empty() {
            if gain <= 0. {
                return;
            }
            self.motor = waveform();
        }
        // The browser copies the PCM only when starting a new loop.
        unsafe { nanhu_motor(self.motor.as_ptr(), self.motor.len(), RATE, gain, speed) }
    }
    fn thump(&self, samples: Vec<f32>) {
        self.play_pcm(samples, RATE);
    }
    fn play_pcm(&self, samples: Vec<f32>, rate: u32) {
        // The Web Audio adapter copies the samples before returning.
        unsafe { nanhu_thump(samples.as_ptr(), samples.len(), rate) }
    }
    fn play(&self, gain: f32, track: u8) -> bool {
        // The browser adapter owns the audio element and activation gesture.
        unsafe { nanhu_music(gain, 1, track as i32) != 0 }
    }
}

const RATE: u32 = 24000;
const WIND_RATE: u32 = 16000;
fn wind_loop() -> Vec<f32> {
    decode_ulaw(
        include_bytes!("../assets/foley/plaza/leaves.ulaw"),
        1.,
        false,
    )
}

// Smooth the change at the library threshold. Pause and mute take effect
// immediately, and helicopter/bike pitch changes never affect the trees.
fn wind_level(previous: f32, dt: f32, gain: f32, indoors: bool) -> f32 {
    if gain <= 0. {
        return 0.;
    }
    let target = foley::effect_gain(gain) * if indoors { 0.011 } else { 0.065 };
    previous + (target - previous) * (1. - (-dt.clamp(0., 0.1) * 4.8).exp())
}
const LAUGH_RATE: u32 = 16000;
const LAUGH_SHORT_BYTES: usize = 25600; // 1.6s chuckle slice at 16 kHz
const FROG_LAUGH_ULAW: &[u8] = include_bytes!("../assets/frog_laugh.ulaw");

/// Decode ITU-T G.711 mu-law PCM bytes into normalized samples in `[-1.0, 1.0]`.
/// When `muffled` is true, applies a 1-pole low-pass filter to simulate building cover.
fn decode_ulaw(bytes: &[u8], gain: f32, muffled: bool) -> Vec<f32> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut low = 0.0_f32;
    for &raw in bytes {
        let u = !raw;
        let sign = if (u & 0x80) != 0 { -1.0_f32 } else { 1.0_f32 };
        let exp = ((u >> 4) & 0x07) as i32;
        let mant = (u & 0x0f) as i32;
        let t = (((mant << 3) + 0x84) << exp) - 0x84;
        let mut x = sign * (t as f32 / 32768.0) * gain;
        if muffled {
            low += (x - low) * 0.18;
            x = low;
        }
        out.push(x.clamp(-1.0, 1.0));
    }
    out
}

// A short irregular air flutter sits underneath the supplied vocal. Both use
// the absolute sample index, so walking back in never retriggers a burst.
fn vocal_samples(bytes: &[u8], offset: usize) -> Vec<f32> {
    use invasion::song::{RATE, pulse};
    let mut samples = decode_ulaw(bytes, 1., false);
    // One envelope evaluation per 5 ms. The onset curves take at least 80 ms.
    let span = RATE as usize / 200;
    for (i, block) in samples.chunks_mut(span).enumerate() {
        let start = offset + i * span;
        let t = start as f32 / RATE as f32;
        let a = pulse(t);
        let b = pulse(t + 0.005);
        if a + b == 0. {
            continue;
        }
        for (k, x) in block.iter_mut().enumerate() {
            let n = (start + k) as u32;
            let t = n as f32 / RATE as f32;
            let flutter = t * 376. + 2.35 * (t * 46.).sin() + 0.62 * (t * 122.).sin();
            let air = (n.wrapping_mul(747796405).rotate_left(9) >> 16) as f32 / 32768. - 1.;
            let pressure =
                (flutter.sin() + 0.32 * (2.16 * flutter).sin() + 0.16 * air).clamp(-0.69, 0.69);
            let amt = a + (b - a) * k as f32 / span as f32;
            *x = (*x * (1. - 0.09 * amt) + pressure * 0.16 * amt).clamp(-1., 1.);
        }
    }
    samples
}

fn laugh_samples(full: bool, gain: f32, muffled: bool) -> Vec<f32> {
    let slice = if full {
        FROG_LAUGH_ULAW
    } else {
        &FROG_LAUGH_ULAW[..FROG_LAUGH_ULAW.len().min(LAUGH_SHORT_BYTES)]
    };
    let mut samples = decode_ulaw(slice, gain, muffled);
    if !full {
        // Smooth 80 ms fade-out so short taunt chuckles never click.
        let fade = ((LAUGH_RATE as usize) * 80 / 1000).min(samples.len());
        let start = samples.len() - fade;
        for (i, s) in samples[start..].iter_mut().enumerate() {
            let t = 1.0 - (i as f32 + 1.0) / fade as f32;
            *s *= t;
        }
    }
    samples
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DriveVoice {
    Finale,
    Electric,
    Pedal,
    Rotor,
}

fn drive_voice(g: &Game, inserting: bool) -> DriveVoice {
    if inserting {
        DriveVoice::Rotor
    } else if g.mode == PlayMode::Invasion && g.raid.finale_music() {
        DriveVoice::Finale
    } else if g.bike && g.borrowed.is_some_and(life::parking::Bike::pedal) {
        DriveVoice::Pedal
    } else {
        DriveVoice::Electric
    }
}

fn motor_loop() -> Vec<f32> {
    rolling_loop(false)
}

fn pedal_loop() -> Vec<f32> {
    rolling_loop(true)
}

fn rolling_loop(pedal: bool) -> Vec<f32> {
    // Both bikes roll on tyres. Prime the filter across the seam and
    // fit whole cycles of wheel and drivetrain motion in two seconds.
    let mut seed = 1709u32;
    let mut noise = (0..RATE * 2)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i32 as f32 / i32::MAX as f32
        })
        .collect::<Vec<_>>();
    let mut low = 0.;
    let mut rumble = 0.;
    let mut filter = |x: f32| {
        low += (x - low) * 0.24;
        rumble += (low - rumble) * 0.064;
        rumble + 0.22 * low
    };
    for &x in &noise[noise.len() - 240..] {
        filter(x);
    }
    for (i, x) in noise.iter_mut().enumerate() {
        let t = TAU * i as f32 / RATE as f32;
        let road = filter(*x);
        *x = if pedal {
            // Soft tyre hiss and tiny broadband link contacts. Reuse
            // the same voice as the motor so changing bikes cannot stack.
            let roll = 0.67 + 0.05 * (4. * t).sin();
            let chain = (1. - (i % 480) as f32 / 60.).max(0.);
            road * roll + *x * (0.012 + 0.064 * chain * chain)
        } else {
            let phase = 172. * t + 0.21 * (6.5 * t).sin();
            road + 0.068 * phase.sin() + 0.018 * (3. * phase).sin()
        };
    }
    noise
}

fn motor_mix(g: &Game, gain: f32) -> (f32, f32) {
    if g.map || g.current_vehicle() != Some(VehicleKind::Bike) {
        return (0., 1.);
    }
    let speed = (g.velocity.length() / 9.5).min(1.5);
    let volume = gain * speed.sqrt() * (0.66 + 0.47 * g.suspension.throttle);
    (volume, 0.34 + 0.74 * speed)
}

fn engine_loop() -> Vec<f32> {
    // A four-cylinder loop with its harmonics lifted into the 200-1500 Hz band:
    // the old buffer lived almost entirely below 200 Hz, which laptop speakers
    // simply cannot reproduce, so the engine was inaudible over the music.
    // Every tone completes whole cycles in the two second buffer, so the loop
    // point stays silent even under pitch shifting.
    let count = (RATE * 2) as usize;
    let mut seed = 0x51ed_2193_u32;
    let noise = (0..count)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i32 as f32 / i32::MAX as f32
        })
        .collect::<Vec<_>>();
    let (mut low, mut body) = (0., 0.);
    let mut split = |x: f32| {
        low += (x - low) * 0.16;
        body += (low - body) * 0.045;
        (low - body, body)
    };
    for &x in &noise[count - 512..] {
        split(x);
    }
    let mut out = Vec::with_capacity(count);
    for (i, x) in noise.iter().enumerate() {
        let phase = TAU * i as f32 / count as f32;
        // 45 firing events across the loop: ~1080 rpm at playback speed 1.
        let fire = 45. * phase;
        let pulse = (0.5 + 0.5 * fire.cos()).powi(2);
        // Harmonics up to ~1 kHz so the note survives small speakers.
        let tone = fire.sin()
            + 0.62 * (2. * fire).sin()
            + 0.5 * (3. * fire + 0.6 * phase.sin()).sin()
            + 0.4 * (4. * fire).sin()
            + 0.34 * (6. * fire).sin()
            + 0.28 * (8. * fire + 0.4 * phase.cos()).sin()
            + 0.22 * (12. * fire).sin()
            + 0.16 * (18. * fire).sin();
        let (rasp, rumble) = split(*x);
        out.push(0.34 * pulse * tone + 0.22 * rasp + 0.24 * rumble + 0.1 * pulse * rasp);
    }
    // Normalise so raising the mid band did not change the headroom the mixer
    // expects (the previous buffer peaked around 0.5).
    let peak = out.iter().fold(0.0_f32, |p, s| p.max(s.abs())).max(1e-6);
    let scale = 0.82 / peak;
    for s in &mut out {
        *s *= scale;
    }
    out
}

fn engine_mix(g: &Game, gain: f32) -> (f32, f32) {
    if g.map || g.current_vehicle() != Some(VehicleKind::Car) {
        return (0., 1.);
    }
    let speed = g.velocity.length();
    let rev = (speed / race::BASE_TOP).min(1.2);
    let throttle = g.suspension.throttle.abs().min(1.);
    // The car sits well above the music bed: the shared mix gain is only ~0.08
    // at the default volume, which left the engine inaudible under the bgm.
    // Idle never drops out; throttle and speed add pitch and a little volume.
    let base = (gain * 6.5).min(0.92);
    let volume = base * (0.66 + 0.5 * throttle) * (0.7 + 0.3 * rev);
    (volume, 0.62 + 1.05 * rev + 0.22 * throttle)
}

// Five revolutions in 7/6 s match the four blades at 27 radians per second.
// All tonal components complete whole cycles at the loop boundary.
mod mother;
fn rotor_loop() -> Vec<f32> {
    let count = (RATE * 7 / 6) as usize;
    let mut seed = 0x42bd74a1_u32;
    let mut pcm = (0..count)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i32 as f32 / i32::MAX as f32
        })
        .collect::<Vec<_>>();
    let (mut low, mut air) = (0., 0.);
    let mut wind = |n: f32| {
        low += (n - low) * 0.032;
        air += (n - air) * 0.22;
        (low, air - low)
    };
    for &n in &pcm[count - 384..] {
        wind(n);
    }
    for (i, sample) in pcm.iter_mut().enumerate() {
        let (wash, hiss) = wind(*sample);
        let phase = TAU * i as f32 / count as f32;
        let shaft = 5. * phase;
        let blade = 4. * shaft + 0.09 * shaft.sin();
        let pulse = (0.5 + 0.5 * blade.cos()).powi(4) * (0.87 + 0.13 * shaft.cos());
        let chop = (4. * blade).sin() + 0.48 * (7. * blade).sin();
        let turbine = (717. * phase + 0.28 * (3. * phase).sin()).sin();
        *sample = (0.10 + 0.39 * pulse) * chop
            + 0.38 * wash
            + (0.085 + 0.38 * pulse) * hiss
            + 0.05 * (47. * phase).sin()
            + 0.032 * turbine;
    }
    pcm
}

fn rotor_mix(t: f32, volume: u8) -> (f32, f32) {
    let ease = |x: f32| {
        let x = x.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let distance = ease((t - 0.85) / 2.8);
    let fade = ease(t / 0.22) * ease((4.1 - t) / 0.82);
    let level = volume.min(LIMIT) as f32;
    let gain = 0.70 * level / (level + 14.) * fade * (1. - 0.64 * distance);
    (gain, 1.03 - 0.11 * distance)
}

// Offline mix for a complete, unskipped survey take. Playback below uses
// the same loop and curves, driven by the actual cutscene clock.
#[cfg(any(test, not(target_arch = "wasm32")))]
#[allow(dead_code)]
pub(crate) fn insertion_pcm(volume: u8) -> Vec<f32> {
    let pcm = rotor_loop();
    let mut phase = 0.0_f64;
    (0..RATE * 41 / 10)
        .map(|i| {
            let (gain, speed) = rotor_mix(i as f32 / RATE as f32, volume);
            let index = phase as usize;
            let a = pcm[index];
            let b = pcm[(index + 1) % pcm.len()];
            let sample = a + (b - a) * phase.fract() as f32;
            phase = (phase + speed as f64) % pcm.len() as f64;
            sample * gain
        })
        .collect()
}

// Low falling pitch followed by a short rattle of debris.
fn tower_sound(gain: f32) -> Vec<f32> {
    let mut seed = 713_u32;
    (0..RATE / 2)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let t = i as f32 / RATE as f32;
            let noise = (seed as f32 / u32::MAX as f32) * 2. - 1.;
            let bass = (TAU * (42. * t + 1.4 * (1. - (-40. * t).exp()))).sin();
            (bass * 1.7 + noise * 0.48) * gain * (-8.2 * t).exp()
        })
        .collect()
}
fn tyre_sound(rear: bool, strength: f32, gain: f32) -> Vec<f32> {
    // Short tyre slap followed by a lower resonance through the frame.
    let hz = if rear { 83. } else { 113. };
    let hard = traversal::ease((strength - 0.15) / 0.85);
    let volume = gain * strength;
    (0..RATE / 8)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let phase = TAU * (hz * t + 0.84 * (1. - (-97. * t).exp()));
            let slap = (phase * 3.7).sin() * 0.35 + (phase * 8.3).sin() * 0.14;
            // At speed the plastic fairing rattles briefly as the fork unloads.
            let release = (t - if rear { 0.049 } else { 0.037 }).max(0.);
            let ring = TAU * release;
            let trim =
                (0.16 * (ring * 377.).sin() + 0.09 * (ring * 906.).sin()) * (-78. * release).exp();
            volume
                * (phase.sin() * (-43. * t).exp()
                    + (0.22 + hard * 0.78) * slap * (-160. * t).exp()
                    + hard * trim)
        })
        .collect()
}
fn combat_tick_sound(kind: u8, gain: f32) -> Vec<f32> {
    // 1: crisp hit tick, 2: bright metallic crit chime, 3: resonant armor-break / perfect-dodge chord.
    let (dur, base_hz, second_hz, decay) = match kind {
        3 => (RATE / 5, 587., 880., 16.),
        2 => (RATE / 9, 1046., 1568., 28.),
        _ => (RATE / 18, 740., 1110., 52.),
    };
    let vol = gain.clamp(0., 0.85);
    (0..dur)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let env = (1. - (-600. * t).exp()) * (-decay * t).exp();
            let a = (TAU * base_hz * t).sin();
            let b = (TAU * second_hz * t).sin() * 0.55;
            let c = if kind >= 3 {
                (TAU * 1318. * t).sin() * 0.35
            } else {
                0.
            };
            (vol * env * (a + b + c) * 0.55).clamp(-0.92, 0.92)
        })
        .collect()
}

// Short filtered noise transients, a falling pressure pulse and a delayed mechanical click.
// Impacts are queued independently so a projectile can arrive after the next shot.
fn transient(hz: f32, duration: f32, crack: f32, body: f32, gain: f32) -> Vec<f32> {
    let mut seed = 0xc19a18d1u32;
    let mut low = 0.;
    (0..(RATE as f32 * duration) as usize)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let t = i as f32 / RATE as f32;
            let u = t / duration;
            let noise = seed as f32 / 2147483648. - 1.;
            low += (noise - low) * 0.19;
            let boom = (TAU * hz * t * (1.45 - 0.65 * u)).sin();
            let click = (t - 0.043).abs();
            let wave = crack
                * ((noise - low) * (-t * 86.).exp() + noise * 0.25 * (-click * 230.).exp())
                + (body * boom + low * 1.6) * (-u * 4.7).exp();
            (gain * wave * (1. - u) * (t * 6000.).min(1.)).clamp(-0.9, 0.9)
        })
        .collect()
}

fn blade_cue(event: u8, gain: f32) -> Vec<f32> {
    steel::cue(event, gain)
}

fn gun_sound(kind: invasion::FirearmKind, gain: f32) -> Vec<f32> {
    use invasion::FirearmKind::*;
    let (hz, len, snap, body) = match kind {
        AssaultRifle => (118., 0.19, 1.2, 0.74),
        Smg => (168., 0.12, 1., 0.51),
        Shotgun => (78., 0.35, 1.55, 0.88),
        SniperRifle => (94., 0.46, 1.86, 0.96),
        Minigun => (138., 0.11, 0.85, 0.55),
        GrenadeLauncher => (70., 0.25, 0.41, 0.94),
        RocketLauncher => (55., 0.51, 0.65, 0.80),
        Flamethrower => (45., 0.21, 0.08, 0.07),
    };
    transient(hz, len, snap, body, gain)
}

fn impact_sound(surface: invasion::ImpactSound, gain: f32) -> Vec<f32> {
    use invasion::ImpactSound::*;
    match surface {
        Dirt => transient(145., 0.09, 0.55, 0.13, gain),
        Masonry => transient(680., 0.16, 1.05, 0.34, gain),
        Target => transient(98., 0.13, 0.68, 0.85, gain),
        Blast => transient(48., 0.64, 1.25, 1.15, gain),
    }
}

// The projectile owns the cue even if the player has switched weapons.
const SNIPER_HIT: u8 = 4;
const SNIPER_KILL: u8 = 5;
const SNIPER_SURFACE: u8 = 6;
pub(crate) fn sniper_hit_sfx(killed: bool) -> u8 {
    if killed { SNIPER_KILL } else { SNIPER_HIT }
}

pub struct Music {
    mix: Mix,
    track: u8,
    output: Option<Output>,
    tried_output: bool,
    available: bool,
    drive_voice: DriveVoice,
    /// The car engine loop shares the motor channel with the bike whirr, so the
    /// buffer has to be restarted when the vehicle changes.
    engine_active: bool,
    footsteps: footsteps::Tracker,
    wind_gain: f32,
    duck: f32,
    hit_take: usize,
}
impl Music {
    pub fn new(scripted: bool) -> Self {
        let has_track = cfg!(any(local_track, nanhu_bgm));
        let output = if scripted || !has_track {
            None
        } else {
            Output::open(0)
        };
        Self {
            available: output.is_some(),
            drive_voice: DriveVoice::Electric,
            engine_active: false,
            footsteps: footsteps::Tracker::default(),
            wind_gain: 0.,
            duck: 0.,
            hit_take: 0,
            tried_output: scripted || has_track,
            mix: Mix::default(),
            track: 0,
            output,
        }
    }
    pub(crate) fn level(&self) -> (u8, bool) {
        (self.mix.volume, self.mix.muted)
    }
    pub(crate) fn set_level(&mut self, volume: u8, muted: bool) {
        self.mix.volume = volume.clamp(1, LIMIT);
        self.mix.muted = muted;
    }
    pub(crate) fn track(&self) -> u8 {
        self.track
    }
    pub(crate) fn track_name(&self) -> &'static str {
        TRACK_NAMES[(self.track % TRACK_COUNT) as usize]
    }
    pub(crate) fn set_track(&mut self, track: u8) {
        let next = track % TRACK_COUNT;
        if next != self.track {
            self.track = next;
            if let Some(output) = &mut self.output {
                output.switch_track(next, self.mix.gain);
            }
        }
    }
    pub(crate) fn next_track(&mut self) {
        self.set_track((self.track + 1) % TRACK_COUNT);
    }
    pub fn status(&self) -> String {
        if self.mix.muted {
            "已静音".into()
        } else {
            format!("{}/{}", self.mix.volume, LIMIT)
        }
    }
    pub fn update(&mut self, g: &mut Game, scene: &Scene, paused: bool) {
        if !self.tried_output
            && (g.bike
                || g.race.active
                || g.firearms_mode()
                || g.pursuit.is_some()
                || footsteps::should_open(g, paused))
        {
            self.tried_output = true;
            self.output = Output::open(self.track);
        }
        let old = self.mix.gain * (1. - self.duck);
        let switched = !paused && is_key_pressed(KeyCode::Backslash);
        if switched {
            self.next_track();
            let msg = format!("背景音乐  /  {} (\\)", self.track_name());
            if g.mode == PlayMode::Invasion {
                g.raid.tell(if self.track == 0 {
                    "背景音乐  /  南湖主题曲 (\\)"
                } else {
                    "背景音乐  /  经典校歌 (\\)"
                });
            } else {
                g.say(msg);
            }
        }
        let key = if is_key_pressed(KeyCode::P) {
            Some(0)
        } else if is_key_pressed(KeyCode::LeftBracket) {
            Some(-2)
        } else if is_key_pressed(KeyCode::RightBracket) {
            Some(2)
        } else {
            None
        };
        if let Some(delta) = key {
            self.mix.adjust(delta);
        }
        self.mix.step(get_frame_time(), paused, g.map);
        let shot = g.raid.shot_sound.take();
        let surface = g.raid.impact_sound.take();
        let impact = std::mem::take(&mut g.raid.sound);
        let hit_sfx = std::mem::take(&mut g.raid.hit_sfx);
        let solo = g.raid.extracting();
        let handling = g.raid.gun_handling();
        // Drain even during mute and pause. A stalled frame can advance
        // through several contacts, including a shot on the final frame.
        let reload = g.raid.take_reload_sounds();
        let blade = g.raid.take_blade_sound();
        let roof = g.raid.take_roof_sound();
        let bolt = g.raid.take_bolt_sound();
        let sniper_cue =
            g.raid.field_weapons() && matches!(hit_sfx, SNIPER_HIT | SNIPER_KILL | SNIPER_SURFACE);
        let laugh = std::mem::take(&mut g.raid.laugh_audio);
        let muffled = g.raid.laugh_muffled;
        let hits = std::mem::take(&mut g.suspension.thumps);
        // Music fades in over many frames. A short push-off on the first
        // frame must still sound at the selected effects level.
        let foot_gain = if paused || self.mix.muted || self.output.is_none() {
            0.
        } else {
            self.mix.volume as f32 * 0.03
        };
        let foot = self.footsteps.step(g, scene, foot_gain);
        let has_track = cfg!(any(local_track, nanhu_bgm));
        if let Some(output) = &mut self.output {
            // Both backends cache the looping PCM. Drop it when changing
            // drivetrain or skipping the helicopter insertion.
            let insertion = g.raid.insertion_time();
            let voice = drive_voice(g, insertion.is_some());
            if self.drive_voice != voice {
                output.reset_drive();
                self.drive_voice = voice;
                self.engine_active = false;
            }
            let engine = insertion.is_none() && g.current_vehicle() == Some(VehicleKind::Car);
            if self.engine_active != engine {
                output.reset_drive();
                self.engine_active = engine;
            }
            if let Some(t) = insertion {
                let volume = if paused || g.map || self.mix.muted {
                    0
                } else {
                    self.mix.volume
                };
                let (gain, speed) = rotor_mix(t, volume);
                output.drive(gain, speed, rotor_loop);
            } else if voice == DriveVoice::Finale {
                output.drive(
                    if paused || g.map || self.mix.muted {
                        0.
                    } else {
                        self.mix.gain * 0.91
                    },
                    1.,
                    mother::score,
                );
            } else if engine {
                let (gain, speed) = engine_mix(g, self.mix.gain);
                output.drive(gain, speed, engine_loop);
            } else {
                let (gain, speed) = motor_mix(g, self.mix.gain);
                if voice == DriveVoice::Pedal {
                    output.drive(gain, speed, pedal_loop);
                } else {
                    output.drive(gain, speed, motor_loop);
                }
            }
            let vocal = if g.mode == PlayMode::Invasion && !g.map && self.mix.gain > 0. {
                g.raid.nearby_song()
            } else {
                None
            };
            output.vocal(vocal.map(|(t, g)| (t, g * (self.mix.gain * 2.65).min(0.66))));
            // Lower only the backing track. Leave weapons, footsteps and impact cues alone.
            let target = if voice == DriveVoice::Finale {
                1.
            } else {
                vocal.map_or(0., |(_, g)| g * 0.84)
            };
            let ramp = get_frame_time().clamp(0., 0.1) * 3.;
            self.duck += (target - self.duck).clamp(-ramp, ramp);
            let backing = self.mix.gain * (1. - self.duck);
            if has_track
                && (backing != old || key.is_some() || switched || cfg!(target_arch = "wasm32"))
            {
                self.available = output.play(backing, self.track);
            }
            if let Some(contact) = foot {
                output.thump(contact);
            }
            let gain = (self.mix.gain * 3.).min(0.54);
            let outdoors = solo && g.mode == PlayMode::Invasion && !g.map && !g.raid.finished();
            self.wind_gain = wind_level(
                self.wind_gain,
                get_frame_time(),
                if outdoors { gain } else { 0. },
                solo && g.raid.sniper_report().0,
            );
            output.wind(self.wind_gain);
            if self.mix.gain > 0. && !g.map {
                if roof != 0 {
                    output.thump(mother::cue(roof, gain));
                }
                if blade != 0 {
                    output.thump(blade_cue(blade, gain));
                }
                if let Some(kind) = shot {
                    if let Some(id) = g.raid.gun_id(kind) {
                        let (indoors, _) = g.raid.sniper_report();
                        let variant = g.raid.ammo[kind.index()];
                        output.thump(arsenal::shot(id, gain, indoors, variant));
                    } else {
                        output.thump(gun_sound(kind, gain));
                    }
                }
                if sniper_cue {
                    // One confirmation replaces both the generic impact and tick.
                    if hit_sfx == SNIPER_SURFACE {
                        if let Some(surface) = surface {
                            output.thump(sniper::surface(surface, gain));
                        }
                    } else {
                        output.thump(sniper::confirmation(
                            hit_sfx == SNIPER_KILL,
                            gain,
                            self.hit_take,
                        ));
                        self.hit_take = (self.hit_take + 1) % 3;
                    }
                } else if let Some(surface) = surface
                    && !(solo && hit_sfx > 0 && surface == invasion::ImpactSound::Target)
                {
                    output.thump(if solo {
                        foley::impact(surface, gain)
                    } else {
                        impact_sound(surface, gain)
                    });
                }
                if !paused && !g.raid.finished() {
                    if let Some((id, cue)) = handling {
                        output.thump(firearms::handling(id, cue, gain));
                    }
                    for (id, cue, late) in reload {
                        output.thump(mechanics::reload_sound(id, cue, late, gain));
                    }
                    if bolt & 1 != 0 {
                        output.thump(sniper::bolt(false, gain));
                    }
                    if bolt & 2 != 0 {
                        output.thump(sniper::bolt(true, gain));
                    }
                }
            }
            if impact > 0. && self.mix.gain > 0. {
                output.thump(tower_sound(impact * self.mix.gain));
            }
            if !sniper_cue && hit_sfx > 0 && self.mix.gain > 0. && !g.map {
                output.thump(if solo {
                    let clip = foley::hit(hit_sfx >= 2, gain, self.hit_take);
                    self.hit_take = (self.hit_take + 1) % 3;
                    clip
                } else {
                    combat_tick_sound(hit_sfx, (self.mix.gain * 2.4).min(0.85))
                });
            }
            if laugh > 0.05 && self.mix.gain > 0. {
                let full = laugh >= 0.8;
                let vol = if full {
                    (self.mix.gain * 5.2).clamp(0.18, 0.92)
                } else {
                    (self.mix.gain * 3.8).clamp(0.14, 0.70)
                };
                output.play_pcm(laugh_samples(full, vol, muffled), LAUGH_RATE);
            }
            for (i, strength) in hits.into_iter().enumerate() {
                if strength > 0.02 && self.mix.gain > 0. && !g.map {
                    output.thump(tyre_sound(i == 1, strength, self.mix.gain * 1.9));
                }
            }
        }
        if key.is_some() && !paused {
            let level = if self.mix.muted {
                "已静音".to_owned()
            } else {
                format!("{}%", self.mix.volume)
            };
            if has_track && !self.available && !self.mix.muted {
                g.say("音乐暂不可用".into());
            } else {
                g.say(format!("音量    /    {level}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frog_vocal_keeps_sample_position_when_entering_earshot() {
        use invasion::song::{DURATION, RATE, recording};
        let clip = recording();
        assert!((clip.len() as f32 / RATE as f32 - DURATION).abs() < 0.04);
        let all = vocal_samples(clip, 0);
        assert!(all.iter().all(|s| s.is_finite() && s.abs() <= 1.));
        let n = RATE as usize * 7 + 83;
        let late = vocal_samples(&clip[n..], n);
        assert!(
            late.iter()
                .zip(&all[n..])
                .all(|(a, b)| (a - b).abs() < 0.002)
        );
    }

    #[test]
    fn courtyard_loop_survives_the_seam_and_ducks_inside() {
        let sound = wind_loop();
        assert_eq!(sound.len(), WIND_RATE as usize * 24);
        assert!((sound[0] - sound[sound.len() - 1]).abs() < 0.10);
        assert!(sound.iter().all(|v| v.abs() < 0.8));
        for second in sound.as_chunks::<16000>().0 {
            let power = second.iter().map(|v| v * v).sum::<f32>() / 16000.;
            assert!((0.005..0.06).contains(&power));
        }
        let ramp = |gain, indoor| (0..60).fold(gain, |x, _| wind_level(x, 1. / 60., 0.24, indoor));
        let plaza = ramp(0., false);
        let hall = ramp(plaza, true);
        assert!(plaza > 0.04 && hall > 0. && hall < plaza * 0.2);
        assert!(wind_level(plaza, 0.016, 0.24, true) > plaza * 0.9);
        assert_eq!(wind_level(plaza, 0.016, 0., false), 0.);
    }

    #[test]
    fn butterfly_cues_are_short_separate_and_leave_mix_headroom() {
        let peak = |x: &[f32]| x.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        let sounds = [2, 3, 6, 7, 8, 9].map(|event| {
            let cue = blade_cue(event, 0.54);
            assert!(cue.len() <= RATE as usize * 9 / 100);
            assert!(cue.iter().all(|x| x.is_finite()));
            assert_eq!((cue[0], cue[cue.len() - 1]), (0., 0.));
            assert!((0.02..0.32).contains(&peak(&cue)));
            assert_eq!(peak(&blade_cue(event, 0.)), 0.);
            cue
        });
        assert!(peak(&sounds[0]) < peak(&sounds[1]));
        for cue in &sounds[3..=4] {
            assert!(peak(&cue[cue.len() / 3..cue.len() * 2 / 3]) > 0.04);
        }
        assert!(
            sounds
                .windows(2)
                .all(|pair| pair[0][..120] != pair[1][..120])
        );
    }

    #[test]
    fn the_engine_loop_is_seamless_and_bounded() {
        let pcm = engine_loop();
        assert_eq!(pcm.len(), RATE as usize * 2);
        assert!(pcm.iter().all(|s| s.is_finite()));
        let peak = pcm.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        assert!((0.12..0.95).contains(&peak), "peak {peak}");
        // The buffer repeats forever, so the seam must not click.
        let seam = (pcm[0] - pcm[pcm.len() - 1]).abs();
        assert!(seam < 0.12, "loop seam {seam}");
        // Brightness guard: the note has to cut through laptop speakers, so the
        // buffer must go well above the ~200 Hz the old one was stuck below.
        let crossings = pcm
            .windows(2)
            .filter(|w| (w[0] < 0.) != (w[1] < 0.))
            .count();
        let hz = crossings as f32 / 2.;
        assert!(hz > 220., "engine loop is too dark: {hz} Hz average");
        // Idle pulses keep the loop alive in the middle, not just at the ends.
        let mid = &pcm[pcm.len() / 3..pcm.len() * 2 / 3];
        let energy = mid.iter().map(|s| s * s).sum::<f32>() / mid.len() as f32;
        assert!(energy > 0.002, "engine loop is too quiet: {energy}");
    }

    #[test]
    fn knife_inspect_swings_and_stops_have_distinct_envelopes() {
        let peak = |x: &[f32]| x.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        let [spin, stop, heavy, snap, cloth] = [10, 11, 12, 13, 14].map(|event| {
            let cue = blade_cue(event, 0.54);
            assert!(cue.iter().all(|x| x.is_finite()));
            assert!((0.02..0.32).contains(&peak(&cue)));
            assert_eq!((cue[0], cue[cue.len() - 1]), (0., 0.));
            assert_eq!(peak(&blade_cue(event, 0.)), 0.);
            assert_eq!(cue, blade_cue(event, 1.));
            cue
        });
        assert_eq!(spin.len(), RATE as usize * 198 / 1000);
        assert!(heavy.len() > spin.len() && spin.len() > cloth.len());
        assert!(peak(&stop) < peak(&snap) && peak(&cloth) < peak(&spin));
        for cue in [spin, heavy, cloth] {
            assert!(peak(&cue[..cue.len() / 8]) < 0.2 * peak(&cue));
        }
        for cue in [stop, snap] {
            assert!(peak(&cue[..cue.len() / 4]) > 4. * peak(&cue[cue.len() / 2..]));
        }
    }

    #[test]
    fn gun_and_surface_transients_are_distinct_and_bounded() {
        use invasion::ImpactSound::*;
        let mut samples: Vec<_> = invasion::FirearmKind::ALL
            .into_iter()
            .map(|kind| gun_sound(kind, 0.5))
            .collect();
        samples.extend([Dirt, Masonry, Target, Blast].map(|hit| impact_sound(hit, 0.5)));
        for (i, sound) in samples.iter().enumerate() {
            assert!(sound.iter().any(|s| s.abs() > 0.08));
            assert!(sound.iter().all(|s| s.is_finite() && s.abs() <= 0.91));
            assert!(!samples[..i].contains(sound));
        }
    }
    #[test]
    fn combat_tick_audio_is_distinct_and_bounded() {
        let hit = combat_tick_sound(1, 0.5);
        let crit = combat_tick_sound(2, 0.5);
        let brk = combat_tick_sound(3, 0.5);
        assert!(hit.len() < crit.len() && crit.len() < brk.len());
        for samples in [hit, crit, brk] {
            assert!(samples.iter().any(|s| s.abs() > 0.08));
            assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 0.95));
        }
    }

    #[test]
    fn frog_laugh_ulaw_decodes_bounded_and_muffles_highs() {
        assert_eq!(FROG_LAUGH_ULAW.len(), 69600);
        let clear = decode_ulaw(FROG_LAUGH_ULAW, 0.85, false);
        let muffled = decode_ulaw(FROG_LAUGH_ULAW, 0.85, true);
        assert_eq!(clear.len(), FROG_LAUGH_ULAW.len());
        assert_eq!(muffled.len(), FROG_LAUGH_ULAW.len());
        assert!(
            clear
                .iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s))
        );
        assert!(
            muffled
                .iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s))
        );
        let hf = |v: &[f32]| -> f32 { v.windows(2).map(|w| (w[1] - w[0]).abs()).sum() };
        assert!(hf(&muffled) < hf(&clear) * 0.7);
        let short = laugh_samples(false, 0.6, false);
        assert_eq!(short.len(), LAUGH_SHORT_BYTES);
        assert!(short.last().copied().unwrap_or(1.0).abs() < 1e-3);
    }

    #[test]
    fn insertion_sound_tracks_descent_and_fades_out() {
        let samples = insertion_pcm(LIMIT);
        assert_eq!(samples.len(), RATE as usize * 41 / 10);
        assert_eq!(samples[0], 0.);
        assert!(samples.last().unwrap().abs() < 0.00001);
        assert!(samples.iter().all(|x| x.is_finite() && x.abs() < 0.65));
        let power = |start: f32| {
            let i = (start * RATE as f32) as usize;
            samples[i..i + RATE as usize / 2]
                .iter()
                .map(|v| v * v)
                .sum::<f32>()
        };
        assert!(power(0.45) > 2. * power(3.));
        assert!(rotor_mix(0.45, 8).1 > rotor_mix(3., 8).1);
        assert_eq!(rotor_mix(4.1, LIMIT).0, 0.);
        assert_eq!(rotor_mix(1., 0).0, 0.);
    }

    #[test]
    fn pedal_bikes_have_rolling_noise_without_the_electric_whine() {
        let mut g = Game {
            bike: true,
            borrowed: Some(life::parking::Bike { row: 9, slot: 0 }),
            ..Default::default()
        };
        assert_eq!(drive_voice(&g, false), DriveVoice::Pedal);
        assert_eq!(drive_voice(&g, true), DriveVoice::Rotor);
        g.borrowed = Some(life::parking::Bike { row: 9, slot: 2 });
        assert_eq!(drive_voice(&g, false), DriveVoice::Electric);
        let hum = |samples: &[f32]| {
            samples
                .iter()
                .enumerate()
                .map(|(i, x)| x * (TAU * 172. * i as f32 / RATE as f32).sin())
                .sum::<f32>()
                .abs()
        };
        let tyres = pedal_loop();
        assert_eq!(tyres.len(), (RATE * 2) as usize);
        assert!(tyres.iter().all(|s| s.abs() < 1.));
        assert!(tyres.iter().any(|s| s.abs() > 0.05));
        assert!(hum(&tyres) * 8. < hum(&motor_loop()));
    }
    #[test]
    fn electric_drive_tracks_load_and_stops_with_the_bike() {
        let mut g = Game {
            bike: true,
            ..Default::default()
        };
        assert_eq!(motor_mix(&g, 0.3).0, 0.);
        g.velocity = pt(0., 6.);
        let coast = motor_mix(&g, 0.3);
        g.suspension.throttle = 1.;
        assert!(motor_mix(&g, 0.3).0 > coast.0);
        g.velocity *= 2.;
        let full = motor_mix(&g, 0.3);
        assert!(full.1 > coast.1);
        let samples = motor_loop();
        assert!(samples.iter().all(|s| (s * full.0).abs() < 0.7));
        assert_eq!(motor_mix(&g, 0.).0, 0.);
        g.map = true;
        assert_eq!(motor_mix(&g, 0.3).0, 0.);
        g.map = false;
        g.scooter = true;
        assert_eq!(motor_mix(&g, 0.3).0, 0.);
    }
    #[cfg(not(any(local_track, nanhu_bgm)))]
    #[test]
    fn public_build_does_not_open_an_audio_device() {
        assert!(Music::new(false).output.is_none());
    }

    #[test]
    fn tyre_audio_is_distinct_bounded_and_decays() {
        let front = tyre_sound(false, 1., 0.57);
        let rear = tyre_sound(true, 1., 0.57);
        assert_ne!(front, rear);
        let quiet = tyre_sound(false, 0.12, 0.57);
        assert!(quiet.iter().all(|s| s.abs() < 0.08));
        for samples in [front, rear] {
            assert_eq!(samples[0], 0.);
            assert!(samples.iter().any(|x| x.abs() > 0.3));
            assert!(samples.iter().all(|x| x.abs() < 1.));
            assert!(samples.iter().rev().take(100).all(|x| x.abs() < 0.005));
        }
    }

    #[test]
    fn soft_start_map_duck_pause_and_mute_survive_resume() {
        let mut mix = Mix::default();
        mix.step(0.016, false, false);
        assert!(mix.gain > 0. && mix.gain < 0.003);
        for _ in 0..90 {
            mix.step(0.016, false, false);
        }
        assert!((mix.gain - 0.08).abs() < 0.0001);
        for _ in 0..90 {
            mix.step(0.016, false, true);
        }
        assert!((mix.gain - 0.04).abs() < 0.0001);
        mix.adjust(2);
        mix.step(0.016, true, false);
        assert_eq!(mix.gain, 0.);
        mix.adjust(0);
        mix.step(0.016, false, false);
        assert_eq!(mix.gain, 0.);
        mix.adjust(0);
        assert_eq!(mix.volume, 10);
        for _ in 0..40 {
            mix.adjust(2);
        }
        assert_eq!(mix.volume, LIMIT);
        for _ in 0..40 {
            mix.adjust(-2);
        }
        assert!(mix.muted);
        mix.adjust(2);
        assert_eq!(mix.volume, 2);
    }

    #[cfg(all(not(target_arch = "wasm32"), local_track))]
    #[test]
    #[ignore = "requires an audio output device and briefly plays the soundtrack"]
    fn output_plays_pauses_and_resumes() {
        use std::{thread::sleep, time::Duration};
        let audio = Output::open(1).expect("no audio output");
        let wait = || sleep(Duration::from_millis(450));
        assert!(audio.play(0.08, 1));
        wait();
        let playing = audio.sink.get_pos();
        assert!(playing > Duration::ZERO);
        audio.play(0., 1);
        wait();
        let at = audio.sink.get_pos();
        wait();
        assert_eq!(audio.sink.get_pos(), at);
        audio.play(0.08, 1);
        wait();
        assert!(audio.sink.get_pos() > at);
    }
    #[cfg(all(not(target_arch = "wasm32"), local_track))]
    #[test]
    fn bundled_song_decodes_and_repeats_after_the_end() {
        use rodio::Source;
        let mut song = rodio::Decoder::new_looped(std::io::Cursor::new(TRACK)).unwrap();
        let rate = usize::from(song.channels()) * song.sample_rate() as usize;
        assert_eq!(rate, 88200);
        let first: Vec<i16> = song.by_ref().take(rate * 2).collect();
        assert!(first.iter().any(|x| x.unsigned_abs() > 100));
        let sample = song.skip(rate * 150).take(rate * 7).collect::<Vec<_>>();
        assert_eq!(sample.len(), rate * 7);
        assert!(
            sample
                .as_chunks::<2>()
                .0
                .iter()
                .enumerate()
                .any(|(i, _)| sample.get(i * 2..i * 2 + first.len()) == Some(&first[..]))
        );
    }
    #[cfg(all(not(target_arch = "wasm32"), nanhu_bgm))]
    #[test]
    fn nanhu_bgm_decodes_cleanly_and_track_switches() {
        use rodio::Source;
        let mut song = rodio::Decoder::new_looped(std::io::Cursor::new(NANHU_TRACK)).unwrap();
        let rate = usize::from(song.channels()) * song.sample_rate() as usize;
        assert_eq!(rate, 88200);
        let first: Vec<i16> = song.by_ref().take(rate * 2).collect();
        assert!(first.iter().any(|x| x.unsigned_abs() > 100));
        let mut m = Music::new(true);
        assert_eq!(m.track(), 0);
        assert_eq!(m.track_name(), "南湖主题曲");
        m.next_track();
        assert_eq!(m.track(), 1);
        assert_eq!(m.track_name(), "经典校歌");
        m.next_track();
        assert_eq!(m.track(), 0);
    }
}
