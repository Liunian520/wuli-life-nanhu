use super::*;
mod about;
mod fitting;
pub(super) use fitting::Fitting;
mod depot;
pub(super) use depot::Depot;

const SUN: u32 = 0xffcf68;
const NAVY: u32 = 0x092438;
const PALE: u32 = 0xdcecf1;
const LIBRARY_TITLE: &str = "图书馆攻防";
const MINT: u32 = 0x79f1c6;

impl Mission {
    fn name(self) -> &'static str {
        match self {
            Self::Defend => "守卫图书馆",
            Self::Extract => "单人搜打撤",
        }
    }
    fn active(g: &Game) -> Self {
        if g.raid.defending() {
            Self::Defend
        } else {
            Self::Extract
        }
    }
}

pub(super) struct Layout {
    scale: f32,
    origin: Vec2,
    w: f32,
    h: f32,
}
pub(super) fn update_badge_rect(l: &Layout) -> Rect {
    let right = l.local(pt(l.w - l.origin.x, 0.)).x;
    let w = 300.;
    Rect::new((right - w).max(360.), 42., w, 40.)
}
pub(super) fn notice_capsule_rect(l: &Layout) -> Option<Rect> {
    let right = l.local(pt(l.w - l.origin.x, 0.)).x;
    let w = 300.;
    let r = Rect::new((right - w).max(360.), 104., w, 54.);
    let visible = r.x + r.w <= l.local(pt(l.w, 0.)).x - 8. && r.x >= 495.;
    visible.then_some(r)
}
fn flush_cloud_glyphs(text: &str) {
    thread_local! {
        static SEEN_CLOUD: std::cell::RefCell<std::collections::HashSet<(char, u16)>> =
            Default::default();
    }
    let px = (36. * screen_dpi_scale()).ceil() as u16;
    let changed = SEEN_CLOUD.with_borrow_mut(|set| {
        let count = set.len();
        set.extend(text.chars().map(|ch| (ch, px)));
        set.len() != count
    });
    if changed {
        draw_rectangle(0., 0., 0., 0., BLANK);
        // SAFETY: called on the main render thread with no active backend borrow.
        unsafe {
            macroquad::window::get_internal_gl().flush();
        }
    }
}
fn wrap_lines_with(
    text: &str,
    max_width: f32,
    max_lines: usize,
    mut width_of: impl FnMut(&str) -> f32,
) -> Vec<String> {
    if max_lines == 0 {
        return Vec::new();
    }
    let paras: Vec<&str> = text
        .split('\n')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if paras.is_empty() {
        return Vec::new();
    }
    let fit_ellipsis = |mut line: String, width_of: &mut dyn FnMut(&str) -> f32| -> String {
        while !line.is_empty() && width_of(&format!("{line}…")) > max_width {
            line.pop();
        }
        format!("{line}…")
    };
    let mut lines = Vec::with_capacity(max_lines);
    for (p_idx, para) in paras.iter().enumerate() {
        let mut cur = String::new();
        for ch in para.chars() {
            let mut cand = cur.clone();
            cand.push(ch);
            if !cur.is_empty() && width_of(&cand) > max_width {
                if lines.len() + 1 == max_lines {
                    lines.push(fit_ellipsis(cur, &mut width_of));
                    return lines;
                }
                lines.push(std::mem::take(&mut cur));
                if ch != ' ' {
                    cur.push(ch);
                }
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            if lines.len() + 1 == max_lines && p_idx + 1 < paras.len() {
                lines.push(fit_ellipsis(cur, &mut width_of));
                return lines;
            }
            lines.push(cur);
            if lines.len() == max_lines {
                return lines;
            }
        }
    }
    lines
}
fn wrap_lines(font: &Font, text: &str, size: f32, max_width: f32, max_lines: usize) -> Vec<String> {
    wrap_lines_with(text, max_width, max_lines, |s| {
        measure_text(s, Some(font), 36, size / 36.).width
    })
}
fn notice_accent(icon: &str) -> u32 {
    match icon {
        "warning" | "warn" => 0xffb24c,
        "error" | "danger" | "urgent" => 0xff5c48,
        "success" => 0x5be3b6,
        _ => SUN,
    }
}
impl Layout {
    pub(super) fn new(page: Page) -> Self {
        Self::for_size(page, screen_width(), screen_height())
    }
    pub(super) fn for_size(page: Page, w: f32, h: f32) -> Self {
        // Keep the same transform for drawing, pointer input and nickname editing.
        let scale = (h / 720.).min(w / (page.width() + 80.));
        let margin = (w * 0.076).min(128. * scale);
        let margin = if page == About {
            margin.min((w - page.width() * scale) * 0.5)
        } else {
            margin
        };
        Self {
            scale,
            origin: pt(margin, (h - 720. * scale) * 0.5),
            w,
            h,
        }
    }
    pub(super) fn local(&self, p: Vec2) -> Vec2 {
        (p - self.origin) / self.scale
    }
    pub(super) fn point(&self, x: f32, y: f32) -> Vec2 {
        self.origin + pt(x, y) * self.scale
    }
    fn line(&self, a: Vec2, b: Vec2, width: f32, color: Color) {
        let (p, q) = (self.origin + a * self.scale, self.origin + b * self.scale);
        draw_line(p.x, p.y, q.x, q.y, width * self.scale, color);
    }
    fn ring(&self, p: Vec2, r: f32, weight: f32, color: Color) {
        let p = self.origin + p * self.scale;
        draw_circle_lines(p.x, p.y, r * self.scale, weight * self.scale * 1.28, color);
    }
    fn text(&self, font: &Font, s: &str, x: f32, y: f32, px: f32, col: Color) {
        let p = self.point(x, y);
        // A fixed raster size avoids allocating a new glyph set on every resize.
        text_width(font, s, 36);
        draw_text_ex(
            s,
            p.x,
            p.y,
            TextParams {
                font: Some(font),
                font_size: 36,
                font_scale: self.scale * px / 36.,
                color: col,
                ..Default::default()
            },
        );
    }
    fn body(&self) -> f32 {
        (11.5 / self.scale).clamp(18., 23.)
    }
    fn fit(&self, font: &Font, label: &str, at: Vec2, size: f32, width: f32, ink: Color) {
        let size = size.min(width * 36. / text_width(font, label, 36).max(1.));
        self.text(font, label, at.x, at.y, size, ink);
    }
    fn plate(&self, r: Rect, accent: Color) {
        self.rect(r, overlay::tint(0x061e31, 0.94));
        self.rect(Rect::new(r.x, r.y, 4., r.h), accent);
        self.rect(
            Rect::new(r.x + 4., r.y, r.w - 4., 1.5),
            overlay::tint(0xaccfde, 0.3),
        );
    }
    fn option(&self, r: Rect, active: bool) {
        self.tab(
            r,
            if active {
                c(SUN)
            } else {
                overlay::tint(0x061f32, 0.94)
            },
        );
        if active {
            self.line(pt(r.x + 3., r.y), pt(r.x - 6., r.y + r.h), 4., c(SUN));
            self.line(
                pt(r.x + 10., r.y + 1.),
                pt(r.x + r.w - 1., r.y + 1.),
                2.,
                c(0xffe9ac),
            );
        }
    }
    fn nickname(&self, font: &Font, s: &str, x: f32, y: f32, px: f32) {
        #[cfg(not(target_arch = "wasm32"))]
        self.text(font, s, x, y, px, WHITE);
        #[cfg(target_arch = "wasm32")]
        {
            // Browser system fonts cover Chinese names outside the bundled menu subset.
            let _ = font;
            #[link(wasm_import_module = "env")]
            unsafe extern "C" {
                fn nanhu_lb_raster(
                    ptr: *const u8,
                    len: usize,
                    out: *mut u8,
                    width: u32,
                    height: u32,
                );
            }
            thread_local! {
                static NAMES:std::cell::RefCell<std::collections::HashMap<String,Texture2D>>=Default::default();
            }
            NAMES.with_borrow_mut(|cache| {
                if cache.len() >= 48 {
                    cache.clear()
                }
                let texture = cache.entry(s.to_owned()).or_insert_with(|| {
                    let w = (s.chars().count() + 1) * 36;
                    let mut rgba = vec![0; w * 48 * 4];
                    // SAFETY: the bridge writes one RGBA buffer synchronously.
                    unsafe {
                        nanhu_lb_raster(s.as_ptr(), s.len(), rgba.as_mut_ptr(), w as u32, 48)
                    };
                    Texture2D::from_rgba8(w as u16, 48, &rgba)
                });
                let size = pt(texture.width(), 48.) * (self.scale * px / 36.);
                let at = self.point(x, y - px);
                draw_texture_ex(
                    texture,
                    at.x,
                    at.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(size),
                        ..Default::default()
                    },
                );
            })
        }
    }
    fn rect(&self, r: Rect, col: Color) {
        let p = self.point(r.x, r.y);
        draw_rectangle(p.x, p.y, r.w * self.scale, r.h * self.scale, col);
    }
    fn tab(&self, r: Rect, col: Color) {
        let slant = if r.w < 10. { 0. } else { 9. };
        let a = self.point(r.x + slant, r.y);
        let b = self.point(r.x + r.w, r.y);
        let c = self.point(r.x + r.w - slant, r.y + r.h);
        let d = self.point(r.x, r.y + r.h);
        draw_triangle(a, b, c, col);
        draw_triangle(a, c, d, col);
    }
    fn chevron(&self, x: f32, y: f32, dir: f32, col: Color) {
        for k in [-1., 1.] {
            self.line(pt(x - dir * 3., y + k * 6.), pt(x + dir * 3., y), 2.2, col);
        }
    }
    fn key(&self, font: &Font, txt: &str, x: f32, y: f32, w: f32) {
        let at = self.point(x, y);
        draw_rectangle_lines(
            at.x,
            at.y,
            w * self.scale,
            self.scale * 24.,
            2. * self.scale,
            c(0xd6e1de),
        );
        self.text(
            font,
            txt,
            x + (w - text_width(font, txt, 36) * 13. / 36.) * 0.5,
            y + 17.,
            13.,
            WHITE,
        );
    }
    fn icon(&self, id: usize, x: f32, y: f32, col: Color) {
        let o = pt(x, y);
        let stroke = |x1, y1, x2, y2| self.line(o + pt(x1, y1), o + pt(x2, y2), 1.85, col);
        match id {
            0 => {
                self.ring(o, 10., 1.6, col);
                let [a, b, d, e] = [pt(-5., 6.), pt(-1.7, -1.7), pt(5., -6.), pt(1.7, 1.7)]
                    .map(|p| self.origin + (o + p) * self.scale);
                draw_triangle(a, b, d, col);
                draw_triangle(a, d, e, col);
            }
            1 => {
                stroke(-7., 10., -7., -10.);
                for y in [-9., 1.] {
                    stroke(-7., y, -1., y - 1.);
                    stroke(-1., y - 1., 4., y + 1.);
                    stroke(4., y + 1., 10., y);
                }
                stroke(9., -9., 9., 1.);
            }
            2 => {
                for (i, t) in [-4., 4., -2.].into_iter().enumerate() {
                    let y = i as f32 * 7. - 7.;
                    stroke(-10., y, t - 2., y);
                    self.ring(o + pt(t, y), 2.25, 1.6, col);
                    stroke(t + 2., y, 10., y);
                }
            }
            3 => {
                for k in [-1., 1.] {
                    stroke(0., -6., k * 5., -8.);
                    stroke(k * 5., -8., k * 10., -8.);
                    stroke(k * 10., -8., k * 10., 7.);
                    stroke(k * 10., 7., k * 5., 7.);
                    stroke(k * 5., 7., 0., 9.);
                }
                stroke(0., -6., 0., 9.);
            }
            4 => {
                for i in 0..24 {
                    let angle = |n: i32| 0.54 + (TAU - 1.08) * n as f32 / 24.;
                    self.line(o + dir(angle(i)) * 9., o + dir(angle(i + 1)) * 9., 2., col);
                }
                stroke(0., -11., 0., 0.);
            }
            10 => {
                self.ring(o, 10., 1.65, col);
                stroke(0., -1., 0., 6.);
                stroke(-2., -1., 0., -1.);
                stroke(-2., 6., 2., 6.);
                let p = self.origin + (o + pt(0., -5.)) * self.scale;
                draw_circle(p.x, p.y, 1.5 * self.scale, col);
            }
            8 => {
                stroke(0., -10., 0., 4.);
                for sign in [-1., 1.] {
                    stroke(0., 4., sign * 6., -2.);
                    stroke(sign * 9., 4., sign * 9., 9.);
                }
                stroke(-9., 9., 9., 9.);
            }
            7 => {
                // Isometric building block
                for sign in [-1., 1.] {
                    stroke(0., -11., sign * 10., -6.);
                    stroke(sign * 10., -6., 0., -1.);
                    stroke(sign * 10., -6., sign * 10., 5.);
                    stroke(sign * 10., 5., 0., 10.);
                }
                stroke(0., -1., 0., 10.);
            }
            6 => {
                // Trophy icon for Leaderboard
                stroke(-6., -8., 6., -8.);
                stroke(-6., -8., -5., -1.);
                stroke(6., -8., 5., -1.);
                stroke(-5., -1., 0., 2.);
                stroke(5., -1., 0., 2.);
                stroke(0., 2., 0., 8.);
                stroke(-5., 8., 5., 8.);
            }
            11 => {
                // Doorway and outward arrow for the extraction route.
                stroke(-9., -9., -9., 9.);
                for k in [-1., 1.] {
                    stroke(-9., 9. * k, 2., 9. * k);
                    stroke(2., 9. * k, 2., 5. * k);
                    stroke(6., 4. * k, 10., 0.);
                }
                stroke(-4., 0., 10., 0.);
            }
            9 => {
                // Shield with an open book at its centre.
                for side in [-1., 1.] {
                    stroke(0., -11., side * 9., -8.);
                    stroke(side * 9., -8., side * 8., 3.);
                    stroke(side * 8., 3., side * 5., 7.);
                    stroke(side * 5., 7., 0., 10.);
                    stroke(0., -1., side * 5., -4.);
                }
                stroke(0., -1., 0., 4.);
            }
            _ => {
                stroke(-10., 0., 0., -9.);
                stroke(0., -9., 10., 0.);
                stroke(-7., -2., -7., 8.);
                stroke(7., -2., 7., 8.);
                stroke(-7., 8., 7., 8.);
            }
        }
    }
}

