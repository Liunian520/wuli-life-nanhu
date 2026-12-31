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

    pub(crate) fn shader(self) -> f32 {
        self as u8 as f32
    }
}

// IDs 0–2 also identify the original survey views. Sunset remains selectable.
pub(crate) const HOURS: [u8; 4] = [2, 3, 1, 0];

fn daylight(index: usize) -> (u8, Weather) {
    (HOURS[index % 3], Weather::ALL[(index / 3) % 3])
}

pub(crate) fn startup(scripted: bool) -> (u8, Weather) {
    if scripted {
        return (0, Weather::Clear);
    }
    // Mix the wall clock locally. Browser clocks may have coarse resolution.
    let bits = macroquad::miniquad::date::now().to_bits();
    let mut seed = (bits ^ (bits >> 32)) as u32;
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb352d);
    seed ^= seed >> 15;
    seed = seed.wrapping_mul(0x846ca68b);
    daylight((seed ^ (seed >> 16)) as usize)
}

impl Game {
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
    fn all_nine_daylight_pairings_without_sunset() {
        assert_eq!(startup(true), (0, Weather::Clear));
        for weather in Weather::ALL {
            for hour in 0..=3 {
                let n = (0..9).filter(|i| daylight(*i) == (hour, weather)).count();
                assert_eq!(n, usize::from(hour != 0));
            }
        }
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
