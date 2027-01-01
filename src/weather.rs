//! Time and precipitation are independent of gameplay RNG and saved preferences.
use super::Game;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Weather {
    #[default]
    Clear,
    Overcast,
    Rain,
}

impl Weather {
    pub(crate) const ALL: [Self; 3] = [Self::Clear, Self::Overcast, Self::Rain];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Clear => "晴天",
            Self::Overcast => "阴天",
            Self::Rain => "雨天",
        }
    }
}

// Only the remaining counts and previous automatic draws are cached. A storage
// failure must not disable in-session rotation, or affect preferences/records.
#[cfg(not(target_arch = "wasm32"))]
mod history {
    use crate::persistence::data_path;
    const FILE: &str = "sky-v1.txt";

    pub(super) fn load() -> u32 {
        data_path(FILE)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0)
    }

    pub(super) fn save(value: u32) {
        let Some(path) = data_path(FILE) else { return };
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let _ = std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| std::fs::write(&tmp, value.to_string()))
            .and_then(|_| std::fs::rename(tmp, path));
    }
}

#[cfg(target_arch = "wasm32")]
mod history {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        safe fn nanhu_sky_history(value: i32) -> u32;
    }
    pub(super) fn load() -> u32 {
        nanhu_sky_history(-1)
    }
    pub(super) fn save(value: u32) {
        nanhu_sky_history(value as i32);
    }
}

// Keep the established survey IDs. Only manual selection includes sunset.
pub(crate) const HOURS: [u8; 4] = [2, 3, 1, 0];
const SKY_COUNTS: [u8; 3] = [3, 3, 4]; // Clear, overcast, rain
const DAY_COUNTS: [u8; 3] = [1, 1, 1];
const FRONT_SECONDS: f64 = 240.;
const FADE_SECONDS: f64 = 8.;

// Weighted sampling without replacement. If one choice fills every other
// remaining slot it must come next, otherwise the final two could be identical.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bag {
    left: [u8; 3],
    last: usize,
}

impl Bag {
    const EMPTY: Self = Self {
        left: [0; 3],
        last: 3,
    };

    fn draw(&mut self, counts: [u8; 3], rng: &mut crate::light::Seed) -> usize {
        if self.left == [0; 3] {
            self.left = counts;
        }
        let total: u8 = self.left.iter().sum();
        let mut weights = self.left;
        if let Some(last) = weights.get_mut(self.last) {
            *last = 0;
        }
        let next = weights
            .iter()
            .position(|&n| 2 * n > total)
            .unwrap_or_else(|| {
                let mut ticket = (rng.unit() * f32::from(weights.iter().sum::<u8>())) as u8;
                for (i, weight) in weights.into_iter().enumerate() {
                    if ticket < weight {
                        return i;
                    }
                    ticket -= weight;
                }
                unreachable!("a valid bag always has a choice")
            });
        self.left[next] -= 1;
        self.last = next;
        next
    }

    fn pack(self) -> u32 {
        self.left
            .iter()
            .fold(self.last as u32, |bits, &n| (bits << 3) | u32::from(n))
    }

