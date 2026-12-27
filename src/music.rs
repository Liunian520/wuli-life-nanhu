//! One soundtrack per application, independent of fast travel or restarting a round.
use super::*;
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
    motor: Option<rodio::Sink>,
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
            motor: rodio::Sink::try_new(&handle).ok(),
            handle,
            sink,
            active_track: track % TRACK_COUNT,
            _stream: stream,
        })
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
    fn drive(&mut self, gain: f32, speed: f32) {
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
            sink.append(rodio::buffer::SamplesBuffer::new(1, RATE, motor_loop()).repeat_infinite());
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
struct Output(Vec<f32>);
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_music(gain: f32, enabled: i32, track: i32) -> i32;
    fn nanhu_thump(data: *const f32, count: usize, rate: u32);
    fn nanhu_motor(data: *const f32, count: usize, rate: u32, gain: f32, speed: f32);
}
#[cfg(target_arch = "wasm32")]
impl Output {
    fn open(_track: u8) -> Option<Self> {
        Some(Self(Vec::new()))
    }
    fn switch_track(&mut self, _track: u8, _gain: f32) {}
    fn drive(&mut self, gain: f32, speed: f32) {
        if self.0.is_empty() {
            if gain <= 0. {
                return;
            }
            self.0 = motor_loop();
        }
        // The browser copies the PCM only when starting a new loop.
        unsafe { nanhu_motor(self.0.as_ptr(), self.0.len(), RATE, gain, speed) }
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
fn motor_loop() -> Vec<f32> {
    // Low-pass road noise and a quieter electric hum. Whole cycles in two
    // seconds, with the noise filter primed across the loop boundary.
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
        let phase = 172. * t + 0.21 * (6.5 * t).sin();
        *x = filter(*x) + 0.068 * phase.sin() + 0.018 * (3. * phase).sin();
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

pub struct Music {
    mix: Mix,
    track: u8,
    output: Option<Output>,
    tried_output: bool,
    available: bool,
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
    pub fn update(&mut self, g: &mut Game, paused: bool) {
        if !self.tried_output && (g.bike || g.firearms_mode() || g.pursuit.is_some()) {
            self.tried_output = true;
            self.output = Output::open(self.track);
        }
        let old = self.mix.gain;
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
        let laugh = std::mem::take(&mut g.raid.laugh_audio);
        let muffled = g.raid.laugh_muffled;
        let hits = std::mem::take(&mut g.suspension.thumps);
        let has_track = cfg!(any(local_track, nanhu_bgm));
        if let Some(output) = &mut self.output {
            let (gain, speed) = motor_mix(g, self.mix.gain);
            output.drive(gain, speed);
            if has_track
                && (self.mix.gain != old
                    || key.is_some()
                    || switched
                    || cfg!(target_arch = "wasm32"))
            {
                self.available = output.play(self.mix.gain, self.track);
            }
            if self.mix.gain > 0. && !g.map {
                let gain = (self.mix.gain * 3.).min(0.54);
                if let Some(kind) = shot {
                    output.thump(gun_sound(kind, gain));
                }
                if let Some(surface) = surface {
                    output.thump(impact_sound(surface, gain));
                }
            }
            if impact > 0. && self.mix.gain > 0. {
                output.thump(tower_sound(impact * self.mix.gain));
            }
            if hit_sfx > 0 && self.mix.gain > 0. && !g.map {
                output.thump(combat_tick_sound(hit_sfx, (self.mix.gain * 2.4).min(0.85)));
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
