//! Original, non-musical nature ambience for ordinary sightseeing. No recordings.
use super::RATE;
use crate::{Game, Weather, library};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Rain,
    Leaves,
    Water,
    Bird,
}

impl Kind {
    fn count(self) -> usize {
        match self {
            Self::Rain => 28_800,
            Self::Leaves => 23_040,
            Self::Water => 26_400,
            Self::Bird => 16_800,
        }
    }
    fn seconds(self) -> f32 {
        self.count() as f32 / RATE as f32
    }
}

// Reuse virtual scenery state, not a new campus location or a real-world sound claim.
// This relatively expensive query happens only when the next sound is due.
pub(super) fn context(g: &Game) -> Kind {
    let near_water = g.motion.water > 0.04
        || g.wildlife.water_view(g.p, g.time).is_some_and(|ducks| {
            ducks
                .iter()
                .any(|d| (crate::pt(d.x, d.y) - g.p).length_squared() < 144.)
        });
    select(near_water, g.weather == Weather::Rain, g.wildlife.watching)
}

fn select(water: bool, rain: bool, watching: bool) -> Kind {
    if water {
        Kind::Water
    } else if rain {
        Kind::Rain
    } else if watching {
        Kind::Bird
    } else {
        Kind::Leaves
    }
}

pub(super) fn indoors(g: &Game) -> bool {
    // Existing virtual reading-hall predicate; conservatively quiet inside.
    library::inside(g.p - library::CENTER)
}

fn next(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 16_777_216.
}

pub(super) struct Tracker {
    seed: u32,
    wait: f32,
    level: f32,
    active: f32,
}

impl Default for Tracker {
    fn default() -> Self {
        Self {
            seed: 0x4e41_4e48,
            wait: 0.8,
            level: 0.,
            active: 0.,
        }
    }
}

pub(super) struct Frame {
    pub(super) event: Option<(Kind, u32)>,
    pub(super) gain: f32,
    pub(super) active: bool,
    pub(super) stop: bool,
}

impl Tracker {
    pub(super) fn clear(&mut self) {
        self.wait = 0.8;
        self.level = 0.;
        self.active = 0.;
    }

    pub(super) fn step(
        &mut self,
        dt: f32,
        enabled: bool,
        indoor: bool,
        kind: impl FnOnce() -> Kind,
    ) -> Frame {
        if !enabled {
            let stop = self.active > 0.;
            self.clear();
            return Frame {
                event: None,
                gain: 0.,
                active: false,
                stop,
            };
        }
        // Do not replay missed events after a stalled or suspended frame.
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.15)
        } else {
            0.
        };
        let was_active = self.active > 0.;
        self.active = (self.active - dt).max(0.);
        self.wait = (self.wait - dt).max(0.);
        if indoor {
            self.level = (self.level - 2.5 * dt).max(0.);
            self.wait = 0.8;
            if self.level == 0. {
                self.active = 0.;
            }
        } else {
            self.level = (self.level + 1.6 * dt).min(1.);
        }
        let stop = was_active && self.active == 0.;
        let event = if !indoor && self.active == 0. && self.wait == 0. && self.level >= 0.5 {
            let kind = kind();
            self.active = kind.seconds();
            // One source, with a natural irregular gap. Never catch up or queue.
            let gap = 1.7 + 2.4 * next(&mut self.seed);
            self.wait = self.active + gap;
            Some((kind, self.seed))
        } else {
            None
        };
        Frame {
            event,
            gain: self.level,
            active: self.active > 0.,
            stop,
        }
    }
}

// All waveforms originate here. Filtered random noise and a single irregular
// bird-like call are not a melody, recording, or external sound asset.
// All existing durations are multiples of 12 samples. The original
// envelope is exactly one through these interior indices; only compute
// the edge arithmetic where it can change a sample.
fn edge_envelope(i: usize, count: usize, u: f32) -> f32 {
    let edge = count / 12;
    if i >= edge && i < count - edge {
        1.
    } else {
        (u * 12.).min((1. - u) * 12.).clamp(0., 1.)
    }
}