    fn unpack(bits: u32, counts: [u8; 3]) -> Option<Self> {
        let last = (bits >> 9) as usize;
        let left = [6, 3, 0].map(|s| ((bits >> s) & 7) as u8);
        let total: u8 = left.iter().sum();
        if last >= 3
            || left[last] >= counts[last]
            || left
                .iter()
                .enumerate()
                .any(|(i, &n)| n > counts[i] || 2 * n > total + u8::from(i != last))
        {
            return None;
        }
        Some(Self { left, last })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Cycle {
    skies: Bag,
    hours: Bag,
    seed: u32,
    seconds: f64,
    second_front: bool,
    fading_in: bool,
    auto_weather: bool,
    auto_hour: bool,
    pending_save: bool,
}

impl Cycle {
    fn new(seed: u32, history: u32) -> Self {
        let history = history
            .checked_sub(1)
            .filter(|&v| v < (1 << 22))
            .unwrap_or(u32::MAX);
        let mut cycle = Self {
            skies: Bag::unpack(history & 2047, SKY_COUNTS).unwrap_or(Bag::EMPTY),
            hours: Bag::unpack(history >> 11, DAY_COUNTS).unwrap_or(Bag::EMPTY),
            seed,
            seconds: 0.,
            second_front: false,
            fading_in: false,
            auto_weather: true,
            auto_hour: true,
            pending_save: true,
        };
        cycle.draw(true);
        cycle
    }

    fn history(self) -> u32 {
        1 + (self.skies.pack() | (self.hours.pack() << 11))
    }

    fn draw(&mut self, entry: bool) {
        let mut rng = crate::light::Seed(self.seed);
        if self.auto_weather {
            self.skies.draw(SKY_COUNTS, &mut rng);
        }
        if self.auto_hour && (entry || self.second_front) {
            self.hours.draw(DAY_COUNTS, &mut rng);
        }
        self.seed = rng.0;
        self.second_front = !entry && !self.second_front;
        self.fading_in = !entry && self.auto_weather;
        self.seconds = 0.;
    }

    fn tick(&mut self, dt: f32) -> bool {
        self.seconds += f64::from(dt);
        if self.seconds < FRONT_SECONDS {
            return false;
        }
        self.draw(false);
        true
    }

    // At the switch both sides are cloudy. Only one roof/shadow projection
    // is needed at any time, including during a clear-to-rain transition.
    fn intensity(self) -> f32 {
        if !self.auto_weather {
            return 1.;
        }
        let mut remaining = FRONT_SECONDS - self.seconds;
        if self.fading_in {
            remaining = remaining.min(self.seconds);
        }
        let x = (remaining / FADE_SECONDS).clamp(0., 1.) as f32;
        x * x * (3. - 2. * x)
    }
}

pub(crate) fn startup(scripted: bool) -> (u8, Weather, Option<Cycle>) {
    if scripted {
        return (0, Weather::Clear, None);
    }
    let bits = macroquad::miniquad::date::now().to_bits();
    let mut seed = (bits ^ (bits >> 32)) as u32;
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb352d);
    seed ^= seed >> 15;
    seed = seed.wrapping_mul(0x846ca68b);
    let sky = Cycle::new(seed ^ (seed >> 16), history::load());
    (
        HOURS[sky.hours.last],
        Weather::ALL[sky.skies.last],
        Some(sky),
    )
}

impl Game {
    fn apply_cycle(&mut self, cycle: Cycle) {
        if cycle.auto_weather {
            self.weather = Weather::ALL[cycle.skies.last];
        }
        if cycle.auto_hour {
            self.atmosphere = HOURS[cycle.hours.last];
        }
    }

    pub(crate) fn advance_sky(&mut self, dt: f32, entry: bool) {
        let Some(sky) = &mut self.sky_cycle else {
            return;
        };
        if !sky.auto_weather && !sky.auto_hour {
            return;
        }
        if entry {
            // Returning to the title prepares a new sky, but quitting there
            // must not consume a draw the player never saw.
            sky.draw(true);
            sky.pending_save = true;
        } else {
            let changed = sky.tick(dt);
            if !changed && !sky.pending_save {
                return;
            }
            if !cfg!(test) {
                history::save(sky.history());
            }
            sky.pending_save = false;
        }
        let sky = *sky;
        self.apply_cycle(sky);
    }

    pub(crate) fn weather_level(&self) -> f32 {
        let strength = self.sky_cycle.map_or(1., Cycle::intensity);
        match self.weather {
            Weather::Clear => 1. - strength,
            Weather::Overcast => 1.,
            // Stay on the rain side of the shader's roof-map selector.
            Weather::Rain => 1. + strength.max(0.001),
        }
    }

