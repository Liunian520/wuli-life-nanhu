//! Desktop-only, opt-in instrumentation. Timing includes presentation, not
//! just the CPU time spent building render commands.
use super::*;
use std::{fmt::Write, path::PathBuf, time::Instant};

#[cfg(target_os = "windows")]
mod hybrid;

// Per-process hints for hybrid laptops. OS and driver policies may override
// them, so diagnostics always query the actual OpenGL context.
#[cfg(all(target_os = "windows", target_env = "msvc"))]
#[used]
#[unsafe(export_name = "NvOptimusEnablement")]
static NVIDIA_HIGH_PERFORMANCE: u32 = 1;

#[cfg(all(target_os = "windows", target_env = "msvc"))]
#[used]
#[unsafe(export_name = "AmdPowerXpressRequestHighPerformance")]
static AMD_HIGH_PERFORMANCE: u32 = 1;

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn device() -> (String, i32) {
    use macroquad::miniquad::gl;
    const GL_RENDERER: u32 = 0x1f01;
    const GL_SAMPLES: u32 = 0x80a9;
    let mut samples = 0;
    // SAFETY: called on the render thread after Macroquad created its GL
    // context and before binding any offscreen target. Copy the driver-owned
    // null-terminated string immediately and never retain the raw pointer.
    let renderer = unsafe {
        gl::glGetIntegerv(GL_SAMPLES, &mut samples);
        let s = gl::glGetString(GL_RENDERER);
        if s.is_null() {
            return ("OpenGL".into(), 0);
        }
        std::ffi::CStr::from_ptr(s.cast()).to_string_lossy()
    };
    (renderer.into_owned(), samples.max(1))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn device() -> (String, i32) {
    (String::from("renderer unavailable"), 0)
}

// Only stabilize the displayed number. Keep frame times and benchmarks raw.
// Match the browser's whole-FPS readout within two frames of the active cap.
fn fps_label(measured: f64, cap: u32) -> String {
    if (measured.round() - f64::from(cap)).abs() <= 2. {
        cap.to_string()
    } else {
        format!("{measured:.1}")
    }
}

#[test]
fn snaps_only_near_the_selected_limit() {
    for cap in frame_pacing::CAPS {
        for fps in cap - 2..=cap + 2 {
            assert_eq!(fps_label(fps.into(), cap), cap.to_string());
        }
        for fps in [cap - 3, cap + 3] {
            assert_eq!(fps_label(fps.into(), cap), format!("{fps}.0"));
        }
    }
    assert_eq!(fps_label(60., 91), "60.0");
    assert_eq!(fps_label(77.7, 91), "77.7");
    assert_eq!(fps_label(90.4, 91), "91");
}

pub(super) struct Meter {
    renderer: String,
    visible: bool,
    start: Instant,
    frames: usize,
    cap: u32,
    line: String,
}

impl Meter {
    pub(super) fn start(lite: bool) -> Option<Self> {
        let (mut renderer, samples) = device();
        #[cfg(target_os = "windows")]
        if hybrid::relaunch(&renderer) {
            return None;
        }
        if samples > 0 {
            write!(renderer, "  /  {samples}x").unwrap();
        }
        if lite {
            renderer.push_str(" LITE");
        }
        Some(Self {
            renderer,
            visible: false,
            start: Instant::now(),
            frames: 0,
            cap: 0,
            line: String::new(),
        })
    }

    pub(super) fn toggle(&mut self) {
        self.visible = !self.visible;
        self.cap = 0;
    }

    pub(super) fn draw(&mut self, font: &Font, fps_index: u8) {
        if !self.visible {
            return;
        }
        let cap = frame_pacing::CAPS[fps_index as usize];
        if cap != self.cap {
            self.cap = cap;
            self.frames = 0;
            self.line = format!("FPS  --    /    {}", self.renderer);
        }
        let now = Instant::now();
        // Measure complete intervals between draws, excluding any load that
        // ran between the toggle and the first visible frame.
        if self.frames == 0 {
            self.start = now;
        }
        let seconds = (now - self.start).as_secs_f64();
        if seconds >= 0.4 {
            let fps = self.frames as f64 / seconds;
            self.line = format!(
                "{} FPS    /    {:.2} ms    /    {}",
                fps_label(fps, cap),
                1000. / fps,
                self.renderer
            );
            self.start = now;
            self.frames = 0;
        }
        self.frames += 1;
        // Existing play HUD surfaces start at y=18 in the shared layout.
        let ui = overlay::Hud::new(font);
        let x = ui.layout.w * 0.5;
        ui.tile(
            x - 282.,
            0.,
            564.,
            17.,
            3.,
            overlay::tint(overlay::NIGHT, 0.85),
        );
        ui.center(&self.line, x, 13., 13., overlay::MINT, 550.);
    }
}

const VIEWS: [&str; 2] = ["foreground", "scope"];
const WARMUP: usize = 36;
const SAMPLES: usize = 121;

pub(super) struct SortieBench {
    report: String,
    path: PathBuf,
    pose: usize,
    frame: usize,
    previous: Instant,
    intervals: Vec<f64>,
    target: RenderTarget,
}

impl SortieBench {
    pub(super) fn requested(meter: &Meter) -> Option<Self> {
        if !std::env::args().any(|a| a == "--sortie-bench") {
            return None;
        }
        let folder = std::env::args()
            .skip_while(|a| a != "--survey")
            .nth(1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        std::fs::create_dir_all(&folder).expect("create benchmark folder");
        let w = (screen_width() * screen_dpi_scale()).round() as u32;
        let h = (screen_height() * screen_dpi_scale()).round() as u32;
        // Keep the 3D work identical even if the benchmark window is
        // obscured. Rendering directly to a hidden swap chain can be culled.
        use macroquad::texture::{RenderTargetParams, render_target_ex};
        let samples = if lite_session() { 1 } else { 4 };
        let target = render_target_ex(
            w,
            h,
            RenderTargetParams {
                depth: true,
                sample_count: samples,
            },
        );
        let report = format!(
            "NANHU_SORTIE renderer={} resolution={w}x{h} offscreen_msaa={samples} warmup={WARMUP} samples={SAMPLES}\n",
            meter.renderer
        );
        Some(Self {
            report,
            path: folder.join("sortie-benchmark.txt"),
            pose: 0,
            frame: 0,
            previous: Instant::now(),
            intervals: Vec::with_capacity(SAMPLES),
            target,
        })
    }

    pub(super) fn prepare(&mut self, game: &mut Game, scene: &Scene) {
        if self.frame == 0 {
            // Reuse the two survey poses only once per view. No per-frame
            // rebuilding of the encounter, playback, readbacks or PNG I/O.
            game.sortie_photo(self.pose, scene);
            self.previous = Instant::now();
        }
        game.time = self.frame as f32 / 60.;
    }

    pub(super) fn camera(&self, game: &Game, scene: &Scene) -> Camera3D {
        Camera3D {
            render_target: Some(self.target.clone()),
            ..game.camera(&scene.walls)
        }
    }

    pub(super) fn present(&self) {
        draw_texture_ex(
            &self.target.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(pt(screen_width(), screen_height())),
                flip_y: true,
                ..Default::default()
            },
        );
    }

    pub(super) fn record(&mut self) -> bool {
        let now = Instant::now();
        if self.frame >= WARMUP {
            self.intervals
                .push((now - self.previous).as_secs_f64() * 1000.);
        }
        self.previous = now;
        self.frame += 1;
        if self.intervals.len() < SAMPLES {
            return false;
        }
        self.intervals.sort_unstable_by(f64::total_cmp);
        let median = self.intervals[SAMPLES / 2];
        let p95 = self.intervals[(SAMPLES * 95).div_ceil(100) - 1];
        writeln!(
            self.report,
            "{} median_fps={:.2} median_ms={median:.3} p95_ms={p95:.3}",
            VIEWS[self.pose],
            1000. / median
        )
        .unwrap();
        self.frame = 0;
        self.pose += 1;
        self.intervals.clear();
        if self.pose < VIEWS.len() {
            return false;
        }
        std::fs::write(&self.path, &self.report).expect("write sortie benchmark report");
        print!("{}", self.report);
        true
    }
}