pub(super) fn samples(kind: Kind, mut seed: u32) -> Vec<f32> {
    let count = kind.count();
    let mut out = Vec::with_capacity(count);
    let mut low = 0.;
    let mut slower = 0.;
    let mut pulse = 0_f32;
    let mut phase = 0.;
    let speed = 0.85 + next(&mut seed) * 0.3;
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        let u = i as f32 / (count - 1) as f32;
        let noise = next(&mut seed) * 2. - 1.;
        // These filters have no downstream consumer for the omitted context.
        // The random stream is unchanged.
        if kind != Kind::Bird {
            low += (noise - low) * 0.12;
        }
        if matches!(kind, Kind::Leaves | Kind::Water) {
            slower += (low - slower) * 0.025;
        }
        let signal = match kind {
            Kind::Rain => {
                // Soft irregular droplets over diffuse fine rainfall.
                pulse *= 0.981;
                if next(&mut seed) < 0.0018 {
                    pulse += 0.07;
                }
                (noise - low) * (0.019 + pulse.min(0.07)) + low * 0.012
            }
            Kind::Leaves => {
                let gust = (0.45 + 0.55 * (t * 8.9 * speed).sin().abs()).powi(2);
                (noise - low) * (0.018 * gust) + (low - slower) * 0.07 * gust
            }
            Kind::Water => {
                let swell = (0.5 + 0.5 * (t * 8.2 * speed).sin()).powi(3);
                (low - slower) * (0.12 * swell) + (noise - low) * (0.014 * swell)
            }
            Kind::Bird => {
                // One irregular call and a shorter answer, no rhythmic tune.
                let call = |start: f32, end: f32| {
                    let x = ((u - start) / (end - start)).clamp(0., 1.);
                    (std::f32::consts::PI * x).sin().max(0.).powi(2)
                };
                let shape = call(0.08, 0.39).max(call(0.56, 0.73) * 0.67);
                let hz = (1800. + 540. * (u * 13.7).sin() + 120. * noise) * speed;
                phase += std::f32::consts::TAU * hz / RATE as f32;
                (phase.sin() * 0.035 + (phase * 2.07).sin() * 0.009 + noise * 0.005) * shape
            }
        };
        let envelope = edge_envelope(i, count, u);
        out.push((signal * envelope).clamp(-0.09, 0.09));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_samples(kind: Kind, mut seed: u32) -> Vec<f32> {
        let count = kind.count();
        let mut out = Vec::with_capacity(count);
        let mut low = 0.;
        let mut slower = 0.;
        let mut pulse = 0_f32;
        let mut phase = 0.;
        let speed = 0.85 + next(&mut seed) * 0.3;
        for i in 0..count {
            let t = i as f32 / RATE as f32;
            let u = i as f32 / (count - 1) as f32;
            let noise = next(&mut seed) * 2. - 1.;
            low += (noise - low) * 0.12;
            slower += (low - slower) * 0.025;
            let signal = match kind {
                Kind::Rain => {
                    // Soft irregular droplets over diffuse fine rainfall.
                    pulse *= 0.981;
                    if next(&mut seed) < 0.0018 {
                        pulse += 0.07;
                    }
                    (noise - low) * (0.019 + pulse.min(0.07)) + low * 0.012
                }
                Kind::Leaves => {
                    let gust = (0.45 + 0.55 * (t * 8.9 * speed).sin().abs()).powi(2);
                    (noise - low) * (0.018 * gust) + (low - slower) * 0.07 * gust
                }
                Kind::Water => {
                    let swell = (0.5 + 0.5 * (t * 8.2 * speed).sin()).powi(3);
                    (low - slower) * (0.12 * swell) + (noise - low) * (0.014 * swell)
                }
                Kind::Bird => {
                    // One irregular call and a shorter answer, no rhythmic tune.
                    let call = |start: f32, end: f32| {
                        let x = ((u - start) / (end - start)).clamp(0., 1.);
                        (std::f32::consts::PI * x).sin().max(0.).powi(2)
                    };
                    let shape = call(0.08, 0.39).max(call(0.56, 0.73) * 0.67);
                    let hz = (1800. + 540. * (u * 13.7).sin() + 120. * noise) * speed;
                    phase += std::f32::consts::TAU * hz / RATE as f32;
                    (phase.sin() * 0.035 + (phase * 2.07).sin() * 0.009 + noise * 0.005) * shape
                }
            };
            let envelope = (u * 12.).min((1. - u) * 12.).clamp(0., 1.);
            out.push((signal * envelope).clamp(-0.09, 0.09));
        }
        out
    }

    #[test]
    fn ambient_fast_interior_and_context_filters_preserve_every_sample() {
        for kind in [Kind::Rain, Kind::Leaves, Kind::Water, Kind::Bird] {
            let count = kind.count();
            assert_eq!(count % 12, 0);
            let mut plateau = 0;
            for i in 0..count {
                let u = i as f32 / (count - 1) as f32;
                let prev = (u * 12.).min((1. - u) * 12.).clamp(0., 1.);
                assert_eq!(edge_envelope(i, count, u).to_bits(), prev.to_bits());
                if i >= count / 12 && i < count - count / 12 {
                    plateau += 1;
                }
            }
            assert_eq!(plateau, count * 5 / 6);
            for seed in [0, 317, 318, u32::MAX] {
                let expected = old_samples(kind, seed);
                let actual = samples(kind, seed);
                assert_eq!(expected.len(), actual.len());
                assert!(
                    actual
                        .iter()
                        .zip(&expected)
                        .all(|(a, b)| a.to_bits() == b.to_bits())
                );
            }
        }
    }

    fn valid_waveform(kind: Kind) {
        let a = samples(kind, 317);
        assert_eq!(a.len(), kind.count());
        assert_eq!((a[0], a[a.len() - 1]), (0., 0.));
        assert!(a.iter().all(|x| x.is_finite() && x.abs() <= 0.09));
        assert!(a.iter().any(|x| x.abs() > 0.002));
        assert_eq!(a, samples(kind, 317));
        assert_ne!(a, samples(kind, 318));
    }

    #[test]
    fn fine_rain_is_bounded_and_uses_weather_context() {
        assert_eq!(select(false, true, false), Kind::Rain);
        valid_waveform(Kind::Rain);
    }

    #[test]
    fn leaves_are_bounded_and_use_clear_outdoor_context() {
        assert_eq!(select(false, false, false), Kind::Leaves);
        valid_waveform(Kind::Leaves);
    }

    #[test]
    fn water_laps_are_bounded_and_prioritize_water_context() {
        assert_eq!(select(true, true, false), Kind::Water);
        valid_waveform(Kind::Water);
    }

    #[test]
    fn bird_call_is_bounded_and_uses_watching_context() {
        assert_eq!(select(false, false, true), Kind::Bird);
        valid_waveform(Kind::Bird);
    }

    fn start(t: &mut Tracker, kind: Kind) -> Frame {
        for _ in 0..20 {
            let f = t.step(0.1, true, false, || kind);
            if f.event.is_some() {
                return f;
            }
        }
        panic!("no fresh cue");
    }

    #[test]
    fn ambient_has_one_active_source_and_never_replays_stalls() {
        let mut t = Tracker::default();
        let f = start(&mut t, Kind::Rain);
        assert_eq!(f.event.map(|x| x.0), Some(Kind::Rain));
        assert!(f.active);
        for _ in 0..5 {
            assert!(
                t.step(60., true, false, || panic!("overlap or backlog"))
                    .event
                    .is_none()
            );
        }
        let n = t.step(1., false, false, || panic!("paused"));
        assert!(n.stop && !n.active && n.event.is_none());
        assert!(
            t.step(60., true, false, || panic!("replayed"))
                .event
                .is_none()
        );
    }

    #[test]
    fn indoor_fade_releases_and_reentry_waits_for_fresh_event() {
        let mut t = Tracker::default();
        let first = start(&mut t, Kind::Leaves);
        assert!(first.active);
        let fade = t.step(0.1, true, true, || panic!("indoors"));
        assert!(fade.gain < first.gain && fade.gain > 0. && fade.active);
        let mut stopped = false;
        for _ in 0..10 {
            let f = t.step(0.1, true, true, || panic!("indoors"));
            stopped |= f.stop;
        }
        assert!(stopped);
        let still = t.step(0.1, true, true, || panic!("indoors"));
        assert_eq!(still.gain, 0.);
        let re = t.step(0.1, true, false, || panic!("reentry replay"));
        assert!(re.gain > 0. && re.gain < 1. && !re.active);
        assert_eq!(
            start(&mut t, Kind::Bird).event.map(|x| x.0),
            Some(Kind::Bird)
        );
    }
}