    pub(crate) fn automatic(&self, weather: bool) -> bool {
        self.sky_cycle
            .is_some_and(|s| if weather { s.auto_weather } else { s.auto_hour })
    }

    pub(crate) fn restore_sky(&mut self) {
        if let Some(sky) = &mut self.sky_cycle {
            sky.auto_weather = true;
            sky.auto_hour = true;
            let sky = *sky;
            self.apply_cycle(sky);
        }
    }

    // Settings include an automatic slot. Hotkeys continue to cycle only
    // through actual weather/hour choices so the existing shortcuts still work.
    pub(crate) fn select_sky(&mut self, weather: bool, reverse: bool) {
        let Some(sky) = &mut self.sky_cycle else {
            self.change_sky(weather, reverse);
            return;
        };
        let first = if reverse { 2 } else { 0 };
        if weather && sky.auto_weather {
            sky.auto_weather = false;
            self.weather = Weather::ALL[first];
        } else if !weather && sky.auto_hour {
            sky.auto_hour = false;
            self.atmosphere = HOURS[if reverse { 3 } else { 0 }];
        } else if weather && self.weather == Weather::ALL[2 - first] {
            sky.auto_weather = true;
            self.weather = Weather::ALL[sky.skies.last];
        } else if !weather && self.atmosphere == HOURS[if reverse { 0 } else { 3 }] {
            sky.auto_hour = true;
            self.atmosphere = HOURS[sky.hours.last];
        } else {
            self.change_sky(weather, reverse);
        }
    }

    pub(crate) fn hour_label(&self) -> &'static str {
        match self.atmosphere {
            2 => "清晨",
            3 => "正午",
            1 => "午后",
            _ => "黄昏",
        }
    }

