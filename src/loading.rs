//! Modular animated startup & mode-entry preloader with separate Campus and
//! Milk-Frog Invasion themes, smooth GPU-interpolated scrims, eased progress,
//! stage timing logs, and preview flags (`--loading-preview` / `--invasion-loading-preview`).
use macroquad::prelude::*;
use std::f32::consts::TAU;

// The Windows notice font has a much larger glyph set than the bundled UI
// font. Parse it while building the campus, then create its atlas on the
// render thread before the first menu frame. Never send a GL handle to a worker.
#[cfg(target_os = "windows")]
pub(crate) fn start_notice_font() -> impl FnOnce() -> Option<Font> {
    use macroquad::text::PreparedFont;
    fn read() -> Option<PreparedFont> {
        [r"C:\Windows\Fonts\Deng.ttf", r"C:\Windows\Fonts\simhei.ttf"]
            .into_iter()
            .find_map(|path| PreparedFont::from_bytes(&std::fs::read(path).ok()?).ok())
    }
    let worker = std::thread::Builder::new()
        .name("notice-font".into())
        .spawn(read);
    move || {
        // A thread limit must not change the font selection. Missing fonts
        // retain the existing bundled UI fallback in the menu.
        match worker {
            Ok(handle) => handle.join().ok().flatten(),
            Err(_) => read(),
        }
        .map(PreparedFont::into_font)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadTheme {
    Campus,
    Invasion,
    Extraction,
}

impl LoadTheme {
    fn subtitle(self) -> &'static str {
        match self {
            Self::Campus => "武汉理工大学南湖校区 · 3D 校园探索",
            Self::Invasion => "奶蛙入侵模式 · 全南湖校区防卫战",
            Self::Extraction => "图书馆攻防 · 博学广场",
        }
    }

    fn initial_label(self) -> &'static str {
        match self {
            Self::Campus => "正在初始化校园环境…",
            Self::Invasion => "正在切入全校防卫战…",
            Self::Extraction => "正在准备空降…",
        }
    }

    fn ready_label(self) -> &'static str {
        match self {
            Self::Campus => "准备就绪，欢迎来到南湖校区",
            Self::Invasion => "防线部署完成，巨型奶蛙来袭！",
            Self::Extraction => "直升机就位，准备索降！",
        }
    }

    fn tips(self) -> &'static [&'static str; 4] {
        match self {
            Self::Campus => &CAMPUS_TIPS,
            Self::Invasion => &INVASION_TIPS,
            Self::Extraction => &[
                "先清除图书馆内的奶蛙，再挡住从博学广场发起的反攻",
                "搜打撤中，击败 3 只奶蛙并带上 1 个掉落包后前往绿色撤离区",
                "按住右键瞄准，松开恢复视野。用滚轮或 Tab 切换武器",
                "按 R 换弹，按 H 使用急救包，按 F 检视当前武器",
            ],
        }
    }

    fn accent(self) -> u32 {
        match self {
            Self::Campus => 0xffcc6e,
            Self::Invasion => 0xff8e42,
            Self::Extraction => 0x79f1c6,
        }
    }

    fn bar_stops(self) -> (u32, u32, u32) {
        match self {
            Self::Campus => (0x2fb9d8, 0x5be3d0, 0xffca66),
            Self::Invasion => (0x2fb9d8, 0xf29f38, 0xff5e2b),
            Self::Extraction => (0x46b4dd, 0x79f1c6, 0xe4f5bc),
        }
    }
}

pub(crate) struct LoadStage {
    pub label: &'static str,
    pub weight: f32,
}

const CAMPUS_TIPS: [&str; 4] = [
    "提示：按 C 开车、F 骑电动车、X 骑滑板车自由通行",
    "提示：F1 切换视角，Shift+F4 切换时段，F8 切换天气，也可在设置中选择",
    "提示：按 M 打开南湖全校地图，L 查看校园地点目录与传送",
    "从主菜单进入观光、日常、奶蛙入侵或图书馆攻防模式",
];

