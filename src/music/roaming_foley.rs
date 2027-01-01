//! Original, non-musical cues for ordinary campus roaming. No recordings or I/O.
use super::RATE;
use crate::{Game, PlayMode, Vec2, VehicleKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cue {
    DoorOpen,
    DoorClose,
    BookBorrow,
    BookReturn,
    StandUp,
    StandDown,
    ScooterOn,
    ScooterOff,
    WaterIn,
    WaterOut,
}

#[derive(Clone, Copy)]
struct Snapshot {
    mode: PlayMode,
    time: f32,
    pos: Vec2,
    door: bool,
    book: bool,
    library_actionable: bool,
    ride: Option<VehicleKind>,
    action: Option<(VehicleKind, bool)>,
    pedal: bool,
    water: f32,
    water_eligible: bool,
}

pub(super) fn roaming(g: &Game) -> bool {
    matches!(g.mode, PlayMode::Sightseeing | PlayMode::Daily)
        && !g.bird
        && !g.trial
        && g.pursuit.is_none()
        && !g.event_active()
}

impl Snapshot {
    fn from_game(g: &Game) -> Self {
        let ride = g.current_vehicle();
        let action = g.vehicle_action.map(|a| (a.kind, a.entering));
        Self {
            mode: g.mode,
            time: g.time,
            pos: g.p,
            door: g.library.open,
            book: g.library.checked_out,
            library_actionable: g.library_hint().is_some(),
            ride,
            action,
            pedal: g.borrowed.is_some_and(|bike| bike.pedal()),
            water: g.motion.water,
            water_eligible: ride.is_none() && action.is_none() && !g.motion.climbing(),
        }
    }
}

#[derive(Default)]
pub(super) struct Tracker {
    prev: Option<Snapshot>,
    wet: bool,
}

impl Tracker {
    // At most one edge per category. No growing queue, so a muted or suspended
    // edge cannot survive a frame and replay on resume.
    pub(super) fn observe(&mut self, g: &Game, audible: bool) -> [Option<Cue>; 5] {
        self.step(
            roaming(g).then(|| Snapshot::from_game(g)),
            audible && !g.map,
        )
    }

    fn step(&mut self, state: Option<Snapshot>, audible: bool) -> [Option<Cue>; 5] {
        let Some(now) = state else {
            self.prev = None;
            self.wet = false;
            return [None; 5];
        };
        let old_wet = self.wet;
        let threshold = if old_wet { 0.075 } else { 0.20 };
        self.wet = now.water_eligible && now.water >= threshold;
        let Some(old) = self.prev.replace(now) else {
            return [None; 5];
        };
        // World reload/fast travel/mode transitions establish a new baseline.
        if old.mode != now.mode || now.time < old.time || now.pos.distance_squared(old.pos) > 25. {
            self.wet = now.water_eligible && now.water >= 0.20;
            return [None; 5];
        }
        if !audible {
            return [None; 5];
        }
        let door = (now.library_actionable && old.door != now.door).then_some(if now.door {
            Cue::DoorOpen
        } else {
            Cue::DoorClose
        });
        let book = (now.library_actionable && old.book != now.book).then_some(if now.book {
            Cue::BookBorrow
        } else {
            Cue::BookReturn
        });
        // Do not ring on a blocked request, spawn/reset or interrupted mount.
        // A completed animation must change the committed vehicle state.
        // The stand cue belongs to the ordinary pedal rental, not a motorbike.
        let mut stand = None;
        let mut scooter = None;
        match old.action {
            Some((VehicleKind::Bike, true))
                if old.ride != Some(VehicleKind::Bike)
                    && now.ride == Some(VehicleKind::Bike)
                    && now.pedal =>
            {
                stand = Some(Cue::StandUp)
            }
            Some((VehicleKind::Bike, false))
                if old.ride == Some(VehicleKind::Bike)
                    && now.ride != Some(VehicleKind::Bike)
                    && old.pedal =>
            {
                stand = Some(Cue::StandDown)
            }
            Some((VehicleKind::Scooter, true))
                if old.ride != Some(VehicleKind::Scooter)
                    && now.ride == Some(VehicleKind::Scooter) =>
            {
                scooter = Some(Cue::ScooterOn)
            }
            Some((VehicleKind::Scooter, false))
                if old.ride == Some(VehicleKind::Scooter)
                    && now.ride != Some(VehicleKind::Scooter) =>
            {
                scooter = Some(Cue::ScooterOff)
            }
            _ => {}
        }
        let water = (old.water_eligible && now.water_eligible && old_wet != self.wet).then_some(
            if self.wet {
                Cue::WaterIn
            } else {
                Cue::WaterOut
            },
        );
        [door, book, stand, scooter, water]
    }
}

fn build_template(cue: Cue) -> Vec<[f32; 2]> {
    // Each cue is an independent, deterministic filtered noise gesture.
    // Parameters describe envelopes, not notes or pre-existing recordings.
    let (ms, mut seed, body, click, second, width) = match cue {
        Cue::DoorOpen => (300, 0xafd1_82c3_u32, 0.75, 0.25, 0.85, 0.18),
        Cue::DoorClose => (300, 0x1ba5_6bd7, 0.62, 0.38, 0.90, 0.12),
        Cue::BookBorrow => (120, 0x1932_b4c5, 0.50, 0.50, 0.65, 0.22),
        Cue::BookReturn => (150, 0xa98d_9f32, 0.72, 0.28, 0.25, 0.20),
        Cue::StandUp => (100, 0xc28a_ab14, 0.26, 0.74, 0.28, 0.15),
        Cue::StandDown => (125, 0x7d31_a9c8, 0.37, 0.63, 0.67, 0.14),
        Cue::ScooterOn => (135, 0x3c6e_f35f, 0.75, 0.25, 0.66, 0.24),
        Cue::ScooterOff => (155, 0x59cb_831e, 0.67, 0.33, 0.30, 0.22),
        Cue::WaterIn => (250, 0x98b5_be91, 0.42, 0.58, 0.28, 0.38),
        Cue::WaterOut => (180, 0x412e_7c6f, 0.62, 0.38, 0.52, 0.32),
    };
    let count = RATE as usize * ms / 1000;
    let (mut low, mut fast) = (0., 0.);
    (0..count)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let white = seed as i32 as f32 / i32::MAX as f32;
            low += (white - low) * 0.13;
            fast += (white - fast) * 0.68;
            let t = i as f32 / (count - 1) as f32;
            let pulse = |center: f32, w: f32| (1. - (t - center).abs() / w).max(0.).powi(2);
            let envelope = (t * 28.).min(1.) * ((1. - t) * 14.).min(1.);
            let slide = if matches!(cue, Cue::DoorOpen | Cue::DoorClose) {
                0.70 * (1. - (t - 0.43).abs()).max(0.)
            } else {
                0.45 * pulse(0.36, 0.52)
            };
            let texture = low * body * (slide + 0.45 * pulse(second, width))
                + (fast - low) * click * (0.65 * pulse(0.15, 0.19) + pulse(second, width));
            [texture, envelope]
        })
        .collect()
}