    pub(crate) fn change_sky(&mut self, weather: bool, reverse: bool) {
        fn cycle<T: PartialEq + Copy>(values: &[T], current: T, reverse: bool) -> T {
            let i = values.iter().position(|v| *v == current).unwrap_or(0);
            values[(i + if reverse { values.len() - 1 } else { 1 }) % values.len()]
        }
        if let Some(sky) = &mut self.sky_cycle {
            if weather {
                sky.auto_weather = false;
            } else {
                sky.auto_hour = false;
            }
        }
        if weather {
            self.weather = cycle(&Weather::ALL, self.weather, reverse);
        } else {
            self.atmosphere = cycle(&HOURS, self.atmosphere, reverse);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_weather_and_daylight_survive_restarts() {
        assert_eq!(startup(true).0, 0);
        assert_eq!(startup(true).1, Weather::Clear);
        assert!(startup(true).2.is_none());
        let mut coverage = [[0; 3]; 3];
        let mut first = [0; 3];
        for seed in 0..1000 {
            let mut previous = None;
            let mut saved = 0;
            let mut weather = [0; 3];
            let mut hours = [0; 3];
            for i in 0..30 {
                // Even a coarse clock returning the same seed must not get stuck.
                let next = Cycle::new(seed, saved);
                let (w, h) = (next.skies.last, next.hours.last);
                if i == 0 {
                    first[w] += 1;
                }
                if let Some((last_w, last_h)) = previous {
                    assert_ne!(w, last_w);
                    assert_ne!(h, last_h);
                }
                assert_ne!(HOURS[h], 0);
                coverage[w][h] += 1;
                weather[w] += 1;
                hours[h] += 1;
                if i % 10 == 9 {
                    assert_eq!(weather, SKY_COUNTS);
                    weather = [0; 3];
                }
                if i % 3 == 2 {
                    assert_eq!(hours, DAY_COUNTS);
                    hours = [0; 3];
                }
                saved = next.history();
                previous = Some((w, h));
            }
        }
        assert!(coverage.iter().flatten().all(|&n| n > 0));
        assert!(first.iter().all(|&n| n > 0));
    }

    #[test]
    fn malformed_or_missing_history_always_recovers() {
        for bits in 0..=2047 {
            let state = Cycle::new(bits, bits | (bits << 11));
            assert!(state.skies.last < 3 && state.hours.last < 3);
        }
        for bits in [0, u32::MAX, 1 << 30] {
            let next = Cycle::new(0, bits);
            assert_eq!(next.skies.left.iter().sum::<u8>(), 9);
            assert_eq!(next.hours.left.iter().sum::<u8>(), 2);
        }
    }

    fn automatic_game() -> Game {
        let sky = Cycle::new(42, 0);
        Game {
            weather: Weather::ALL[sky.skies.last],
            atmosphere: HOURS[sky.hours.last],
            sky_cycle: Some(sky),
            ..Game::default()
        }
    }

    #[test]
    fn active_play_rotates_without_clearing_manual_choices() {
        let mut g = automatic_game();
        let (start_hour, start_sky) = (g.atmosphere, g.weather);
        g.advance_sky(239., false);
        assert_eq!(g.weather, start_sky);
        g.reset_round(false);
        g.advance_sky(1., false);
        assert_ne!(g.weather, start_sky);
        assert_eq!(g.atmosphere, start_hour);
        g.change_sky(true, false);
        let manual = g.weather;
        g.advance_sky(240., false);
        assert_eq!(g.weather, manual);
        assert_ne!(g.atmosphere, start_hour);
        g.change_sky(false, true);
        let fixed = (g.atmosphere, g.weather);
        g.advance_sky(0., true);
        g.reset_round(false);
        assert_eq!((g.atmosphere, g.weather), fixed);
        g.restore_sky();
        let auto = (g.atmosphere, g.weather);
        g.advance_sky(0., true);
        assert_ne!(auto.0, g.atmosphere);
        assert_ne!(auto.1, g.weather);
    }

    #[test]
    fn touch_settings_cycle_through_fixed_and_automatic_in_both_directions() {
        for reverse in [true, false] {
            let mut g = automatic_game();
            for weather in [true, false] {
                let n = if weather { 3 } else { 4 };
                let mut seen = vec![];
                for _ in 0..n {
                    g.select_sky(weather, reverse);
                    assert!(!g.automatic(weather));
                    assert!(g.automatic(!weather));
                    seen.push(if weather {
                        g.weather as u8
                    } else {
                        g.atmosphere
                    });
                }
                seen.sort();
                assert_eq!(seen, (0..n).collect::<Vec<_>>());
                g.select_sky(weather, reverse);
                assert!(g.automatic(weather));
            }
        }
    }

    #[test]
    fn automatic_front_crosses_overcast_without_a_rain_flash() {
        let mut g = automatic_game();
        let mut counts = [0; 3];
        for _ in 0..10 {
            g.advance_sky(8., false);
            counts[g.weather as usize] += 1;
            assert_eq!(g.weather_level(), g.weather as u8 as f32);
            g.advance_sky(231.99, false);
            let before = g.weather_level();
            assert_eq!(before > 1., g.weather == Weather::Rain);
            g.advance_sky(0.02, false);
            assert!((before - g.weather_level()).abs() < 0.002);
            assert_eq!(g.weather_level() > 1., g.weather == Weather::Rain);
            g.sky_cycle.as_mut().unwrap().seconds = 0.;
        }
        assert_eq!(counts, SKY_COUNTS);
    }

    #[test]
    fn controls_are_independent_and_survive_round_reset() {
        let mut g = Game::default();
        g.change_sky(true, true);
        for hour in HOURS {
            g.change_sky(false, false);
            g.reset_round(false);
            assert_eq!((g.atmosphere, g.weather), (hour, Weather::Rain));
        }
        g.start_extraction_at(0);
        assert_eq!((g.atmosphere, g.weather), (0, Weather::Rain));
        g.change_sky(true, false);
        g.change_sky(false, true);
        assert_eq!((g.atmosphere, g.weather), (1, Weather::Clear));
    }
}