const INVASION_TIPS: [&str; 4] = [
    "提示：入侵模式单击右键持续开镜，再按 T 或鼠标中键开启红外热成像",
    "提示：红外热成像下可用鼠标滚轮缩放 1.4×–4.5× 倍率，精准锁定弱点光核",
    "提示：守住全南湖校区 14 处建筑防线，射击或按 E 净化被同化的同学",
    "提示：奶蛙会跨区跃迁并召唤小奶蛙，按 K 可随时查看完整机制说明",
];

fn lerp_rgb(a: u32, b: u32, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ca = Color::from_hex(a);
    let cb = Color::from_hex(b);
    Color::new(
        ca.r + (cb.r - ca.r) * t,
        ca.g + (cb.g - ca.g) * t,
        ca.b + (cb.b - ca.b) * t,
        1.0,
    )
}

fn rgba(hex: u32, a: f32) -> Color {
    let c = Color::from_hex(hex);
    Color::new(c.r, c.g, c.b, a.clamp(0.0, 1.0))
}

fn draw_pill(x: f32, y: f32, w: f32, h: f32, col: Color) {
    let r = (h * 0.5).min(w * 0.5);
    draw_circle(x + r, y + r, r, col);
    draw_circle(x + w - r, y + r, r, col);
    if w > h {
        draw_rectangle(x + r, y, w - h, h, col);
    }
}

fn load_cover(theme: LoadTheme) -> Texture2D {
    let bytes: &[u8] = match theme {
        #[cfg(target_arch = "wasm32")]
        LoadTheme::Campus => return Texture2D::empty(),
        #[cfg(target_arch = "wasm32")]
        LoadTheme::Extraction => include_bytes!("../assets/loading_cover.png"),
        #[cfg(not(target_arch = "wasm32"))]
        LoadTheme::Campus | LoadTheme::Extraction => {
            include_bytes!("../assets/loading_cover_campus.png")
        }
        LoadTheme::Invasion => include_bytes!("../assets/loading_cover.png"),
    };
    let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Linear);
    tex
}

pub(crate) struct Loader {
    theme: LoadTheme,
    cover: Texture2D,
    title_font: Option<Font>,
    ui_font: Font,
    stages: Vec<LoadStage>,
    total_weight: f32,
    completed_weight: f32,
    progress_shown: f32,
    progress_target: f32,
    stage_label: &'static str,
    stage_idx: usize,
    elapsed: f32,
    start_time: f64,
    timings: Vec<(&'static str, f64)>,
    animated: bool,
    log_timings: bool,
}

impl Loader {
    pub(crate) fn new(ui_font: Font, theme: LoadTheme, animated: bool, log_timings: bool) -> Self {
        let title_font = if cfg!(target_arch = "wasm32") && theme == LoadTheme::Campus {
            None
        } else {
            load_ttf_font_from_bytes(include_bytes!("../assets/title.ttf")).ok()
        };
        let cover = load_cover(theme);
        Self {
            theme,
            cover,
            title_font,
            ui_font,
            stages: Vec::new(),
            total_weight: 0.0,
            completed_weight: 0.0,
            progress_shown: 0.02,
            progress_target: 0.05,
            stage_label: theme.initial_label(),
            stage_idx: 0,
            elapsed: 0.0,
            start_time: get_time(),
            timings: Vec::new(),
            animated,
            log_timings,
        }
    }

    /// Register a preload stage so future modules can participate cleanly in
    /// progress weighting and step indicator dots.
    pub(crate) fn register_stage(&mut self, label: &'static str, weight: f32) {
        let w = weight.max(0.05);
        self.stages.push(LoadStage { label, weight: w });
        self.total_weight += w;
    }

