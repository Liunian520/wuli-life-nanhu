use super::*;
use std::fmt::Write;

// Short WebGL smoke tests use the same path and poses as the long benchmark.
const SHORT: bool = option_env!("NANHU_BENCH_SHORT").is_some();
const WARMUP: usize = if SHORT { 12 } else { 90 };
const SAMPLES: usize = if SHORT { 60 } else { 360 };
// Exercise real off-screen passes without loading the raid bundle on WebGL.
const MIRRORS: bool = option_env!("NANHU_BENCH_MIRRORS").is_some();
const MODES: &[&str] = if MIRRORS {
    &["rain", "rear", "wetbike", "dive"]
} else {
    &["walk", "drive", "bird", "turn", "swarm"]
};

fn mirror_pose(index: usize) -> Option<Game> {
    Some(match index {
        0 => Game {
            weather: Weather::Rain,
            ..Game::default()
        },
        1 | 2 => {
            let mut g = Game {
                mode: PlayMode::Daily,
                bike: true,
                first_person: true,
                face: PI * 0.5,
                yaw: PI * 0.5,
                p: pt(-381., 87.),
                weather: if index == 2 {
                    Weather::Rain
                } else {
                    Weather::Clear
                },
                ..Game::default()
            };
            g.h = traversal::vehicle_ground(g.p);
            g
        }
        3 => {
            let mut g = Game {
                mode: PlayMode::Daily,
                p: pt(104., -371.),
                yaw: 1.12,
                ..Game::default()
            };
            g.foot_step(1. / 60., false, false);
            for _ in 0..212 {
                g.step_dive(1. / 60., true, false);
            }
            g
        }
        _ => return None,
    })
}

pub struct Benchmark {
    pub caps: bool,
    report: String,
    intervals: Vec<f64>,
    cpu: Vec<f64>,
    light: Vec<f64>,
}

impl Benchmark {
    pub fn new() -> Self {
        Self {
            caps: cfg!(target_os = "windows") && std::env::args().any(|arg| arg == "--caps"),
            report: String::new(),
            intervals: Vec::with_capacity(SAMPLES),
            cpu: Vec::with_capacity(SAMPLES),
            light: Vec::with_capacity(SAMPLES),
        }
    }

    pub fn starts_scene(frame: usize) -> bool {
        frame.is_multiple_of(WARMUP + SAMPLES)
    }

    pub fn pose(&self, frame: usize) -> Option<Game> {
        if self.caps {
            let index = frame / (WARMUP + SAMPLES);
            return frame_pacing::CAPS.get(index).map(|_| Game {
                fps_index: index as u8,
                ..Game::default()
            });
        }
        if MIRRORS {
            return mirror_pose(frame / (WARMUP + SAMPLES));
        }
        if frame / (WARMUP + SAMPLES) >= 4
            && (cfg!(target_arch = "wasm32") || std::env::args().any(|a| a == "--roam"))
        {
            return None;
        }
        Some(match frame.checked_div(WARMUP + SAMPLES)? {
            0 => Game::default(),
            1 => Game {
                driving: true,
                p: pt(-19., 663.),
                pitch: 0.067,
                yaw: 0.042,
                ..Game::default()
            },
            2 => Game {
                bird: true,
                zoom: 14.,
                pitch: 0.95,
                p: pt(0., 223.),
                ..Game::default()
            },
            3 => Game {
                mode: PlayMode::Sightseeing,
                ..Game::default()
            },
            4 => {
                let mut g = Game {
                    mode: PlayMode::Invasion,
                    first_person: true,
                    p: invasion::CENTER + pt(0., 36.),
                    head_pitch: -0.12,
                    ..Game::default()
                };
                g.h = campus::grade(g.p).max(boxue::grade(g.p));
                g.raid.setup_battle_showcase(false);
                g
            }
            _ => return None,
        })
    }

    pub fn animate(&self, frame: usize, g: &mut Game) {
        if self.caps || MIRRORS {
            return;
        }
        let t = (frame % (WARMUP + SAMPLES)) as f32 / 60.;
        match frame / (WARMUP + SAMPLES) {
            3 => {
                g.time = t;
                g.yaw = t * TAU / if SHORT { 1. } else { 6. };
                g.p.x += 0.035;
            }
            4 => {
                g.time = t;
                g.raid.animate_swarm(t);
            }
            _ => {}
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture(&self, frame: usize) {
        if !self.caps
            && frame % (WARMUP + SAMPLES) == WARMUP / 2
            && std::env::args().any(|arg| arg == "--capture")
        {
            get_screen_data().export_png(&format!("{}.png", MODES[frame / (WARMUP + SAMPLES)]));
        }
    }

    pub fn record(&mut self, frame: usize, interval: f64, cpu: f64, light: f64) {
        let index = frame % (WARMUP + SAMPLES);
        #[cfg(target_arch = "wasm32")]
        if index == WARMUP / 2 {
            macroquad::logging::info!("NANHU_CAPTURE {}", MODES[frame / (WARMUP + SAMPLES)]);
        }
        if index < WARMUP {
            return;
        }
        self.intervals.push(interval * 1000.);
        self.cpu.push(cpu * 1000.);
        self.light.push(light * 1000.);
        if self.intervals.len() == SAMPLES {
            let (med, p95) = summarize(&mut self.intervals);
            let (cm, cp) = summarize(&mut self.cpu);
            let (lm, lp) = summarize(&mut self.light);
            let scene = frame / (WARMUP + SAMPLES);
            let label = if self.caps {
                format!("cap-{}", frame_pacing::CAPS[scene])
            } else {
                MODES[scene].to_owned()
            };
            let fps = 1000. * SAMPLES as f64 / self.intervals.iter().sum::<f64>();
            let line = format!(
                "NANHU_BENCH {label} n={SAMPLES} fps={fps:.2} {}x{} dpi={:.2} frame_ms={med:.3}/{p95:.3} prep_ms={cm:.3}/{cp:.3} light_ms={lm:.3}/{lp:.3}",
                (screen_width() * screen_dpi_scale()).round() as u32,
                (screen_height() * screen_dpi_scale()).round() as u32,
                screen_dpi_scale(),
            );
            macroquad::logging::info!("{}", line);
            writeln!(self.report, "{line}").unwrap();
            self.intervals.clear();
            self.cpu.clear();
            self.light.clear();
        }
    }

    pub fn finish(self) {
        #[cfg(not(target_arch = "wasm32"))]
        std::fs::write("nanhu-frame-benchmark.txt", self.report).expect("write benchmark report");
    }
}

fn summarize(samples: &mut [f64]) -> (f64, f64) {
    samples.sort_unstable_by(f64::total_cmp);
    let n = samples.len();
    (
        (samples[(n - 1) / 2] + samples[n / 2]) * 0.5,
        samples[(n * 95).div_ceil(100) - 1],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_median_and_nearest_rank_p95() {
        let mut samples = (1..=20).rev().map(f64::from).collect::<Vec<_>>();
        assert_eq!(summarize(&mut samples), (10.5, 19.));
    }
}