fn shade_edge(w: f32, h: f32, left: Color, right: Color, bottom: bool) {
    let points = [Vec2::ZERO, pt(w, 0.), pt(w, h), pt(0., h)];
    let vertices = points
        .into_iter()
        .map(|p| {
            Vertex::new2(
                p.extend(0.),
                Vec2::ZERO,
                if (if bottom { p.y } else { p.x }) == 0. {
                    left
                } else {
                    right
                },
            )
        })
        .collect();
    draw_mesh(&Mesh {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
}

impl Menu {
    fn background(&self, l: &Layout) {
        let (w, h) = (l.w, l.h);
        let scale = (w / self.art.width()).max(h / self.art.height());
        let size = pt(self.art.width(), self.art.height()) * scale;
        draw_texture_ex(
            &self.art,
            (w - size.x) * 0.63,
            (h - size.y) * 0.55,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
        let wash = |a| Color::new(0.012, 0.09, 0.145, a);
        let panel = !matches!(self.page, Title | Pause);
        let width = (l.origin.x + l.scale * if panel { 940. } else { 720. }).max(w * 0.55);
        shade_edge(
            width,
            h,
            wash(if panel { 1. } else { 0.96 }),
            wash(0.),
            false,
        );
        if panel {
            shade_edge(width * 0.91, h, wash(0.89), wash(0.), false);
        }
        shade_edge(w, h, wash(0.), wash(0.14), true);
        // The sloping shadow keeps the keyboard prompts readable on bright paving.
        let a = l.point(-200., 597.);
        let b = l.point(535., 597.);
        let end = h.max(a.y + 2.);
        let corners = [(a, 0.), (b, 0.), (pt(b.x, end), 0.), (pt(a.x, end), 0.93)];
        draw_mesh(&Mesh {
            vertices: corners
                .into_iter()
                .map(|(p, alpha)| Vertex::new2(p.extend(0.), Vec2::ZERO, wash(alpha)))
                .collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
    }

    fn summer(&self, l: &Layout, calm: bool) {
        // The library and the e-bike are a single in-engine render. Only the
        // dust in the sunbeam moves, keeping the scene idle on the title page.
        let time = if calm {
            0.
        } else {
            (get_time() % 3600.) as f32
        };
        let (w, h) = (l.w, l.h);
        let center = pt(w * 0.86, -h * 0.09);
        let mut vertices = vec![Vertex::new2(
            center.extend(0.),
            Vec2::ZERO,
            Color::new(1., 0.89, 0.59, 0.4),
        )];
        let mut indices = Vec::new();
        for i in 0..=36u16 {
            let p = center + dir(i as f32 * TAU / 36.) * h * 0.73;
            vertices.push(Vertex::new2(
                p.extend(0.),
                Vec2::ZERO,
                Color::new(1., 0.89, 0.59, 0.),
            ));
            if i > 0 {
                indices.extend([0, i, i + 1]);
            }
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: None,
        });
        for i in 0..40 {
            let seed = i as f32 * 15.37;
            let depth = 0.55 + 0.45 * seed.cos();
            let t = time * (0.26 + depth * 0.48) + seed;
            let x =
                (0.31 + (seed * 0.18 + time * 0.007).rem_euclid(0.7)) * w + 17. * t.sin() * l.scale;
            let y =
                ((seed * 0.159 - time * 0.012).rem_euclid(1.1) - 0.05) * h + 9. * (0.81 * t).cos();
            let glow = (0.35 + 0.34 * t.cos()) * depth;
            let r = l.scale * (0.6 + depth * 1.6);
            draw_circle(x, y, 2.3 * r, Color::new(1., 0.9, 0.52, glow * 0.16));
            draw_circle(x, y, r, Color::new(1., 0.96, 0.73, glow));
        }
    }

    fn school(&self, l: &Layout, font: &Font) {
        #[cfg(local_marks)]
        {
            let p = l.point(3., 42.);
            draw_texture_ex(
                &self.signature,
                p.x,
                p.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(pt(212., 42.9) * l.scale),
                    ..Default::default()
                },
            );
        }
        #[cfg(not(local_marks))]
        l.text(font, "武汉理工大学", 3., 75., 31., WHITE);
        l.line(
            pt(232., 49.),
            pt(232., 79.),
            1.,
            Color::new(1., 1., 1., 0.5),
        );
        l.text(font, "南 湖 校 区", 250., 70., 17., WHITE);
    }

    fn heading(&self, l: &Layout, font: &Font, g: &Game, paused_for_focus: bool) {
        if self.page == Title {
            let brush = |text: &str, x: f32, y: f32, size: f32, ink: Color| {
                let p = l.point(x, y);
                text_width(&self.title, text, 148);
                for (dy, color) in [(3., Color::new(0., 0.07, 0.12, 0.4)), (0., ink)] {
                    draw_text_ex(
                        text,
                        p.x,
                        p.y + dy * l.scale,
                        TextParams {
                            font: Some(&self.title),
                            font_size: 148,
                            font_scale: size / 148. * l.scale,
                            rotation: -0.052,
                            color,
                            ..Default::default()
                        },
                    );
                }
            };
            brush("武理人生", -6., 224., 88., c(0xfffcf1));
            // Echo the vertical gold seal on the web loading screen.
            let gold = c(0xffdf96);
            let corner = l.point(357., 129.);
            let seal = Rect::new(corner.x, corner.y, 45. * l.scale, 87. * l.scale);
            overlay::rounded(seal, 7. * l.scale, gold);
            overlay::rounded(
                Rect::new(
                    corner.x + 1.8 * l.scale,
                    corner.y + 1.8 * l.scale,
                    41.4 * l.scale,
                    83.4 * l.scale,
                ),
                5. * l.scale,
                c(0x103144),
            );
            brush("南", 361., 168., 37., gold);
            brush("湖", 361., 207., 37., gold);
            l.line(pt(4., 254.), pt(46., 254.), 1.6, c(SUN));
            l.text(
                font,
                "厚 德 博 学     追 求 卓 越",
                60.,
                260.,
                18.,
                c(0xffe2a0),
            );
            l.line(pt(284., 254.), pt(326., 254.), 1.6, c(SUN));
            return;
        }
        let name = match self.page {
            About => "关于项目",
            Settings => "游戏设置",
            Modes(_) => "选择模式",
            Circuits => "武理飞车",
            Notice(_, mode) => mode.label(),
            Extraction => LIBRARY_TITLE,
            Majors => "选择专业",
            Update => "版本更新",
            Leaderboard if leaderboard::local_board() => "本地测试榜",
            Leaderboard => "云端排行榜",
            Guide => "操作指南",
            Pause => "游戏暂停",
            Return => "返回主菜单？",
            Exit => "退出游戏？",
            Title | Workshop(_) => unreachable!(),
        };
        let y = match self.page {
            Pause => 226.,
            Return | Exit => 296.,
            _ => 148.,
        };
        if self.page == Pause {
            l.text(font, name, 0., y, 62., WHITE);
        } else {
            let icon = match self.page {
                About => 10,
                Extraction => 9,
                Settings => 2,
                Guide | Notice(..) => 3,
                Leaderboard => 6,
                Majors => 7,
                Exit => 4,
                Update => 8,
                Return => 5,
                _ => 0,
            };
            let tint = if matches!(self.page, Return | Exit) {
                0xffb28d
            } else {
                SUN
            };
            l.tab(Rect::new(0., y - 38., 51., 43.), c(tint));
            l.icon(icon, 25., y - 16., c(NAVY));
            l.text(font, name, 64., y, 38., WHITE);
            let start = 82. + text_width(font, name, 36) * 38. / 36.;
            if start + 30. < self.page.width() {
                l.line(
                    pt(start, y - 14.),
                    pt(self.page.width() - 8., y - 14.),
                    1.5,
                    overlay::tint(tint, 0.6),
                );
                l.ring(pt(self.page.width() - 4., y - 14.), 3., 1.6, c(tint));
            }
        }
        if self.page == Pause {
            let reason = if paused_for_focus {
                "切出游戏窗口，已自动暂停"
            } else {
                "进度已暂停"
            };
            let mode = if g.mode == PlayMode::Invasion && g.raid.extracting() {
                Mission::active(g).name()
            } else {
                g.mode.label()
            };
            l.text(
                font,
                &format!("{mode}    /    {reason}"),
                3.,
                266.,
                18.,
                c(SUN),
            );
        }
    }
    fn button(&self, l: &Layout, font: &Font, i: usize, name: &str, icon: Option<usize>) {
        let r = self.menu_row(i);
        let y = r.y + r.h * 0.5;
        let focus = i == self.selected;
        let ink = if focus {
            c(NAVY)
        } else if icon == Some(7) {
            c(0x82f7d7)
        } else {
            WHITE
        };
        let active = if focus {
            traversal::ease(self.glow) * 6.
        } else {
            0.
        };
        if let Some(id) = icon {
            let arrow = r.x + r.w - 36. + active;
            let line = if focus { NAVY } else { 0xb5e5e7 };
            l.option(r, focus);
            if focus {
                l.chevron(arrow - 9., y, 1., overlay::tint(NAVY, 0.42));
            }
            l.chevron(
                arrow,
                y,
                1.,
                if focus { ink } else { overlay::tint(line, 0.6) },
            );
            let x = r.x + 55. + active;
            l.line(
                pt(x, y - 10.),
                pt(x, y + 10.),
                1.3,
                overlay::tint(line, 0.32),
            );
            l.icon(id, r.x + 31. + active, y, ink);
            let size = if l.scale < 0.75 { 26. } else { 23. };
            l.text(font, name, r.x + 72. + active, y + size * 0.35, size, ink);
        } else {
            l.option(r, focus);
            let back = matches!(name, "返回" | "取消" | "重选模式");
            let size = l
                .body()
                .max(20.)
                .min((r.w - 48.) * 36. / text_width(font, name, 36).max(1.));
            let cx = if back { r.x + 26. } else { r.x + r.w - 26. };
            let arrow = if focus { ink } else { c(0x9fc6ce) };
            l.chevron(cx, y, if back { -1. } else { 1. }, arrow);
            l.text(
                font,
                name,
                r.x + if back { 44. } else { 20. },
                y + size * 0.36,
                size,
                ink,
            );
        }
    }
    fn settings(
        &self,
        l: &Layout,
        font: &Font,
        g: &Game,
        controls: &controls::Controls,
        music: &music::Music,
    ) {
        let touch = controls::touch_screen();
        for (i, name) in [
            "音量",
            "背景音乐",
            "默认视角",
            "镜头跟随",
            if touch {
                "镜头灵敏度"
            } else {
                "鼠标灵敏度"
            },
            "镜头动态",
            "画质与阴影",
            "FPS 上限",
        ]
        .iter()
        .enumerate()
        {
            let r = Settings.row(i);
            let y = r.y + r.h * 0.5;
            let focus = i == self.selected;
            let ink = if focus { c(NAVY) } else { WHITE };
            let tint = if focus { ink } else { c(0x84ecd6) };
            let size = l.body().max(20.);
            l.rect(
                r,
                if focus {
                    c(SUN)
                } else {
                    overlay::tint(0x071f32, 0.93)
                },
            );
            if focus {
                l.rect(Rect::new(-7., r.y, 4., r.h), c(SUN));
            }
            l.text(font, name, 17., y + size * 0.35, size, ink);
            let (v, bar) = options::current(g, controls, music, i);
            if let Some(t) = bar {
                let knob = 175. + 160. * t;
                l.line(
                    pt(175., y),
                    pt(335., y),
                    5.,
                    if focus { c(0xd1a951) } else { c(0x436073) },
                );
                if t > 0. {
                    l.line(pt(175., y), pt(knob, y), 5., tint);
                }
                let p = l.point(knob, y);
                draw_circle(p.x, p.y, 8. * l.scale, tint);
                draw_circle(p.x, p.y, 3. * l.scale, if focus { c(SUN) } else { c(NAVY) });
            }
            let (cx, span, arrow) = if bar.is_some() {
                (399., 88., 152.)
            } else {
                (374., 136., 291.)
            };
            l.chevron(arrow, y, -1., tint);
            l.chevron(458., y, 1., tint);
            let units = text_width(font, &v, 36).max(1.) / 36.;
            let px = size.min(span / units);
            l.text(font, &v, cx - units * px * 0.5, y + px * 0.35, px, tint);
        }
        let hint = if self.saved.pending() {
            "设置尚未保存，正在自动重试"
        } else {
            match self.selected {
                0 if touch => "拖动滑块调节音量，滑到最左侧静音    上限 30%",
                0 => "P 静音    [  ] 调节音乐与骑行音效    上限 30%",
                1 if touch => "点左右箭头切换背景音乐",
                1 => "用左右键切换，漫游时也可按 \\ 键",
                2 if touch => "漫游时点视角切换第一人称与第三人称",
                2 => "F1 可在漫游时随时切换视角",
                3 => "自动跟随时，镜头会转向行进方向",
                4 if touch => "拖动滑块，或点左右箭头微调",
                4 => "拖动滑块，或按左右方向键微调",
                5 => "轻柔模式只减弱镜头晃动，保留车轮和悬挂反馈",
                6 => "流畅模式关闭动态阴影、水面倒影和实时后视镜",
                7 => "左右切换 91 / 78 / 67 / 13 FPS，不改变画质",
                8 | 9 if touch => "点按切换，选自动可恢复天气或时段变化",
                8 | 9 => "Shift+F4 时段    F8 天气    选自动恢复变化",
                10 => "查看操作说明",
                11 => "恢复初始设置，保留校园徽章和挑战纪录",
                _ => "设置自动保存到本机",
            }
        };
        let accent = if self.saved.pending() {
            c(0xffac89)
        } else {
            c(PALE)
        };
        l.plate(Rect::new(0., 628., 480., 26.), accent);
        l.fit(font, hint, pt(14., 647.), l.body() - 1., 454., accent);
        let mode = |weather| {
            if g.automatic(weather) {
                "自动 / "
            } else {
                ""
            }
        };
        self.button(
            l,
            font,
            8,
            &format!("时段  {}{}", mode(false), g.hour_label()),
            None,
        );
        self.button(
            l,
            font,
            9,
            &format!("天气  {}{}", mode(true), g.weather.label()),
            None,
        );
        self.button(l, font, 10, "操作指南", None);
        self.button(l, font, 11, "恢复默认", None);
        self.button(l, font, 12, "返回", None);
    }
    fn modes(&self, l: &Layout, font: &Font, route: Option<usize>) {
        let activity = route.map_or("南湖校区", |i| workshop::CAMPUS[i].0);
        l.text(
            font,
            &format!("{activity}    /    本轮游玩规则"),
            2.,
            181.,
            l.body(),
            c(PALE),
        );
        for (i, (title, first, second, icon)) in [
            (
                PlayMode::Sightseeing.label(),
                "散步、骑行、拍照，安静逛校园。",
                "关闭攻击和碰撞伤害，保留建筑与路面碰撞。",
                0,
            ),
            (
                PlayMode::Daily.label(),
                "保留原有互动、碰撞、设施损坏与追捕。",
                "留意路上的师生和小动物，靠近时请减速。",
                5,
            ),
            (
                PlayMode::Invasion.label(),
                "巨型奶蛙突袭全南湖校区 14 处建筑！",
                "高机动跃迁、蛙潮与同化同学，80 专业联动保卫南湖。",
                1,
            ),
            (
                LIBRARY_TITLE,
                "空降博学广场，夺回图书馆，挡住奶蛙的反攻。",
                "也可选择单人搜打撤，在 8 分钟内带着物资撤离。",
                9,
            ),
            (
                PlayMode::Race.label(),
                "六条校园赛道，第一人称驾驶，挑战最佳圈速。",
                "通过全部计时门，连续完成三圈。",
                0,
            ),
        ]
        .into_iter()
        .take(self.page.count() - 1)
        .enumerate()
        {
            let r = self.page.row(i);
            let active = self.selected == i;
            let ink = if active { c(NAVY) } else { WHITE };
            let accent = if active { ink } else { c(SUN) };
            // Keep the mode titles legible on a landscape phone.
            if route.is_none() {
                l.option(r, active);
                let cy = r.y + r.h * 0.5;
                l.icon(icon, 27., cy, accent);
                l.fit(font, title, pt(53., cy + 7.), 22., 125., ink);
                let summary = match i {
                    0 => "自由漫游，关闭攻击与碰撞伤害。",
                    1 => "校园互动、设施损坏与追捕。",
                    2 => "选择专业，与同学一起守卫南湖。",
                    3 => "守卫图书馆或单人搜打撤。",
                    4 => "六条赛道，分别排名。",
                    _ => first,
                };
                l.fit(
                    font,
                    summary,
                    pt(187., cy + 6.),
                    18.,
                    360.,
                    if active { ink } else { c(PALE) },
                );
                l.chevron(r.w - 25., cy, 1., accent);
                continue;
            }
            let compact = r.h < 96.;
            l.option(r, active);
            let cy = r.y + if compact { 19. } else { 25. };
            l.icon(icon, 34., cy, accent);
            l.chevron(r.w - 34., cy, 1., accent);
            l.text(
                font,
                title,
                60.,
                r.y + if compact { 24. } else { 33. },
                if compact { 20. } else { 25. },
                ink,
            );
            let size = if compact {
                (r.h / 4.).min(17.)
            } else {
                l.body().max(19.)
            };
            let detail = if active { ink } else { c(PALE) };
            l.fit(
                font,
                first,
                pt(25., r.y + if compact { r.h * 0.64 } else { 66. }),
                size,
                r.w - 54.,
                ink,
            );
            l.fit(
                font,
                second,
                pt(25., r.y + if compact { r.h - 7. } else { 94. }),
                size,
                r.w - 54.,
                detail,
            );
        }
        let hint = if route.is_some() {
            "两种模式都能完成校园挑战。返回工坊可重新选择路线。"
        } else {
            "守卫图书馆不损失装备，搜打撤需安全撤离才能带回装备。"
        };
        let y = if route.is_some() { 451. } else { 563. };
        l.fit(font, hint, pt(3., y), l.body() - 1., 590., c(PALE));
        self.button(l, font, self.page.count() - 1, "返回", None);
    }
    fn circuits(&self, l: &Layout, font: &Font) {
        l.fit(
            font,
            "经典赛  /  三圈含罚时",
            pt(2., 178.),
            18.,
            235.,
            c(PALE),
        );
        l.fit(
            font,
            "加长挑战  /  三圈含罚时",
            pt(307., 178.),
            18.,
            230.,
            c(PALE),
        );
        for i in 0..race::COURSES {
            let t = race::track(i);
            let r = self.page.row(i);
            let active = i == self.selected;
            let ink = if active { c(NAVY) } else { WHITE };
            let accent = if active { ink } else { c(SUN) };
            l.option(r, active);
            let mid = pt(r.x + 36., r.y + r.h * 0.5);
            let lo = t.pts.iter().copied().reduce(Vec2::min).unwrap();
            let hi = t.pts.iter().copied().reduce(Vec2::max).unwrap();
            let map = |p: Vec2| mid + (p - (lo + hi) * 0.5) * (51. / (hi - lo).max_element());
            for j in 0..t.pts.len() {
                l.line(
                    map(t.pts[j]),
                    map(t.pts[(j + 1) % t.pts.len()]),
                    2.7,
                    accent,
                );
            }
            let pin = map(t.gates[0].at);
            l.rect(
                Rect::new(pin.x - 3., pin.y - 3., 6., 6.),
                if active { WHITE } else { c(0x60ead0) },
            );
            let distance: f32 = (0..t.pts.len()).map(|j| race::leg(t, j).3).sum();
            l.fit(
                font,
                &format!("{}  {}", i + 1, t.name),
                pt(r.x + 73., r.y + 36.),
                23.,
                152.,
                ink,
            );
            l.fit(
                font,
                &format!("{:.2} km   /   {} 门", distance * 0.001, t.gates.len()),
                pt(r.x + 73., r.y + 65.),
                17.,
                153.,
                if active {
                    ink
                } else if i >= race::TRACKS.len() {
                    c(0x60ead0)
                } else {
                    c(PALE)
                },
            );
            let rank = i + race::COURSES;
            let area = self.page.row(rank);
            let focused = self.selected == rank;
            l.option(area, focused);
            let tint = if focused { c(NAVY) } else { c(SUN) };
            l.icon(6, area.center().x, mid.y - 14., tint);
            l.fit(font, "排行", pt(area.x + 9., mid.y + 25.), 19., 38., tint);
        }
        let tips = if controls::touch_screen() {
            [
                "左手控制方向，右手加速、倒车或拉手刹。",
                "加长路线连续无碰撞过三门补一次氮气。复位罚时 3 秒。",
            ]
        } else {
            [
                "W 加速    S 制动与倒车    A / D 转向    空格 手刹    Shift 氮气",
                "1–3 经典    4–6 加长    B 本赛道榜    F 复位 +3 秒    R 重开    Esc 暂停",
            ]
        };
        for (i, tip) in tips.iter().enumerate() {
            l.fit(font, tip, pt(2., 517. + i as f32 * 29.), 18., 593., c(PALE));
        }
        self.button(l, font, self.page.count() - 1, "返回", None);
    }
    fn mission_picker(&self, l: &Layout, font: &Font) {
        for mission in Mission::ALL {
            let r = mission.tab();
            let (icon, key) = match mission {
                Mission::Defend => (9, "Q"),
                Mission::Extract => (11, "E"),
            };
            let selected = mission == self.mission;
            let ink = if selected { c(MINT) } else { c(PALE) };
            l.rect(r, c(if selected { 0x13434b } else { 0x122e43 }));
            if selected {
                l.rect(Rect::new(r.x, r.y + r.h - 3., r.w, 3.), ink);
            }
            let y = r.center().y;
            l.icon(icon, r.x + 28., y, ink);
            l.text(font, mission.name(), r.x + 53., y + 7., 20., ink);
            if !controls::touch_screen() {
                l.key(font, key, r.x + 190., y - 12., 26.);
            }
        }
    }
    fn extraction(&self, l: &Layout, font: &Font, g: &Game) {
        let guide = self.page == Guide;
        let mission = if guide {
            let current = Mission::active(g);
            l.text(font, current.name(), 3., 205., 22., c(SUN));
            current
        } else {
            self.mission_picker(l, font);
            self.mission
        };
        let defense = mission == Mission::Defend;
        let touch = controls::touch_screen();
        l.rect(
            Rect::new(0., 224., 486., 305.),
            Color::new(0.03, 0.13, 0.2, 0.94),
        );
        let orders = match mission {
            Mission::Defend => [
                ("空降夺馆", "第一波先攻入图书馆，清除馆内奶蛙。"),
                ("守住入口", "无限波次，每五波有首领，过首波可上榜。"),
                (
                    "整备阶段",
                    if touch {
                        "波间选强化、布防，可主动结算。"
                    } else {
                        "俯视布防，回车开波，也可结算。"
                    },
                ),
            ],
            Mission::Extract => [
                ("限时 8 分钟", "击败至少 3 只奶蛙，拾取至少 1 个掉落包。"),
                (
                    "搜集物资",
                    if touch {
                        "靠近自动拾取，蓝箱可补给。点「地图」查看。"
                    } else {
                        "靠近自动拾取，蓝箱可补给。按 M 查看地图。"
                    },
                ),
                ("安全撤离", "在绿色区域停留 4 秒，受伤或离开会中断。"),
            ],
        };
        if defense && !guide {
            for (relaxed, key, label) in [
                (false, "1", "标准   双路齐攻"),
                (true, "2", "轻松   双路错峰"),
            ] {
                let rect = pace_button(relaxed);
                let active = self.relaxed == relaxed;
                let ink = if active { c(MINT) } else { c(PALE) };
                l.rect(rect, c(if active { 0x15504f } else { 0x1b374e }));
                if active {
                    l.rect(Rect::new(rect.x, rect.y, 4., rect.h), ink);
                }
                l.text(
                    font,
                    label,
                    rect.x + if touch { 41. } else { 20. },
                    rect.y + 30.,
                    18.,
                    ink,
                );
                if !touch {
                    l.key(font, key, rect.x + 169., rect.y + 11., 24.);
                }
            }
            let plan = if self.relaxed {
                "先夺馆，再轮流守两路。每波预告哪边先来。"
            } else {
                "先夺馆，再同时守两路。每五波迎战首领。"
            };
            l.text(font, plan, 24., 308., 16., WHITE);
        } else {
            for (i, (label, order)) in orders.into_iter().enumerate() {
                let y = 253. + i as f32 * if guide { 36. } else { 27. };
                l.text(font, label, 24., y, 16., c(SUN));
                l.text(font, order, 117., y, 16., WHITE);
            }
        }
        let replacing =
            !guide && defense && g.guard.wave.is_some() && self.replace_until > get_time();
        let (policy, ink) = if replacing {
            ("再次确认将替换守馆存档，已入仓余额保留。", 0xffb78d)
        } else if (defense || g.guard.wallet_pending()) && !guide && g.guard.warning() {
            (
                if g.guard.unavailable {
                    "存档不可用或已在其他窗口更新，请重新打开。"
                } else {
                    "存档写入失败，正在重试。"
                },
                0xffb78d,
            )
        } else if defense && !guide {
            ("捡包 20 秒，整备存档入仓。与搜打撤共用余额。", MINT)
        } else if defense {
            ("无需搜集物资，失败也保留装备和已得奖励。", MINT)
        } else {
            ("撤离可带回物资，失败会损失带入的装备，刀保留。", 0xffb78d)
        };
        let divider = if guide { 385. } else { 353. };
        l.text(font, policy, 24., divider - 16., 16., c(ink));
        l.line(pt(24., divider), pt(460., divider), 1., c(0x426075));
        let instructions = if touch {
            [
                "左手摇杆移动，右手滑动转向，按住下蹲可蹲行。",
                "点「装备」切换或检视，点「急救」使用急救包。",
                "轻点跳跃，前进时按住跳跃可翻越矮障碍。",
            ]
        } else {
            [
                "WASD 移动   Shift 跑   C/Ctrl 蹲   左键开火   按住右键瞄准",
                "1 主武器   2 狙击   3 刀   F 检视   R 换弹   H 急救   F1 视角",
                "轻按空格跳跃，前进时按住空格翻越矮障碍。",
            ]
        };
        if defense && !guide {
            let [resume, scores] = guard_actions();
            let active = g.guard.wave.is_some() && !g.guard.warning();
            let best = if self.relaxed {
                g.lb.relaxed_best
            } else {
                g.lb.defense_best
            };
            l.rect(resume, c(if active { MINT } else { 0x172f41 }));
            let text = if let Some(w) = g.guard.wave.filter(|_| active) {
                format!(
                    "继续守馆  ·  {} {} 波{}",
                    if g.guard.relaxed { "轻松" } else { "标准" },
                    w,
                    if touch { "" } else { "   C" }
                )
            } else if best > 0 {
                format!("本机最佳    {} 波", best)
            } else {
                "暂无守馆存档".into()
            };
            l.fit(
                font,
                &text,
                pt(40., 396.),
                18.,
                236.,
                c(if active { NAVY } else { PALE }),
            );
            l.rect(scores, c(0x26455b));
            l.text(
                font,
                match (self.relaxed, touch) {
                    (true, true) => "轻松守馆榜",
                    (true, false) => "轻松榜    L",
                    (false, true) => "标准守馆榜",
                    (false, false) => "标准榜    L",
                },
                331.,
                396.,
                18.,
                c(SUN),
            );
        } else {
            for (i, line) in instructions.into_iter().enumerate() {
                let y = if guide {
                    426. + i as f32 * 34.
                } else {
                    375. + i as f32 * 22.
                };
                l.text(font, line, 24., y, 16., WHITE);
            }
        }
        if guide {
            self.button(l, font, 0, "返回", None);
        } else {
            self.drop_picker(l, font);
            self.button(
                l,
                font,
                0,
                if replacing {
                    "确认重开"
                } else if defense && g.guard.wave.is_some() {
                    "重新空降"
                } else if defense {
                    "空降夺馆"
                } else {
                    "开始突围"
                },
                None,
            );
            self.button(
                l,
                font,
                1,
                if touch {
                    "仓库商店"
                } else {
                    "仓库商店  B"
                },
                None,
            );
            self.button(l, font, 2, "返回", None);
            let bag = if defense {
                g.store.defense_bag()
            } else {
                g.store.bag()
            };
            let gun = |i: usize| {
                let Some(id) = bag.guns[i] else {
                    return "空位".to_owned();
                };
                let prefix = if defense && g.store.bag().guns[i] != Some(id) {
                    "借用 "
                } else {
                    ""
                };
                format!(
                    "{prefix}{} {}发",
                    crate::armory::GUNS[id].name,
                    bag.supplies[i]
                )
            };
            l.rect(
                Rect::new(0., 613., 486., 36.),
                Color::new(0.025, 0.11, 0.17, 0.91),
            );
            let summary = format!(
                "{}   /   {}   /   {}    急救 ×{}    余额 {}",
                gun(0),
                gun(1),
                crate::armory::KNIVES[bag.blade as usize],
                bag.supplies[2],
                g.extraction_bank
            );
            let summary = if bag.guns == [None, None] {
                format!(
                    "仅带刀出发   /   {}    缺枪或弹药可按 B 补充",
                    crate::armory::KNIVES[bag.blade as usize]
                )
            } else {
                summary
            };
            let px = (453. * 36. / text_width(font, &summary, 36)).min(16.);
            l.text(font, &summary, 14., 637., px, c(0xa7efdc));
        }
    }
    fn drop_picker(&self, l: &Layout, font: &Font) {
        l.text(font, "索降点", 24., 446., 19., c(SUN));
        let hint = if controls::touch_screen() {
            "点选位置"
        } else {
            "A / D 或左右方向键切换"
        };
        l.text(font, hint, 101., 446., 15., c(PALE));
        for (i, name) in invasion::DROP_NAMES.into_iter().enumerate() {
            let r = drop_rect(i);
            let chosen = self.drop_index == i;
            let ink = if chosen { c(NAVY) } else { c(PALE) };
            l.rect(r, if chosen { c(0x79f1c6) } else { c(0x1c3c50) });
            let y = r.center().y;
            let x = r.x + (r.w - text_width(font, name, 36) * 0.5 - 24.) * 0.5;
            l.ring(pt(x + 7., y), 7., 1.5, ink);
            if chosen {
                let p = l.point(x + 7., y);
                draw_circle(p.x, p.y, 3.5 * l.scale, ink);
            }
            l.text(font, name, x + 24., y + 6., 18., ink);
        }
    }
    fn notice(&self, l: &Layout, font: &Font, mode: PlayMode) {
        let lines = match mode {
            PlayMode::Sightseeing => [
                "人物和动物可以相互穿过，车辆遇到他们也不会碰撞。",
                "车辆可以穿过路锥、活动路障和长椅，设施不会受损。",
                "建筑和围栏仍会挡路，骑过减速带依然会颠簸。",
            ],
            PlayMode::Invasion => [
                "全南湖校区 14 处地标建筑防卫战，共用真实校园与载具。",
                "80 个专业任选，高机动奶蛙会跃迁突袭、召唤蛙潮与同化同学。",
                if controls::touch_screen() {
                    "点开镜切换视角，按住攻击时可滑动转向。"
                } else {
                    "1/2 切枪，3 切刀，R 换弹，右键开镜，4-9 支援，E/Q 技能。"
                },
            ],
            PlayMode::Race | PlayMode::Daily => [
                "本模式包含虚构的冲突、受伤和追捕情节。",
                "攻击或驾车撞到行人会造成伤害，并可能引发追捕。",
                "车辆也可能损坏设施。请勿在现实中模仿危险行为。",
            ],
        };
        let touch = controls::touch_screen();
        let size = l.body().max(19.);
        l.plate(Rect::new(0., 182., 600., 195.), c(SUN));
        l.text(font, "本轮说明", 24., 220., 24., c(SUN));
        for (i, text) in lines.iter().enumerate() {
            let y = 261. + i as f32 * 43.;
            l.ring(pt(29., y - 7.), 4., 2., c(SUN));
            l.fit(font, text, pt(48., y), size, 534., WHITE);
        }
        let mint = c(0x79f1c6);
        l.plate(Rect::new(0., 389., 600., 143.), mint);
        let (heading, first, second) = if mode == PlayMode::Invasion {
            if touch {
                (
                    "守卫南湖    /    虚构事件",
                    "左手移动，右手滑动转向，点技能选择专业技或合击。",
                    "点下方切换武器或换弹，点「技能」可切刀或检视。",
                )
            } else {
                (
                    "守卫南湖    /    虚构事件",
                    "WASD 移动  C/F/X 载具  M 地图  F1 视角  F4 光影  U 辅瞄",
                    "左键开火  右键开关镜  T/中键红外(滚轮缩放)  E 净化/技  Q 合击",
                )
            }
        } else {
            (
                "一起爱护南湖校园",
                "尊重师生，善待动物，爱护公共设施。",
                "骑行和驾车请减速礼让，遇到冲突先沟通、求助。",
            )
        };
        l.text(font, heading, 24., 427., 23., mint);
        l.fit(font, first, pt(24., 469.), size, 552., WHITE);
        l.fit(font, second, pt(24., 508.), size, 552., WHITE);
        if mode == PlayMode::Invasion {
            self.button(l, font, 0, "挑选专业", None);
            self.button(l, font, 1, "重选模式", None);
            return;
        }
        self.button(l, font, 0, "下一步  角色打扮", None);
        self.button(l, font, 1, "重选模式", None);
    }
    fn guide(&self, l: &Layout, font: &Font, peaceful: bool) {
        let rows = [
            ("W A S D    /    Shift", "移动与加速"),
            ("鼠标    /    F1", "转动镜头与切换视角"),
            ("F    X    C", "电动车、滑板车、汽车"),
            ("J    /    空格", "骑行慢速与刹车，步行蹲下与跳跃"),
            ("G    /    F2", "场景互动与校园手册"),
            ("M    /    L", "校区地图与生活目录"),
            (
                "F3    /    F4    /    T",
                "图书馆通学、博学楼通学、环校计时",
            ),
            if peaceful {
                ("B    /    F1", "俯瞰校园与切换视角")
            } else {
                ("左键    /    Tab", "攻击与切换武器（仅日常模式）")
            },
            ("Esc    /    R", "暂停与返回博学广场"),
        ];
        #[cfg(target_arch = "wasm32")]
        let rows = if controls::touch_screen() {
            [
                ("左手拖动", "移动，推到外圈加速"),
                ("右手滑动", "转动镜头，双指缩放"),
                ("骑车    /    下车", "切换步行与骑行"),
                ("跳跃    /    刹车", "步行跳跃，骑行按住刹车"),
                ("互动    /    手册", "场景互动与校园活动"),
                ("地图    /    目录", "点击地点导航"),
                ("更多", "换车、讲解、计时与全屏"),
                ("鸟瞰    /    视角", "俯瞰校园与切换视角"),
                ("暂停", "暂停游戏与调整设置"),
            ]
        } else {
            rows
        };
        self.guide_rows(l, font, &rows);
    }
    fn guide_rows(&self, l: &Layout, font: &Font, rows: &[(&str, &str)]) {
        let step = (389. / rows.len() as f32).min(43.);
        for (i, (keys, help)) in rows.iter().enumerate() {
            let y = 172. + step * i as f32;
            let base = y + step * 0.5 + 6.;
            l.rect(
                Rect::new(0., y, 600., step - 2.),
                overlay::tint(0x071f32, 0.95),
            );
            l.rect(
                Rect::new(0., y, 187., step - 2.),
                overlay::tint(0x1b3e52, 0.96),
            );
            l.fit(font, keys, pt(13., base), l.body(), 162., c(SUN));
            l.fit(font, help, pt(201., base), l.body(), 386., WHITE);
        }
        self.button(l, font, 0, "返回", None);
    }
    fn majors(&self, l: &Layout, font: &Font) {
        let g = &invasion::majors::GROUPS[self.major_group];
        let base = self.major_group * invasion::majors::PER_GROUP;
        let selected_major = &invasion::majors::MAJORS[base + self.major_slot];
        let tint = c(g.tint);

        let tip = if controls::touch_screen() {
            "点左右箭头切换学科，选好专业后打扮角色。"
        } else {
            "Q / E 切换学科，方向键选择专业，回车打扮角色。"
        };
        l.fit(font, tip, pt(2., 174.), 19., 496., c(PALE));

        // Row 0: discipline category switcher bar.
        let bar = Majors.row(0);
        let bar_focus = self.selected == 0;
        l.rect(
            bar,
            if bar_focus {
                Color::new(0.14, 0.29, 0.38, 0.98)
            } else {
                Color::new(0.03, 0.13, 0.20, 0.92)
            },
        );
        l.rect(Rect::new(bar.x, bar.y, 5., bar.h), tint);
        l.chevron(
            bar.x + 22.,
            bar.y + bar.h * 0.5,
            -1.,
            if bar_focus { c(SUN) } else { WHITE },
        );
        l.chevron(
            bar.x + bar.w - 22.,
            bar.y + bar.h * 0.5,
            1.,
            if bar_focus { c(SUN) } else { WHITE },
        );
        l.text(
            font,
            &format!(
                "{:02} / {:02}   {}类",
                self.major_group + 1,
                invasion::majors::GROUPS.len(),
                g.name
            ),
            44.,
            bar.y + 29.,
            19.,
            if bar_focus { c(SUN) } else { WHITE },
        );
        l.fit(
            font,
            &format!("普攻  {}", g.weapon),
            pt(324., bar.y + 29.),
            17.,
            142.,
            tint,
        );

        // Rows 1..=8: 4x2 grid of real WHUT majors.
        for slot in 0..invasion::majors::PER_GROUP {
            let m = &invasion::majors::MAJORS[base + slot];
            let r = Majors.row(1 + slot);
            let active = self.selected == 1 + slot;
            let chosen = slot == self.major_slot;
            l.rect(
                r,
                if active {
                    c(SUN)
                } else if chosen {
                    Color::new(0.11, 0.27, 0.36, 0.95)
                } else {
                    Color::new(0.03, 0.12, 0.19, 0.88)
                },
            );
            l.rect(
                Rect::new(r.x, r.y, 4., r.h),
                if active { c(NAVY) } else { tint },
            );
            let ink = if active { c(NAVY) } else { WHITE };
            l.fit(
                font,
                m.name,
                pt(r.x + 14., r.y + 29.),
                l.body().min(20.),
                216.,
                ink,
            );
        }

        // Detail preview card for the currently selected major.
        let panel_rect = Rect::new(0., 440., 504., 128.);
        l.plate(panel_rect, tint);
        l.fit(font, selected_major.name, pt(18., 471.), 22., 466., WHITE);
        l.fit(
            font,
            &format!("{}  ·  {}", g.weapon, g.style),
            pt(18., 498.),
            17.,
            466.,
            tint,
        );
        let key = if controls::touch_screen() {
            "专业技"
        } else {
            "E 技能"
        };
        l.fit(
            font,
            &format!(
                "{key}  {}    冷却 {} 秒",
                selected_major.skill, selected_major.cd
            ),
            pt(18., 524.),
            17.,
            466.,
            c(SUN),
        );
        let [line_a, line_b] = selected_major.lines();
        l.fit(
            font,
            &format!("{line_a}  ·  {line_b}"),
            pt(18., 550.),
            17.,
            466.,
            c(PALE),
        );
        self.button(l, font, 9, "下一步  角色打扮", None);
        self.button(l, font, 10, "返回", None);
    }
    fn update_badge(&self, l: &Layout, font: &Font) {
        let r = update_badge_rect(l);
        if r.x + r.w > l.local(pt(l.w, 0.)).x - 8. {
            return;
        }
        let touch = controls::touch_screen();
        let open = if touch { "点击查看" } else { "点击或 U" };
        let (msg, bar_col, txt_col) = match (self.updater.state(), self.updater.download_state()) {
            (_, update::DownloadState::ReadyToInstall { .. }) => {
                ("更新已就绪 · 点击安装重启".to_owned(), 0x79f1c6, 0x79f1c6)
            }
            (
                _,
                update::DownloadState::Downloading {
                    downloaded,
                    total,
                    threads,
                    ..
                },
            ) => {
                let pct = if *total > 0 {
                    (*downloaded as f64 / *total as f64 * 100.).clamp(0., 100.)
                } else {
                    0.
                };
                (format!("CF{threads} 下载中 {pct:.0}% · 点击查看"), SUN, SUN)
            }
            (_, update::DownloadState::Verifying) => {
                ("正在校验安装包 SHA-256…".to_owned(), 0x6da9bd, 0xdcecf1)
            }
            (update::UpdateState::Available(info), _) if info.forced => (
                format!("强制更新 v{} · {open}", info.version_name),
                0xff5c48,
                0xffe2dc,
            ),
            (update::UpdateState::Available(info), _) => (
                format!("发现新版本 v{} · {open}", info.version_name),
                SUN,
                SUN,
            ),
            (update::UpdateState::Checking, _) => (
                format!("v{} · 正在检查云端更新…", update::APP_VERSION_NAME),
                0x6da9bd,
                0xdcecf1,
            ),
            (update::UpdateState::UpToDate { .. }, _) => (
                format!(
                    "v{} · 云端已是最新{}",
                    update::APP_VERSION_NAME,
                    if touch { "" } else { " · U" }
                ),
                0x5be3b6,
                0xdcecf1,
            ),
            (update::UpdateState::Maintenance, _) => {
                (format!("云端维护通知 · {open}"), 0xffb24c, 0xffe5b8)
            }
            (update::UpdateState::Idle | update::UpdateState::Offline, _) => (
                format!(
                    "v{} · {}检查云端更新",
                    update::APP_VERSION_NAME,
                    if touch { "点击" } else { "按 U " }
                ),
                0x6c8799,
                0xdcecf1,
            ),
        };
        l.tab(r, overlay::tint(NAVY, 0.92));
        let dot = l.point(r.x + 23., r.y + 20.);
        draw_circle(dot.x, dot.y, 8. * l.scale, overlay::tint(bar_col, 0.18));
        draw_circle(dot.x, dot.y, 4. * l.scale, c(bar_col));
        let size = (36. * (r.w - 66.) / text_width(font, &msg, 36).max(1.)).min(16.);
        l.text(font, &msg, r.x + 38., r.y + 26., size, c(txt_col));
        l.chevron(r.x + r.w - 23., r.y + 20., 1., c(PALE));
    }
    fn title_notice_capsule(
        &self,
        l: &Layout,
        font: &Font,
        cloud_font: &Font,
        has_cloud_font: bool,
    ) {
        let Some(ann) = self.updater.primary_announcement() else {
            return;
        };
        let Some(r) = notice_capsule_rect(l) else {
            return;
        };
        let accent = notice_accent(&ann.icon);
        l.tab(r, overlay::tint(NAVY, 0.92));
        l.rect(Rect::new(r.x + 8., r.y + 9., 4., r.h - 18.), c(accent));
        let total = self.updater.announcements().len();
        let title_max_w = if total > 1 { r.w - 72. } else { r.w - 36. };
        if has_cloud_font {
            flush_cloud_glyphs(&format!("{}{}…", ann.title, ann.body));
        }
        if !ann.title.is_empty() {
            if let Some(line) = wrap_lines(cloud_font, &ann.title, 14., title_max_w, 1).first() {
                l.text(cloud_font, line, r.x + 22., r.y + 23., 14., c(SUN));
            }
        } else {
            l.text(font, "云端公告", r.x + 22., r.y + 23., 14., c(SUN));
        }
        if total > 1 {
            let tag = format!("1/{total}");
            let tw = text_width(font, &tag, 36) * 11. / 36.;
            l.text(font, &tag, r.x + r.w - 16. - tw, r.y + 22., 11., c(PALE));
        }
        if !ann.body.is_empty() {
            if let Some(line) = wrap_lines(cloud_font, &ann.body, 12., r.w - 36., 1).first() {
                l.text(cloud_font, line, r.x + 22., r.y + 43., 12., c(PALE));
            }
        } else {
            l.text(
                font,
                if controls::touch_screen() {
                    "点击查看详情"
                } else {
                    "点击查看详情 · U"
                },
                r.x + 22.,
                r.y + 43.,
                12.,
                c(PALE),
            );
        }
    }
    fn update_page(&self, l: &Layout, font: &Font, cloud_font: &Font, has_cloud_font: bool) {
        let card = Rect::new(0., 176., 486., if self.web_reader() { 174. } else { 340. });
        l.plate(card, c(SUN));
        l.text(
            font,
            &{
                format!(
                    "当前版本：v{}   ·   流年 App 云端",
                    update::APP_VERSION_NAME
                )
            },
            24.,
            208.,
            17.,
            c(SUN),
        );
        let (status, detail, sub_col) = match self.updater.state() {
            update::UpdateState::Available(info) => {
                let mb = info.file_size as f64 / (1024. * 1024.);
                let tag = if info.forced {
                    "（强制更新）"
                } else {
                    ""
                };
                (
                    format!("发现新版本：v{}{tag}", info.version_name),
                    if info.file_size > 0 {
                        format!("安装包约 {mb:.1} MB，支持 Cloudflare 多线程分片直连加速。")
                    } else {
                        "云端已发布新版，可直接在游戏内加速下载安装。".to_owned()
                    },
                    c(SUN),
                )
            }
            update::UpdateState::Checking => (
                "正在自动检查云端更新…".to_owned(),
                "后台静默检测中，不会阻塞游戏启动与操作。".to_owned(),
                c(PALE),
            ),
            update::UpdateState::UpToDate { latest } => (
                format!("当前已是最新版本（v{latest}）"),
                "启动时会自动检查云端是否有新版本发布。".to_owned(),
                c(0x79f1c6),
            ),
            update::UpdateState::Maintenance => (
                "云端服务当前处于维护提示状态".to_owned(),
                "可前往官方下载页查看最新公告与版本状态。".to_owned(),
                c(0xffb24c),
            ),
            update::UpdateState::Idle | update::UpdateState::Offline => (
                "暂未连接云端更新服务".to_owned(),
                "请检查网络连接后点击「重新检查」，或前往官方下载页。".to_owned(),
                c(PALE),
            ),
        };
        l.fit(font, &status, pt(24., 244.), 22., 438., sub_col);
        l.fit(font, &detail, pt(24., 274.), 17., 438., WHITE);

        match self.updater.download_state() {
            update::DownloadState::Downloading {
                downloaded,
                total,
                speed_bps,
                threads,
                cf_accel,
            } => {
                let ratio = if *total > 0 {
                    (*downloaded as f32 / *total as f32).clamp(0., 1.)
                } else {
                    0.
                };
                l.rect(Rect::new(24., 296., 438., 12.), c(0x324658));
                l.rect(Rect::new(24., 296., 438. * ratio, 12.), c(SUN));
                let mode = if *cf_accel {
                    format!("CF {threads} 线程加速")
                } else {
                    "单线程下载".to_owned()
                };
                let cur_mb = *downloaded as f64 / (1024. * 1024.);
                let tot_mb = *total as f64 / (1024. * 1024.);
                let spd_mb = *speed_bps / (1024. * 1024.);
                l.text(
                    font,
                    &format!(
                        "{mode} · {:.1}% · {cur_mb:.1}/{tot_mb:.1} MB · {spd_mb:.1} MB/s",
                        ratio * 100.
                    ),
                    24.,
                    332.,
                    13.,
                    c(SUN),
                );
            }
            update::DownloadState::Verifying => {
                l.rect(Rect::new(24., 296., 438., 12.), c(0x5be3b6));
                l.text(
                    font,
                    "正在校验安装包 SHA-256 完整性…",
                    24.,
                    332.,
                    13.,
                    c(0x79f1c6),
                );
            }
            update::DownloadState::ReadyToInstall { .. } => {
                l.rect(Rect::new(24., 296., 438., 12.), c(0x79f1c6));
                l.text(
                    font,
                    "校验通过！点击「安装并重启」自动替换升级。",
                    24.,
                    332.,
                    13.,
                    c(0x79f1c6),
                );
            }
            update::DownloadState::Failed(err) => {
                l.rect(Rect::new(24., 296., 438., 12.), c(0x6e312e));
                if let Some(line) =
                    wrap_lines(font, &format!("下载失败：{err}"), 13., 438., 1).first()
                {
                    l.text(font, line, 24., 332., 13., c(0xff9c8c));
                }
            }
            update::DownloadState::Idle => {
                let tip = if cfg!(target_arch = "wasm32") {
                    "重新打开在线游玩入口，进入最新版本。"
                } else {
                    "下载完成后会自动校验安装包，再确认重启。"
                };
                l.rect(Rect::new(20., 296., 446., 40.), c(0x123849));
                l.fit(font, tip, pt(30., 322.), 17., 426., c(0x88efce));
            }
        }

        // Dedicated cloud announcements & release notes section (y = 362..516).
        if !self.web_reader() {
            l.line(pt(24., 356.), pt(462., 356.), 1., c(0x426075));
        }
        let announcements = self.updater.announcements();
        let maint_msg = self.updater.maintenance_message();
        let changelog = self.updater.changelog();
        let active_ann = announcements.get(self.notice_idx);
        let current_has_notice_url = active_ann.is_some_and(|a| a.action_url.is_some());

        if self.web_reader() {
            #[cfg(target_arch = "wasm32")]
            update::wasm::nanhu_notice_page(self.notice_idx, l.point(518., 0.).x / l.w);
        } else if let Some(ann) = active_ann {
            let accent = notice_accent(&ann.icon);
            l.text(font, "云端公告", 24., 384., 18., c(accent));
            if announcements.len() > 1 {
                let hint = format!(
                    "{}/{}  ·  ←/→ 切换",
                    self.notice_idx + 1,
                    announcements.len()
                );
                let hw = text_width(font, &hint, 36) * 12. / 36.;
                l.text(font, &hint, 462. - hw, 383., 12., c(PALE));
            }
            if has_cloud_font {
                flush_cloud_glyphs(&format!("{}{}…", ann.title, ann.body));
            }
            let body_y = if !ann.title.is_empty() {
                if let Some(t) = wrap_lines(cloud_font, &ann.title, 18., 438., 1).first() {
                    l.text(cloud_font, t, 24., 412., 18., c(SUN));
                }
                436.
            } else {
                414.
            };
            for (i, line) in wrap_lines(cloud_font, &ann.body, 16., 438., 4)
                .into_iter()
                .enumerate()
            {
                l.text(cloud_font, &line, 24., body_y + i as f32 * 20., 16., WHITE);
            }
        } else if !maint_msg.is_empty() {
            l.text(font, "维护公告", 24., 384., 18., c(0xffb24c));
            if has_cloud_font {
                flush_cloud_glyphs(&format!("{maint_msg}…"));
            }
            for (i, line) in wrap_lines(cloud_font, maint_msg, 16., 438., 4)
                .into_iter()
                .enumerate()
            {
                l.text(cloud_font, &line, 24., 414. + i as f32 * 22., 16., WHITE);
            }
        } else if !changelog.is_empty() {
            l.text(font, "更新内容", 24., 384., 18., c(0x79f1c6));
            if has_cloud_font {
                flush_cloud_glyphs(&format!("{changelog}…"));
            }
            for (i, line) in wrap_lines(cloud_font, changelog, 16., 438., 4)
                .into_iter()
                .enumerate()
            {
                l.text(cloud_font, &line, 24., 414. + i as f32 * 22., 16., WHITE);
            }
        } else {
            l.text(font, "云端公告与更新内容", 24., 384., 18., c(SUN));
            l.text(font, "暂无新公告", 24., 424., 19., c(PALE));
            l.text(
                font,
                "app.liunianai.cn/apps/wuli-life-nanhu",
                24.,
                483.,
                15.,
                c(0xb6cfdc),
            );
        }
        let (btn0, btn1) = match (self.updater.state(), self.updater.download_state()) {
            (_, update::DownloadState::ReadyToInstall { .. }) => ("安装并重启", "打开目录"),
            (_, update::DownloadState::Downloading { .. } | update::DownloadState::Verifying) => {
                ("取消下载", "浏览器下载")
            }
            (_, update::DownloadState::Idle) if current_has_notice_url => {
                let b0 = match self.updater.state() {
                    update::UpdateState::Available(_) if cfg!(target_os = "windows") => {
                        "立即加速更新"
                    }
                    update::UpdateState::Available(_) => "前往下载",
                    _ => "重新检查",
                };
                (b0, "查看公告")
            }
            (update::UpdateState::Available(_), _) => {
                if cfg!(target_os = "windows") {
                    ("立即加速更新", "浏览器下载")
                } else {
                    ("前往下载", "浏览器下载")
                }
            }
            _ => ("重新检查", "官方下载页"),
        };
        self.button(l, font, 0, btn0, None);
        self.button(l, font, 1, btn1, None);
        self.button(l, font, 2, "返回", None);
    }
    fn leaderboard_page(
        &self,
        l: &Layout,
        font: &Font,
        cloud_font: &Font,
        has_cloud_font: bool,
        g: &Game,
    ) {
        let lb = &g.lb;
        let editing = lb.draft.is_some();
        let defense = lb.board.is_library();
        let relaxed = lb.board == leaderboard::BoardKey::LibraryRelaxed;
        let (history, best) = if relaxed {
            (&g.guard.relaxed_history, lb.relaxed_best)
        } else {
            (&g.guard.history, lb.defense_best)
        };
        let local = defense
            && !editing
            && (self.guard_history
                || (lb.entries.is_empty()
                    && (lb.loading || !lb.error.is_empty())
                    && !history.is_empty()));
        let title = if local && relaxed {
            "守馆轻松榜 · 本机"
        } else if local {
            "守馆标准榜 · 本机"
        } else {
            lb.board.short_label()
        };
        self.button(l, font, 0, title, None);
        self.button(l, font, 1, "刷新", None);
        let hint = if lb.board.is_race() && !editing {
            "三圈含罚时 · 用时越短越好".to_owned()
        } else if defense && !editing {
            if self.guard_history {
                "查看云榜   L".to_owned()
            } else if best > 0 {
                format!("本机最佳 {best} 波 · 前十 L")
            } else {
                "本机记录   L".to_owned()
            }
        } else if lb.next_change.is_empty() {
            "各榜共用昵称 · 每月可改一次".to_owned()
        } else {
            format!(
                "可改名时间 {}",
                lb.next_change.chars().take(16).collect::<String>()
            )
        };
        l.rect(
            HISTORY_BUTTON,
            overlay::tint(if defense && !editing { 0x26455b } else { NAVY }, 0.94),
        );
        l.fit(font, &hint, pt(416., 206.), 17., 232., c(0x79f1c6));
        l.plate(Rect::new(0., 234., 660., 332.), c(SUN));

        let name_line = match &lb.draft {
            Some(draft) => format!(
                "新昵称：{}  |  {}/12",
                draft
                    .chars()
                    .take(13)
                    .filter(|c| !c.is_control())
                    .collect::<String>(),
                draft.chars().count()
            ),
            None => format!("昵称：{}", lb.display_name),
        };
        if has_cloud_font {
            flush_cloud_glyphs(&name_line);
        }
        #[cfg(target_os = "windows")]
        if editing {
            let pos = l.point(77., 268.);
            macroquad::miniquad::window::set_ime_position(pos.x as i32, pos.y as i32);
        }
        l.nickname(
            cloud_font,
            &name_line,
            18.,
            263.,
            if editing { 14. } else { 17. },
        );
        let id_str = format!("身份：{}", lb.identity_label());
        let id_w = text_width(font, &id_str, 36) * 16. / 36.;
        l.fit(
            font,
            &id_str,
            pt((644. - id_w).max(340.), 263.),
            16.,
            304.,
            c(if lb.has_submit_auth() {
                0x79f1c6
            } else {
                0xffb24c
            }),
        );
        let empty = if local {
            history.is_empty()
        } else {
            lb.entries.is_empty()
        };
        if empty {
            let (message, ink, face) = if local {
                ("本机暂无记录，守住第一波并结算后开始记录", c(PALE), font)
            } else if lb.loading {
                ("正在拉取云端排行榜…", c(PALE), font)
            } else if defense && !lb.error.is_empty() {
                ("守卫云榜未连接，点刷新重试", c(0xffb89f), font)
            } else if !lb.error.is_empty() {
                if has_cloud_font {
                    flush_cloud_glyphs(&lb.error);
                }
                (lb.error.as_str(), c(0xffb89f), cloud_font)
            } else {
                (
                    if defense {
                        "连续守馆通过首波，结算后可上榜。续守只记本机"
                    } else if lb.board.is_race() {
                        "依次通过全部计时门，三圈完赛后自动上榜"
                    } else {
                        "暂无上榜记录，快来拿下榜首！"
                    },
                    c(PALE),
                    font,
                )
            };
            l.rect(
                Rect::new(16., 280., 628., 233.),
                overlay::tint(0x143349, 0.85),
            );
            l.ring(pt(330., 365.), 28., 2., c(SUN));
            l.icon(6, 330., 365., c(SUN));
            let size = 23_f32.min(580. * 36. / text_width(face, message, 36).max(1.));
            let x = 330. - text_width(face, message, 36) * size / 72.;
            l.text(face, message, x, 442., size, ink);
        } else {
            l.rect(Rect::new(16., 276., 628., 29.), c(0x1b3c51));
            for (label, x) in [
                ("排名", 22.),
                (
                    if local {
                        "本机前十"
                    } else {
                        "玩家昵称"
                    },
                    80.,
                ),
                ("成绩", 292.),
                ("详情", 418.),
            ] {
                l.text(font, label, x, 297., 16., c(PALE));
            }
            // Local rows have no server rank. Only format the visible page.
            let local_rows = history
                .iter()
                .take(if local { 10 } else { 0 })
                .enumerate()
                .map(|(i, record)| {
                    (
                        i as u32 + 1,
                        if record.resumed {
                            "续战"
                        } else {
                            "连续守馆"
                        },
                        record.score(),
                        format!("{} 波 · 共击败 {} 只", record.waves, record.kills),
                    )
                });
            let online_rows = lb
                .entries
                .iter()
                .take(if local { 0 } else { 10 })
                .map(|row| {
                    (
                        row.rank,
                        row.display_name.as_str(),
                        row.score_value,
                        row.detail(lb.board),
                    )
                });
            for (idx, (rank, who, score, detail)) in local_rows.chain(online_rows).enumerate() {
                let y = 322. + idx as f32 * 22.;
                if idx % 2 == 1 {
                    l.rect(
                        Rect::new(16., y - 16., 628., 22.),
                        overlay::tint(0x244961, 0.42),
                    );
                }
                if !local
                    && lb
                        .my_standing
                        .as_ref()
                        .is_some_and(|me| me.is_public_listed && me.rank == Some(rank))
                {
                    l.rect(
                        Rect::new(16., y - 15., 628., 20.),
                        Color::new(0.13, 0.58, 0.47, 0.35),
                    );
                }
                let rank_col = match rank {
                    1 => 0xffcf68,
                    2 => 0xd9e4ec,
                    3 => 0xe0a16b,
                    _ => 0xb9cdd6,
                };
                l.fit(font, &format!("#{rank}"), pt(22., y), 18., 52., c(rank_col));
                if has_cloud_font {
                    flush_cloud_glyphs(&format!("{who}{detail}"));
                }
                // Browser nicknames use the system font, with up to one em per character.
                let name_size = (198. / who.chars().count().max(1) as f32).min(18.);
                l.nickname(cloud_font, who, 80., y, name_size);
                let score_str = leaderboard::format_score(lb.board, score);
                l.fit(font, &score_str, pt(292., y), 18., 116., c(SUN));
                l.fit(cloud_font, &detail, pt(418., y), 18., 222., c(PALE));
            }
        }

        l.rect(
            Rect::new(16., 530., 628., 1.),
            Color::new(0.45, 0.62, 0.72, 0.35),
        );
        let (foot_msg, foot_col) = if editing && lb.status_banner.is_none() {
            (
                "2 至 12 个汉字、英文字母或数字 · 确认后一个月内不能再改".into(),
                0xffcf68,
            )
        } else if defense && self.guard_history {
            ("本机按积分记录前十 · 续守不上传云榜".into(), 0x79f1c6)
        } else if !lb.error.is_empty() && !lb.entries.is_empty() {
            ("刷新失败，当前显示上次的榜单".into(), 0xff856e)
        } else if local && lb.loading {
            ("正在连接守卫云榜 · 当前显示本机前十".into(), 0xffcf68)
        } else if defense && !lb.error.is_empty() && lb.status_banner.as_ref().is_none_or(|b| !b.ok)
        {
            let msg = if local {
                "守卫云榜未连接 · 当前显示本机前十 · 点刷新重试"
            } else {
                "守住第一波并结算后即可查看本机成绩"
            };
            (msg.into(), 0xffcf68)
        } else if let Some(b) = &lb.status_banner {
            (b.message.clone(), if b.ok { 0x79f1c6 } else { 0xff856e })
        } else if let Some(me) = &lb.my_standing {
            let s = match (me.rank, me.score_value) {
                (_, Some(sc)) if !me.is_public_listed => format!(
                    "个人最佳 {} · 服务器未公开此成绩",
                    leaderboard::format_score(lb.board, sc)
                ),
                (Some(r), Some(sc)) => format!(
                    "我的名次：第 {r} / {} 名 · {}",
                    me.total,
                    leaderboard::format_score(lb.board, sc)
                ),
                (Some(r), None) => format!("我的名次：第 {r} / {} 名", me.total),
                _ => format!("当前共 {} 人上榜 · 完成对局自动上传", me.total),
            };
            (s, 0x79f1c6)
        } else if lb.has_submit_auth() {
            (
                format!("当前共 {} 人上榜 · 完成对局自动上传", lb.total),
                0xdcecf1,
            )
        } else {
            (
                format!("当前共 {} 人上榜 · 暂时只能浏览", lb.total),
                0xffb24c,
            )
        };
        if has_cloud_font {
            flush_cloud_glyphs(&foot_msg);
        }
        if lb.entries.is_empty() && !lb.error.is_empty() && foot_msg == lb.error {
            l.text(
                font,
                "连接恢复后，点刷新重新加载榜单",
                18.,
                555.,
                17.,
                c(PALE),
            );
        } else {
            l.fit(cloud_font, &foot_msg, pt(18., 555.), 17., 624., c(foot_col));
        }

        self.button(
            l,
            font,
            2,
            if editing {
                "确认保存"
            } else if lb.saving {
                "保存中…"
            } else {
                "修改昵称"
            },
            None,
        );
        if editing {
            if cfg!(target_arch = "wasm32") {
                self.button(l, font, 3, "重新输入", None)
            } else {
                l.text(font, "Ctrl + V 粘贴", 265., 607., 16., c(PALE));
            }
        } else {
            self.button(
                l,
                font,
                3,
                if defense {
                    "计分说明"
                } else {
                    "本机游客说明"
                },
                None,
            );
        }
        self.button(l, font, 4, if editing { "取消" } else { "返回" }, None);
    }
    pub(crate) fn draw(
        &self,
        font: &Font,
        notice_font: Option<&Font>,
        g: &Game,
        controls: &controls::Controls,
        music: &music::Music,
    ) {
        let cloud_font = notice_font.unwrap_or(font);
        let has_cloud_font = notice_font.is_some();
        let l = Layout::new(self.page);
        clear_background(c(NAVY));
        self.background(&l);
        if let Some(page) = &self.fitting {
            #[cfg(target_arch = "wasm32")]
            crate::controls::nanhu_touch(-15);
            page.draw(font, cloud_font, has_cloud_font, g);
            return;
        }
        if let Some(depot) = &self.depot {
            #[cfg(target_arch = "wasm32")]
            crate::controls::nanhu_touch(-8);
            depot.draw(font, g);
            return;
        }
        if let Workshop(mode) = self.page {
            #[cfg(target_arch = "wasm32")]
            crate::controls::nanhu_touch(-6);
            g.draw_workshop_menu(font, mode);
            return;
        }
        if self.page == Title {
            self.summer(&l, g.calm);
        }
        if matches!(self.page, Return | Exit) {
            l.plate(Rect::new(-22., 224., 504., 270.), c(0xffb28d));
        }
        self.school(&l, font);
        self.heading(&l, font, g, controls.paused_for_focus);
        match self.page {
            Workshop(_) => unreachable!(),
            Title => {
                for (i, &(_, name, icon)) in TITLE_ROWS[..Title.count()].iter().enumerate() {
                    self.button(&l, font, i, name, Some(icon));
                }
            }
            Pause => {
                for (i, (name, icon)) in [("继续游戏", 0), ("游戏设置", 2), ("返回主菜单", 5)]
                    .into_iter()
                    .enumerate()
                {
                    self.button(&l, font, i, name, Some(icon));
                }
            }
            About => self.about(&l, font),
            Settings => self.settings(&l, font, g, controls, music),
            Modes(route) => self.modes(&l, font, route),
            Circuits => self.circuits(&l, font),
            Notice(_, mode) => self.notice(&l, font, mode),
            Extraction => self.extraction(&l, font, g),
            Majors => self.majors(&l, font),
            Update => self.update_page(&l, font, cloud_font, has_cloud_font),
            Leaderboard => self.leaderboard_page(&l, font, cloud_font, has_cloud_font, g),
            Guide if self.from == Pause && g.mode == PlayMode::Invasion && g.raid.extracting() => {
                self.extraction(&l, font, g);
            }
            Guide if self.from == Pause && g.mode == PlayMode::Invasion => {
                self.guide_rows(&l, font, &invasion::GUIDE);
            }
            Guide => self.guide(&l, font, self.from == Pause && g.sightseeing()),
            Return | Exit => {
                let home = self.page == Return;
                l.fit(
                    font,
                    if home && g.mode == PlayMode::Invasion && g.raid.defending() {
                        if g.guard.warning() {
                            "存档尚未写入，离开可能丢失进度。"
                        } else if g.guard.wave.is_some() {
                            "保留上次整备进度，准备页可继续守馆。"
                        } else {
                            "尚未存档，整备后才能继续守馆。"
                        }
                    } else if home && g.mode == PlayMode::Invasion && g.raid.extracting() {
                        "结束本局将失去带入装备与未撤离物资，刀保留。"
                    } else if home {
                        "本轮任务、照片和打卡进度将清空。"
                    } else {
                        "将关闭武理人生-南湖。"
                    },
                    pt(2., 345.),
                    23.,
                    440.,
                    WHITE,
                );
                l.fit(
                    font,
                    "校园徽章、已保存的最佳成绩和设置会保留。",
                    pt(2., 382.),
                    20.,
                    440.,
                    c(0x93f3d7),
                );
                self.button(&l, font, 0, "取消", None);
                self.button(
                    &l,
                    font,
                    1,
                    if home {
                        "返回主菜单"
                    } else {
                        "退出游戏"
                    },
                    None,
                );
            }
        }
        #[cfg(target_arch = "wasm32")]
        if crate::controls::nanhu_touch(match self.page {
            Title => -1,
            Update if self.web_reader() => -12,
            About => -7,
            Extraction => -9,
            Guide => -5,
            _ => -2,
        }) != 0
        {
            if self.page == Title {
                self.update_badge(&l, font);
                self.title_notice_capsule(&l, font, cloud_font, has_cloud_font);
            }
            return;
        }
        l.key(font, "W", 3., 658., 25.);
        l.key(font, "S", 32., 658., 25.);
        l.text(font, "选择", 68., 676., 15., WHITE);
        let editing = self.on_setting_value();
        let enter_x = if editing { 224. } else { 126. };
        if editing {
            l.key(font, "A", 114., 658., 25.);
            l.key(font, "D", 143., 658., 25.);
            l.text(font, "调整", 179., 676., 15., WHITE);
        }
        l.key(font, "Enter", enter_x, 658., 54.);
        l.text(
            font,
            if editing { "确认并返回" } else { "确认" },
            enter_x + 66.,
            676.,
            15.,
            WHITE,
        );
        if self.page == Title {
            self.update_badge(&l, font);
            self.title_notice_capsule(&l, font, cloud_font, has_cloud_font);
            l.key(font, "U", 248., 658., 25.);
            l.text(font, "版本更新", 282., 676., 15., WHITE);
            {
                l.key(font, "B", 360., 658., 25.);
                l.text(font, "排行榜", 394., 676., 15., c(0x79f1c6));
            }
        } else {
            let esc_x = if editing { 388. } else { 248. };
            l.key(font, "Esc", esc_x, 658., 42.);
            l.text(font, "返回", esc_x + 54., 676., 15., WHITE);
        }
        if l.w / l.scale > 810. {
            let x = l.local(pt(l.w - l.origin.x, 0.)).x - 147.;
            let y = 671.;
            let p = pt(x, y - 4.);
            let dark = Color::new(0.01, 0.1, 0.16, 0.62);
            l.tab(Rect::new(x - 27., y - 23., 194., 40.), dark);
            l.ring(p, 7., 1.8, c(SUN));
            l.ring(p, 2., 1.7, c(SUN));
            for k in [-1., 1.] {
                l.line(p + pt(k * 6., 4.), p + pt(0., 13.), 1.8, c(SUN));
            }
            l.text(font, "南湖图书馆", x + 19., y + 6., 16., WHITE);
            l.line(pt(x + 112., y - 6.), pt(x + 112., y + 6.), 1., c(PALE));
            l.text(font, "非官方", x + 120., y + 5., 12., c(PALE));
        }
    }
}