    pub(crate) fn with_stages(mut self, stages: &[(&'static str, f32)]) -> Self {
        for &(label, weight) in stages {
            self.register_stage(label, weight);
        }
        self
    }

    /// Draw frame 1 immediately before any heavy synchronous work starts.
    pub(crate) async fn show_initial(&mut self) {
        if !self.animated {
            return;
        }
        self.stage_label = self
            .stages
            .first()
            .map_or(self.theme.initial_label(), |s| s.label);
        self.draw_frame();
        next_frame().await;
    }

    fn effective_weight(&mut self, label: &'static str, weight: f32) -> f32 {
        let w = self
            .stages
            .iter()
            .find(|s| s.label == label)
            .map_or(weight, |s| s.weight)
            .max(0.05);
        if self.total_weight <= 0.0 {
            self.register_stage(label, w);
        }
        w
    }

    /// Run a heavy synchronous startup stage, updating UI & yielding a frame
    /// before and after when animated, and always measuring wall ms.
    pub(crate) async fn run<T, F: FnOnce() -> T>(
        &mut self,
        label: &'static str,
        weight: f32,
        task: F,
    ) -> T {
        let w = self.effective_weight(label, weight);
        self.stage_label = label;
        let denom = self.total_weight.max(0.001);
        let stage_share = w / denom;
        self.progress_target = ((self.completed_weight / denom) + stage_share * 0.25).min(0.98);

        if self.animated && !cfg!(target_arch = "wasm32") {
            self.elapsed += get_frame_time().clamp(0.0, 0.05);
            self.progress_shown += (self.progress_target - self.progress_shown) * 0.35;
            self.draw_frame();
            next_frame().await;
        }

        let t0 = get_time();
        let value = task();
        let ms = (get_time() - t0) * 1000.0;
        self.timings.push((label, ms));
        self.completed_weight += w;
        self.stage_idx = self.stage_idx.saturating_add(1);
        self.progress_target = (self.completed_weight / denom).clamp(0.0, 1.0);

        if self.animated {
            self.elapsed += get_frame_time().clamp(0.0, 0.05);
            self.progress_shown += (self.progress_target - self.progress_shown) * 0.58;
            self.draw_frame();
            next_frame().await;
        }
        value
    }

    /// Animate a lightweight staging step (e.g., Invasion deployment pacing or cached assets).
    pub(crate) async fn pause_step(&mut self, label: &'static str, weight: f32, min_secs: f32) {
        let w = self.effective_weight(label, weight);
        self.stage_label = label;
        let denom = self.total_weight.max(0.001);
        let start_p = self.completed_weight / denom;
        let end_p = ((self.completed_weight + w) / denom).clamp(0.0, 1.0);
        if self.animated && !cfg!(target_arch = "wasm32") {
            let t0 = get_time();
            while get_time() - t0 < min_secs as f64 {
                let dt = get_frame_time().clamp(0.008, 0.04);
                self.elapsed += dt;
                let frac = ((get_time() - t0) as f32 / min_secs.max(0.01)).clamp(0.0, 1.0);
                self.progress_target = start_p + (end_p - start_p) * frac;
                self.progress_shown += (self.progress_target - self.progress_shown) * 0.35;
                self.draw_frame();
                next_frame().await;
            }
        }
        self.completed_weight += w;
        self.stage_idx = self.stage_idx.saturating_add(1);
        self.progress_target = end_p;
    }

    /// Smoothly finish progress bar to 100% and optionally export timing report.
    pub(crate) async fn finish(&mut self) {
        self.stage_label = self.theme.ready_label();
        self.progress_target = 1.0;
        let total_ms = (get_time() - self.start_time) * 1000.0;
        if self.log_timings {
            self.write_timing_report(total_ms);
        }
        if !self.animated {
            return;
        }
        if cfg!(target_arch = "wasm32") {
            if self.theme == LoadTheme::Campus {
                // The last task already yielded with all stages complete.
                return;
            }
            self.progress_shown = 1.;
            self.draw_frame();
            next_frame().await;
            return;
        }
        for _ in 0..10 {
            let dt = get_frame_time().clamp(0.008, 0.04);
            self.elapsed += dt;
            self.progress_shown += (1.0 - self.progress_shown) * 0.38;
            if self.progress_shown > 0.992 {
                self.progress_shown = 1.0;
            }
            self.draw_frame();
            next_frame().await;
            if self.progress_shown >= 1.0 {
                break;
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn write_timing_report(&self, total_ms: f64) {
        use std::fmt::Write;
        let mut report = String::new();
        for (label, ms) in &self.timings {
            let _ = writeln!(report, "STAGE {label}: {ms:.2} ms");
        }
        let _ = writeln!(report, "TOTAL_STARTUP: {total_ms:.2} ms");
        let _ = std::fs::write("nanhu-startup-benchmark.txt", report);
    }

    #[cfg(target_arch = "wasm32")]
    fn write_timing_report(&self, _total_ms: f64) {}

    /// Render a deterministic showcase frame for `--loading-preview` / `--invasion-loading-preview`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn render_preview(&mut self, progress: f32, label: &'static str, time: f32) {
        self.progress_shown = progress.clamp(0.0, 1.0);
        self.progress_target = self.progress_shown;
        self.stage_label = label;
        self.elapsed = time;
        self.stage_idx = ((self.stages.len() as f32) * progress).floor() as usize;
        self.draw_frame();
    }

    fn draw_frame(&self) {
        #[cfg(target_arch = "wasm32")]
        if self.theme == LoadTheme::Campus {
            // The browser owns one continuous startup view, including the download.
            // Report the next task before it blocks, and only credit completed work.
            #[link(wasm_import_module = "env")]
            unsafe extern "C" {
                safe fn nanhu_scene_progress(
                    ptr: *const u8,
                    len: usize,
                    completed: usize,
                    total: usize,
                    fraction: f32,
                );
            }
            let label = self
                .stages
                .get(self.stage_idx)
                .map_or(self.theme.ready_label(), |s| s.label);
            nanhu_scene_progress(
                label.as_ptr(),
                label.len(),
                self.stage_idx,
                self.stages.len(),
                self.completed_weight / self.total_weight.max(0.001),
            );
            return;
        }
        let w = screen_width();
        let h = screen_height();
        let accent = self.theme.accent();
        let (bar_c0, bar_c1, bar_c2) = self.theme.bar_stops();
        clear_background(Color::from_hex(0x0c1324));

        // 1. Subtle Ken-Burns zoom + gentle drift on 16:9 cover art (cover-fit).
        let tex_w = self.cover.width().max(1.0);
        let tex_h = self.cover.height().max(1.0);
        let zoom = 1.04 + 0.035 * (self.elapsed * 0.28).sin().abs();
        let base_scale = (w / tex_w).max(h / tex_h);
        let draw_w = tex_w * base_scale * zoom;
        let draw_h = tex_h * base_scale * zoom;
        let drift_x = (self.elapsed * 0.21).sin() * (draw_w - w) * 0.18;
        let drift_y = (self.elapsed * 0.16).cos() * (draw_h - h) * 0.14;
        draw_texture_ex(
            &self.cover,
            (w - draw_w) * 0.5 + drift_x,
            (h - draw_h) * 0.5 + drift_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(draw_w, draw_h)),
                ..Default::default()
            },
        );

        // 2. Seamless GPU-interpolated dark glass gradient scrim (zero banding or seams).
        let grad_quad = |y0: f32, y1: f32, c0: Color, c1: Color| {
            let mesh = Mesh {
                vertices: vec![
                    Vertex::new2(vec3(0.0, y0, 0.0), Vec2::ZERO, c0),
                    Vertex::new2(vec3(w, y0, 0.0), Vec2::ZERO, c0),
                    Vertex::new2(vec3(w, y1, 0.0), Vec2::ZERO, c1),
                    Vertex::new2(vec3(0.0, y1, 0.0), Vec2::ZERO, c1),
                ],
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: None,
            };
            draw_mesh(&mesh);
        };
        grad_quad(0.0, h * 0.22, rgba(0x0a1020, 0.24), rgba(0x0a1020, 0.02));
        grad_quad(
            h * 0.22,
            h * 0.56,
            rgba(0x0a1020, 0.02),
            rgba(0x0a1020, 0.16),
        );
        grad_quad(h * 0.56, h, rgba(0x0a1020, 0.16), rgba(0x060b16, 0.84));
        // Seamless horizontal edge vignettes.
        let side_w = w * 0.16;
        let side_quad = |x0: f32, x1: f32, c0: Color, c1: Color| {
            let mesh = Mesh {
                vertices: vec![
                    Vertex::new2(vec3(x0, 0.0, 0.0), Vec2::ZERO, c0),
                    Vertex::new2(vec3(x1, 0.0, 0.0), Vec2::ZERO, c1),
                    Vertex::new2(vec3(x1, h, 0.0), Vec2::ZERO, c1),
                    Vertex::new2(vec3(x0, h, 0.0), Vec2::ZERO, c0),
                ],
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: None,
            };
            draw_mesh(&mesh);
        };
        side_quad(0.0, side_w, rgba(0x070c18, 0.30), rgba(0x070c18, 0.0));
        side_quad(w - side_w, w, rgba(0x070c18, 0.0), rgba(0x070c18, 0.30));

        // Top subtle hairline accent.
        draw_rectangle(0.0, 0.0, w, 2.5, rgba(accent, 0.60));

        // 3. Soft floating ambient bokeh motes.
        for i in 0..10 {
            let fi = i as f32;
            let mx = ((fi * 0.193 + 0.07 + self.elapsed * (0.008 + fi * 0.001)).fract()) * w;
            let my = ((fi * 0.271 + 0.11 - self.elapsed * (0.012 + (i % 3) as f32 * 0.004))
                .rem_euclid(1.0))
                * h
                * 0.78;
            let r = 2.0 + (i % 3) as f32 * 1.4;
            let pulse = 0.20 + 0.18 * (self.elapsed * 1.7 + fi * 1.9).sin();
            let col = if i % 2 == 0 {
                rgba(accent, pulse)
            } else {
                rgba(0x6bdcf2, pulse * 0.85)
            };
            draw_circle(mx, my, r, col);
        }

        // 4. Lower glass HUD card anchoring title, progress bar, stages & tip.
        let card_w = (w * 0.80).clamp(540.0, 960.0);
        let card_h = (h * 0.228).clamp(150.0, 174.0);
        let card_x = (w - card_w) * 0.5;
        let card_y = h - card_h - (h * 0.044).clamp(24.0, 42.0);

        draw_rectangle(
            card_x + 4.0,
            card_y + 6.0,
            card_w,
            card_h,
            rgba(0x04070e, 0.45),
        );
        draw_rectangle(card_x, card_y, card_w, card_h, rgba(0x0d172b, 0.78));
        draw_rectangle_lines(card_x, card_y, card_w, card_h, 1.2, rgba(0x7fd4e8, 0.30));
        draw_rectangle(card_x, card_y, card_w, 2.0, rgba(accent, 0.78));

        // Corner tactical ticks.
        let tk = 14.0;
        let tc = rgba(accent, 0.88);
        draw_line(card_x, card_y, card_x + tk, card_y, 2.0, tc);
        draw_line(card_x, card_y, card_x, card_y + tk, 2.0, tc);
        draw_line(
            card_x + card_w - tk,
            card_y + card_h,
            card_x + card_w,
            card_y + card_h,
            2.0,
            tc,
        );
        draw_line(
            card_x + card_w,
            card_y + card_h - tk,
            card_x + card_w,
            card_y + card_h,
            2.0,
            tc,
        );

        let pad_x = 30.0;
        let inner_w = card_w - pad_x * 2.0;

        // Title using `assets/title.ttf` (contains " -人南武湖理生").
        let title_size = (w * 0.044).clamp(40.0, 58.0) as u16;
        let title_y = card_y - 32.0;
        let title_text = "武理人生-南湖";
        let title_f = self.title_font.as_ref().unwrap_or(&self.ui_font);
        let tm = measure_text(title_text, Some(title_f), title_size, 1.0);
        let tx = card_x + 4.0;
        draw_text_ex(
            title_text,
            tx + 2.0,
            title_y + 3.0,
            TextParams {
                font: Some(title_f),
                font_size: title_size,
                color: rgba(0x050912, 0.82),
                ..Default::default()
            },
        );
        draw_text_ex(
            title_text,
            tx,
            title_y,
            TextParams {
                font: Some(title_f),
                font_size: title_size,
                color: Color::from_hex(0xfff5e2),
                ..Default::default()
            },
        );
        // Subtitle pill next to the title.
        let sub_text = self.theme.subtitle();
        let sub_size = 16u16;
        let sub_x = tx + tm.width + 20.0;
        if sub_x + 240.0 < card_x + card_w {
            draw_line(
                sub_x - 10.0,
                title_y - 26.0,
                sub_x - 10.0,
                title_y - 2.0,
                1.6,
                rgba(accent, 0.72),
            );
            draw_text_ex(
                sub_text,
                sub_x,
                title_y - 7.0,
                TextParams {
                    font: Some(&self.ui_font),
                    font_size: sub_size,
                    color: rgba(0xd7e7f5, 0.94),
                    ..Default::default()
                },
            );
        }

        // Top row inside card: stage label + percentage.
        let row1_y = card_y + 36.0;
        draw_text_ex(
            self.stage_label,
            card_x + pad_x,
            row1_y,
            TextParams {
                font: Some(&self.ui_font),
                font_size: 20,
                color: Color::from_hex(0xf2f7fc),
                ..Default::default()
            },
        );

        let pct = (self.progress_shown * 100.0).round().clamp(0.0, 100.0) as u32;
        let pct_str = format!("{pct}%");
        let pm = measure_text(&pct_str, Some(&self.ui_font), 26, 1.0);
        draw_text_ex(
            &pct_str,
            card_x + card_w - pad_x - pm.width,
            row1_y + 2.0,
            TextParams {
                font: Some(&self.ui_font),
                font_size: 26,
                color: Color::from_hex(accent),
                ..Default::default()
            },
        );

        // Progress bar track + seamless rounded-cap GPU gradient fill.
        let bar_x = card_x + pad_x;
        let bar_y = card_y + 56.0;
        let bar_h = 14.0;
        let bar_w = inner_w;
        draw_pill(bar_x, bar_y, bar_w, bar_h, rgba(0x1b2b47, 0.95));
        draw_pill(
            bar_x + 1.0,
            bar_y + 1.0,
            bar_w - 2.0,
            bar_h - 2.0,
            rgba(0x101c31, 0.95),
        );

        let fill_w = (bar_w * self.progress_shown.clamp(0.0, 1.0)).max(bar_h);
        let r = bar_h * 0.5;
        let bar_cy = bar_y + r;
        let end_col = lerp_rgb(
            bar_c1,
            bar_c2,
            ((self.progress_shown - 0.55) / 0.45).clamp(0.0, 1.0),
        );
        let mid_x = bar_x + fill_w * 0.60;
        let body_l = bar_x + r;
        let body_r = (bar_x + fill_w - r).max(body_l);
        if body_r > body_l {
            let split = mid_x.clamp(body_l, body_r);
            let split_col = lerp_rgb(
                bar_c0,
                bar_c1,
                ((split - body_l) / (body_r - body_l)).clamp(0.0, 1.0),
            );
            let fill_mesh = Mesh {
                vertices: vec![
                    Vertex::new2(
                        vec3(body_l, bar_y, 0.0),
                        Vec2::ZERO,
                        Color::from_hex(bar_c0),
                    ),
                    Vertex::new2(vec3(split, bar_y, 0.0), Vec2::ZERO, split_col),
                    Vertex::new2(vec3(split, bar_y + bar_h, 0.0), Vec2::ZERO, split_col),
                    Vertex::new2(
                        vec3(body_l, bar_y + bar_h, 0.0),
                        Vec2::ZERO,
                        Color::from_hex(bar_c0),
                    ),
                    Vertex::new2(vec3(split, bar_y, 0.0), Vec2::ZERO, split_col),
                    Vertex::new2(vec3(body_r, bar_y, 0.0), Vec2::ZERO, end_col),
                    Vertex::new2(vec3(body_r, bar_y + bar_h, 0.0), Vec2::ZERO, end_col),
                    Vertex::new2(vec3(split, bar_y + bar_h, 0.0), Vec2::ZERO, split_col),
                ],
                indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
                texture: None,
            };
            draw_mesh(&fill_mesh);
        }
        draw_circle(body_l, bar_cy, r, Color::from_hex(bar_c0));
        draw_circle(body_r, bar_cy, r, end_col);

        // Smooth feathered luminous shimmer wave across the filled bar.
        let shimmer_u = (self.elapsed * 0.78).fract();
        let sh_cx = body_l + shimmer_u * ((body_r - body_l) + 90.0) - 45.0;
        let sh_half = 42.0;
        let sh_l = (sh_cx - sh_half).max(body_l);
        let sh_r = (sh_cx + sh_half).min(body_r);
        if sh_r > sh_l + 2.0 {
            let sh_m = sh_cx.clamp(sh_l, sh_r);
            let zero = rgba(0xffffff, 0.0);
            let peak = rgba(0xffffff, 0.36);
            let shimmer = Mesh {
                vertices: vec![
                    Vertex::new2(vec3(sh_l, bar_y + 1.0, 0.0), Vec2::ZERO, zero),
                    Vertex::new2(vec3(sh_m, bar_y + 1.0, 0.0), Vec2::ZERO, peak),
                    Vertex::new2(vec3(sh_m, bar_y + bar_h - 1.0, 0.0), Vec2::ZERO, peak),
                    Vertex::new2(vec3(sh_l, bar_y + bar_h - 1.0, 0.0), Vec2::ZERO, zero),
                    Vertex::new2(vec3(sh_m, bar_y + 1.0, 0.0), Vec2::ZERO, peak),
                    Vertex::new2(vec3(sh_r, bar_y + 1.0, 0.0), Vec2::ZERO, zero),
                    Vertex::new2(vec3(sh_r, bar_y + bar_h - 1.0, 0.0), Vec2::ZERO, zero),
                    Vertex::new2(vec3(sh_m, bar_y + bar_h - 1.0, 0.0), Vec2::ZERO, peak),
                ],
                indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
                texture: None,
            };
            draw_mesh(&shimmer);
        }
        // Soft glowing spark at leading edge of progress bar.
        let pulse = 0.88 + 0.12 * (self.elapsed * TAU * 1.4).sin();
        draw_circle(body_r, bar_cy, 16.0 * pulse, rgba(accent, 0.18));
        draw_circle(body_r, bar_cy, 10.0 * pulse, rgba(0xffe7a8, 0.34));
        draw_circle(body_r, bar_cy, 4.8, rgba(0xfff8e2, 0.90));

        // Stage progress dots.
        let dots = self.stages.len().max(1);
        let dot_y = card_y + 92.0;
        for i in 0..dots {
            let dx = bar_x + 6.0 + i as f32 * 22.0;
            let (rad, col) = if i < self.stage_idx {
                (4.0, rgba(bar_c1, 0.95))
            } else if i == self.stage_idx {
                (5.2, Color::from_hex(accent))
            } else {
                (3.6, rgba(0x5f7494, 0.55))
            };
            draw_circle(dx, dot_y, rad, col);
        }
        let step_text = format!("阶段 {} / {}", (self.stage_idx + 1).min(dots), dots);
        draw_text_ex(
            &step_text,
            bar_x + dots as f32 * 22.0 + 10.0,
            dot_y + 5.0,
            TextParams {
                font: Some(&self.ui_font),
                font_size: 14,
                color: rgba(0x9fb8d4, 0.88),
                ..Default::default()
            },
        );

        // Divider + theme-specific rotating tip.
        draw_line(
            bar_x,
            card_y + 114.0,
            bar_x + inner_w,
            card_y + 114.0,
            1.0,
            rgba(0x7fd4e8, 0.18),
        );
        let tips = self.theme.tips();
        let tip_idx = ((self.elapsed / 3.4).floor() as usize) % tips.len();
        draw_text_ex(
            tips[tip_idx],
            bar_x,
            card_y + 140.0,
            TextParams {
                font: Some(&self.ui_font),
                font_size: 15,
                color: rgba(0xcbe0f2, 0.90),
                ..Default::default()
            },
        );
    }
}