// A bounded independent template per original ordinary cue. Preserve the
// dynamic multiplication order and literal zero endpoints of the old cue.
fn template(cue: Cue) -> &'static [[f32; 2]] {
    static CACHE: [std::sync::OnceLock<Vec<[f32; 2]>>; 10] =
        [const { std::sync::OnceLock::new() }; 10];
    CACHE[cue as usize].get_or_init(|| build_template(cue))
}

pub(super) fn samples(cue: Cue, gain: f32) -> Vec<f32> {
    let gain = gain.clamp(0., 0.54) * 0.42;
    let values = template(cue);
    values
        .iter()
        .enumerate()
        .map(|(i, &[texture, envelope])| {
            if i == 0 || i + 1 == values.len() {
                0.
            } else {
                (texture * gain * envelope).clamp(-0.22, 0.22)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_samples(cue: Cue, gain: f32) -> Vec<f32> {
        // Each cue is an independent, deterministic filtered noise gesture.
        // Parameters describe envelopes, not notes or pre-existing recordings.
        let (ms, mut seed, body, click, second, width) = match cue {
            Cue::DoorOpen => (300, 0xafd1_82c3_u32, 0.75, 0.25, 0.85, 0.18),
            Cue::DoorClose => (300, 0x1ba5_6bd7, 0.62, 0.38, 0.90, 0.12),
            Cue::BookBorrow => (120, 0x1932_b4c5, 0.50, 0.50, 0.65, 0.22),
            Cue::BookReturn => (150, 0xa98d_9f32, 0.72, 0.28, 0.25, 0.20),
            Cue::StandUp => (100, 0xc28a_ab14, 0.26, 0.74, 0.28, 0.15),
            Cue::StandDown => (125, 0x7d31_a9c8, 0.37, 0.63, 0.67, 0.14),
            Cue::ScooterOn => (135, 0x3c6e_f35f, 0.75, 0.25, 0.66, 0.24),
            Cue::ScooterOff => (155, 0x59cb_831e, 0.67, 0.33, 0.30, 0.22),
            Cue::WaterIn => (250, 0x98b5_be91, 0.42, 0.58, 0.28, 0.38),
            Cue::WaterOut => (180, 0x412e_7c6f, 0.62, 0.38, 0.52, 0.32),
        };
        let count = RATE as usize * ms / 1000;
        let gain = gain.clamp(0., 0.54) * 0.42;
        let (mut low, mut fast) = (0., 0.);
        (0..count)
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let white = seed as i32 as f32 / i32::MAX as f32;
                low += (white - low) * 0.13;
                fast += (white - fast) * 0.68;
                let t = i as f32 / (count - 1) as f32;
                let pulse = |center: f32, w: f32| (1. - (t - center).abs() / w).max(0.).powi(2);
                let envelope = (t * 28.).min(1.) * ((1. - t) * 14.).min(1.);
                let slide = if matches!(cue, Cue::DoorOpen | Cue::DoorClose) {
                    0.70 * (1. - (t - 0.43).abs()).max(0.)
                } else {
                    0.45 * pulse(0.36, 0.52)
                };
                let texture = low * body * (slide + 0.45 * pulse(second, width))
                    + (fast - low) * click * (0.65 * pulse(0.15, 0.19) + pulse(second, width));
                if i == 0 || i + 1 == count {
                    0.
                } else {
                    (texture * gain * envelope).clamp(-0.22, 0.22)
                }
            })
            .collect()
    }

    #[test]
    fn ten_roaming_templates_reuse_exact_pcm_without_storing_gain() {
        let mut count = 0;
        for cue in [
            Cue::DoorOpen,
            Cue::DoorClose,
            Cue::BookBorrow,
            Cue::BookReturn,
            Cue::StandUp,
            Cue::StandDown,
            Cue::ScooterOn,
            Cue::ScooterOff,
            Cue::WaterIn,
            Cue::WaterOut,
        ] {
            let a = template(cue);
            assert!(std::ptr::eq(a, template(cue)));
            count += a.len();
            for gain in [-1., -0., 0., 0.001, 0.12, 0.36, 0.54, 2., f32::INFINITY] {
                let expected = old_samples(cue, gain);
                let actual = samples(cue, gain);
                assert_eq!(expected.len(), actual.len());
                assert!(
                    actual
                        .iter()
                        .zip(&expected)
                        .all(|(a, b)| a.to_bits() == b.to_bits())
                );
            }
        }
        assert_eq!(count * std::mem::size_of::<[f32; 2]>(), 348_480);
    }

    fn snap() -> Snapshot {
        Snapshot {
            mode: PlayMode::Sightseeing,
            time: 1.,
            pos: Vec2::ZERO,
            door: false,
            book: false,
            library_actionable: true,
            ride: None,
            action: None,
            pedal: false,
            water: 0.,
            water_eligible: true,
        }
    }
    fn events(tracker: &mut Tracker, state: Snapshot, audible: bool) -> Vec<Cue> {
        tracker
            .step(Some(state), audible)
            .into_iter()
            .flatten()
            .collect()
    }

    #[test]
    fn library_edges_only_sound_after_real_state_changes() {
        let mut t = Tracker::default();
        let mut s = snap();
        assert!(events(&mut t, s, true).is_empty());
        s.door = true;
        assert_eq!(events(&mut t, s, true), [Cue::DoorOpen]);
        assert!(events(&mut t, s, true).is_empty());
        s.door = false;
        assert_eq!(events(&mut t, s, true), [Cue::DoorClose]);
        s.book = true;
        assert_eq!(events(&mut t, s, true), [Cue::BookBorrow]);
        s.book = false;
        assert_eq!(events(&mut t, s, true), [Cue::BookReturn]);
        s.library_actionable = false;
        s.door = true;
        s.book = true;
        assert!(events(&mut t, s, true).is_empty());
    }

    #[test]
    fn bike_stand_requires_pedal_rental_and_completed_mount() {
        let mut t = Tracker::default();
        let mut s = snap();
        events(&mut t, s, true);
        s.action = Some((VehicleKind::Bike, true));
        s.pedal = true;
        assert!(events(&mut t, s, true).is_empty());
        s.ride = Some(VehicleKind::Bike);
        s.action = None;
        assert_eq!(events(&mut t, s, true), [Cue::StandUp]);
        s.action = Some((VehicleKind::Bike, false));
        events(&mut t, s, true);
        s.action = None;
        s.ride = None;
        s.pedal = false;
        assert_eq!(events(&mut t, s, true), [Cue::StandDown]);
        s.action = Some((VehicleKind::Bike, true));
        events(&mut t, s, true);
        s.action = None;
        s.ride = Some(VehicleKind::Bike);
        assert!(events(&mut t, s, true).is_empty());
    }

    #[test]
    fn scooter_cues_follow_actual_completed_game_animation() {
        let mut g = Game {
            mode: PlayMode::Sightseeing,
            ..Game::default()
        };
        let mut t = Tracker::default();
        assert!(t.observe(&g, true).iter().all(Option::is_none));
        g.begin_vehicle_action(VehicleKind::Scooter, true);
        assert!(t.observe(&g, true).iter().all(Option::is_none));
        g.step_vehicle_action(1.);
        assert_eq!(
            t.observe(&g, true)
                .into_iter()
                .flatten()
                .collect::<Vec<_>>(),
            [Cue::ScooterOn]
        );
        assert!(t.observe(&g, true).iter().all(Option::is_none));
        g.begin_vehicle_action(VehicleKind::Scooter, false);
        t.observe(&g, true);
        g.step_vehicle_action(1.);
        assert_eq!(
            t.observe(&g, true)
                .into_iter()
                .flatten()
                .collect::<Vec<_>>(),
            [Cue::ScooterOff]
        );
    }

    #[test]
    fn water_uses_hysteresis_and_ignores_vehicle_and_jump_relocation() {
        let mut t = Tracker::default();
        let mut s = snap();
        events(&mut t, s, true);
        s.water = 0.19;
        assert!(events(&mut t, s, true).is_empty());
        s.water = 0.21;
        assert_eq!(events(&mut t, s, true), [Cue::WaterIn]);
        s.water = 0.10;
        assert!(events(&mut t, s, true).is_empty());
        s.water = 0.07;
        assert_eq!(events(&mut t, s, true), [Cue::WaterOut]);
        s.water = 0.8;
        s.water_eligible = false;
        assert!(events(&mut t, s, true).is_empty());
        s.water_eligible = true;
        s.pos = Vec2::X * 25.;
        assert!(events(&mut t, s, true).is_empty());
        assert!(events(&mut t, s, true).is_empty());
    }

    #[test]
    fn muted_paused_map_and_mode_changes_do_not_queue_cues() {
        let mut t = Tracker::default();
        let mut s = snap();
        events(&mut t, s, true);
        s.door = true;
        s.book = true;
        s.water = 0.8;
        assert!(events(&mut t, s, false).is_empty());
        assert!(events(&mut t, s, true).is_empty());
        s.time = 0.;
        s.water = 0.;
        s.door = false;
        s.book = false;
        assert!(events(&mut t, s, true).is_empty());
        t.step(None, true);
        s.door = true;
        assert!(events(&mut t, s, true).is_empty());
        s.mode = PlayMode::Daily;
        s.book = true;
        assert!(events(&mut t, s, true).is_empty());
        let mut g = Game {
            mode: PlayMode::Invasion,
            ..Game::default()
        };
        assert!(t.observe(&g, true).iter().all(Option::is_none));
        g.mode = PlayMode::Sightseeing;
        g.map = true;
        assert!(t.observe(&g, true).iter().all(Option::is_none));
    }

    #[test]
    fn all_cues_are_original_short_bounded_deterministic_silent_when_muted() {
        let cues = [
            Cue::DoorOpen,
            Cue::DoorClose,
            Cue::BookBorrow,
            Cue::BookReturn,
            Cue::StandUp,
            Cue::StandDown,
            Cue::ScooterOn,
            Cue::ScooterOff,
            Cue::WaterIn,
            Cue::WaterOut,
        ];
        for cue in cues {
            let pcm = samples(cue, 0.54);
            assert!((2400..=7200).contains(&pcm.len()));
            assert_eq!(pcm.first(), Some(&0.));
            assert_eq!(pcm.last(), Some(&0.));
            assert!(pcm.iter().all(|x| x.is_finite() && x.abs() <= 0.22));
            assert!(pcm.iter().any(|x| x.abs() > 0.003));
            assert_eq!(pcm, samples(cue, 0.54));
            assert!(samples(cue, 0.).iter().all(|&x| x == 0.));
        }
        assert_ne!(samples(Cue::DoorOpen, 0.54), samples(Cue::DoorClose, 0.54));
    }
}
