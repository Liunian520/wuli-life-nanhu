//! Shared in-world HUD. All coordinates are logical pixels in a single safe area.
//! Modes provide values and commands, never their own screen offsets.
use super::*;
pub(crate) mod report;

/// Keep the centre clear for aiming and fade to transparent on all four sides.
pub(crate) fn damage_edges(timer: f32, calm: bool) {
    if timer <= 0. {
        return;
    }
    let (w, h) = (screen_width(), screen_height());
    let band = (w.min(h) * 0.085).max(1.);
    let opacity = (timer / 0.42).min(1.) * if calm { 0.34 } else { 0.72 };
    let layers = (band.round() as usize).clamp(1, 24);
    for i in 0..layers {
        let k = i as f32 / layers as f32;
        let offset = (band * k).round();
        let width = (band * (i + 1) as f32 / layers as f32).round() - offset;
        let c = Color::new(0.98, 0.035, 0.05, opacity * (1. - k).powi(2));
        for y in [offset, h - offset - width] {
            draw_rectangle(0., y, w, width, c);
        }
        for x in [offset, w - offset - width] {
            draw_rectangle(x, 0., width, h, c);
        }
    }
}

pub(crate) const MINT: u32 = 0x65efce;
pub(crate) const SUN: u32 = 0xffd471;
pub(crate) const SKY: u32 = 0x83caff;
pub(crate) const CORAL: u32 = 0xff806f;
pub(crate) const PAPER: u32 = 0xf5faff;
pub(crate) const MUTED: u32 = 0xb7cbd8;
pub(crate) const NIGHT: u32 = 0x0b1a29;
const TRACK: u32 = 0x324557;

pub(crate) fn tint(col: u32, a: f32) -> Color {
    Color { a, ..c(col) }
}

// Separate quadrants keep translucent corners from being blended twice.
pub(crate) fn rounded(r: Rect, rad: f32, col: Color) {
    if r.w <= 0. || r.h <= 0. {
        return;
    }
    let r = Rect::new(r.x.round(), r.y.round(), r.w.round(), r.h.round());
    let d = rad.round().min(r.w / 2.).min(r.h / 2.);
    if d == 0. {
        draw_rectangle(r.x, r.y, r.w, r.h, col);
        return;
    }
    let (l, t, b, rx) = (r.x + d, r.y + d, r.y + r.h - d, r.x + r.w - d);
    draw_rectangle(l, r.y, rx - l, r.h, col);
    for x in [r.x, rx] {
        draw_rectangle(x, t, d, b - t, col);
    }
    for (i, o) in [pt(rx, b), pt(l, b), pt(l, t), pt(rx, t)]
        .into_iter()
        .enumerate()
    {
        let mut p = o + Vec2::from_angle(i as f32 * PI / 2.) * d;
        for j in 1..=5 {
            let q = o + Vec2::from_angle((i * 5 + j) as f32 * PI / 10.) * d;
            draw_triangle(o, p, q, col);
            p = q;
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Layout {
    pub w: f32,
    pub h: f32,
    pub k: f32,
}
impl Layout {
    pub fn new(w: f32, h: f32) -> Self {
        let k = (w / 1216.)
            .min(h / 670.)
            .clamp(0.65, 1.55)
            .min(w / 720.)
            .min(h / 400.)
            .max(0.01);
        Self {
            w: w / k,
            h: h / k,
            k,
        }
    }
    pub fn screen() -> Self {
        Self::new(screen_width(), screen_height())
    }
    pub fn rect(self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(x * self.k, y * self.k, w * self.k, h * self.k)
    }
    pub fn slot(self, index: usize, count: usize) -> Rect {
        let spacing = ((self.w - 452.) / count as f32).clamp(30., 79.);
        self.rect(
            (self.w - spacing * count as f32) * 0.5 + index as f32 * spacing + 3.,
            self.h - 98.,
            spacing - 6.,
            76.,
        )
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Campus,
    Map,
    Book,
    Bike,
    Car,
    Scooter,
    Hand,
    Shield,
    Bolt,
    Wave,
    Plus,
    Target,
    Twin,
    Star,
    Blade,
    Clock,
    Pin,
    Talk,
    Eye,
}
pub(crate) struct Slot<'a> {
    pub key: &'a str,
    pub name: &'a str,
    pub art: Mark,
    pub active: bool,
    pub ready: bool,
    pub fill: f32,
}
impl<'a> Slot<'a> {
    pub fn new(key: &'a str, name: &'a str, art: Mark) -> Self {
        Self {
            key,
            name,
            art,
            active: false,
            ready: true,
            fill: 0.,
        }
    }
    pub fn selected(mut self, yes: bool) -> Self {
        self.active = yes;
        self
    }
}
pub(crate) struct Hud<'a> {
    pub font: &'a Font,
    pub layout: Layout,
}
impl<'a> Hud<'a> {
    pub fn new(font: &'a Font) -> Self {
        Self {
            font,
            layout: Layout::screen(),
        }
    }
    pub fn surface(&self, x: f32, y: f32, w: f32, h: f32) {
        let k = self.layout.k;
        rounded(
            self.layout.rect(x, y + 3., w, h),
            14. * k,
            tint(0x001022, 0.24),
        );
        rounded(self.layout.rect(x, y, w, h), 14. * k, tint(0xc2deff, 0.32));
        rounded(
            self.layout.rect(x + 1., y + 1., w - 2., h - 2.),
            13. * k,
            tint(NIGHT, 0.94),
        );
    }
    pub fn tile(&self, x: f32, y: f32, w: f32, h: f32, r: f32, col: Color) {
        rounded(self.layout.rect(x, y, w, h), r * self.layout.k, col)
    }
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, col: u32) {
        let k = self.layout.k;
        label(
            self.font,
            s,
            (x * k).round(),
            (y * k).round(),
            (size * k).round().max(9.) as u16,
            c(col),
            false,
        )
    }
    // Preserve the layout on high-DPI windows: the glyph atlas can have a
    // minimum raster size, but its displayed advance must still fit the box.
    pub fn line(&self, s: &str, pos: Vec2, size: f32, col: u32, width: f32, center: bool) {
        let k = self.layout.k;
        let px = (size * k).round().max(10.) as u16;
        let measured = text_width(self.font, s, px);
        let scale = (width * k / measured.max(1.))
            .min(1.)
            .min((size * k).max(7.) / px as f32);
        let left = pos.x * k - if center { measured * scale * 0.5 } else { 0. };
        draw_text_ex(
            s,
            left.round(),
            (pos.y * k).round(),
            TextParams {
                font: Some(self.font),
                font_size: px,
                font_scale: scale,
                color: c(col),
                ..Default::default()
            },
        );
    }
    pub fn center(&self, s: &str, x: f32, y: f32, size: f32, col: u32, width: f32) {
        self.line(s, pt(x, y), size, col, width, true);
    }
    pub fn meter(&self, x: f32, y: f32, w: f32, h: f32, v: f32, color: u32) {
        self.tile(x, y, w, h, h / 2., c(TRACK));
        self.tile(x, y, w * v.clamp(0., 1.), h, h / 2., c(color));
    }
    pub fn key(&self, s: &str, x: f32, y: f32, width: f32, active: bool) {
        self.tile(
            x,
            y,
            width,
            22.,
            6.,
            c(if active { MINT } else { 0x31465a }),
        );
        self.center(
            s,
            x + width / 2.,
            y + 16.,
            15.,
            if active { NIGHT } else { PAPER },
            width - 5.,
        );
    }
    // The same 24-unit line symbols are used by the dock, tutor and objective cards.
    pub fn icon(&self, art: Mark, x: f32, y: f32, size: f32, col: u32) {
        use Mark::*;
        let k = self.layout.k;
        let unit = size * k / 24.;
        let p = |a: f32, b: f32| pt((x * k) + a * unit, (y * k) + b * unit);
        let stroke = (1.85 * unit).max(1.15);
        let path = |points: &[(i32, i32)]| {
            for line in points.windows(2) {
                let a = p(line[0].0 as f32, line[0].1 as f32);
                let b = p(line[1].0 as f32, line[1].1 as f32);
                draw_line(a.x, a.y, b.x, b.y, stroke, c(col));
            }
        };
        let ring = |a, b, r: f32| {
            let v = p(a, b);
            draw_circle_lines(v.x, v.y, r * unit, stroke * 1.5, c(col))
        };
        match art {
            Campus => {
                path(&[(2, 9), (12, 3), (22, 9), (2, 9)]);
                for i in [5, 10, 14, 19] {
                    path(&[(i, 11), (i, 18)])
                }
                path(&[(2, 20), (22, 20)])
            }
            Map => {
                path(&[
                    (3, 6),
                    (9, 3),
                    (15, 6),
                    (21, 3),
                    (21, 18),
                    (15, 21),
                    (9, 18),
                    (3, 21),
                    (3, 6),
                ]);
                path(&[(9, 3), (9, 18)]);
                path(&[(15, 6), (15, 21)])
            }
            Book => path(&[
                (12, 7),
                (8, 5),
                (2, 5),
                (2, 19),
                (8, 19),
                (12, 21),
                (16, 19),
                (22, 19),
                (22, 5),
                (16, 5),
                (12, 7),
                (12, 21),
            ]),
            Bike | Scooter => {
                ring(5., 17., 3.5);
                ring(19., 17., 3.5);
                path(&[(19, 17), (16, 4), (12, 4)]);
                if matches!(art, Bike) {
                    path(&[(17, 9), (7, 9), (5, 17), (11, 17), (7, 6), (4, 6)]);
                    path(&[(11, 17), (17, 9)])
                } else {
                    path(&[(5, 17), (14, 17), (17, 10)])
                }
            }
            Car => {
                path(&[
                    (3, 18),
                    (3, 12),
                    (6, 5),
                    (18, 5),
                    (21, 12),
                    (21, 18),
                    (3, 18),
                ]);
                path(&[(4, 11), (20, 11)]);
                for i in [5, 17] {
                    path(&[(i, 14), (i + 2, 14)]);
                    path(&[(i, 18), (i, 21)])
                }
            }
            Hand | Talk => {
                path(&[
                    (3, 5),
                    (21, 5),
                    (21, 17),
                    (12, 17),
                    (7, 21),
                    (7, 17),
                    (3, 17),
                    (3, 5),
                ]);
                for i in [7, 12, 17] {
                    path(&[(i, 10), (i, 12)])
                }
            }
            Shield => {
                path(&[
                    (12, 2),
                    (21, 6),
                    (20, 14),
                    (16, 19),
                    (12, 22),
                    (8, 19),
                    (4, 14),
                    (3, 6),
                    (12, 2),
                ]);
                path(&[(8, 11), (11, 14), (16, 9)])
            }
            Bolt => path(&[
                (14, 2),
                (4, 14),
                (11, 14),
                (10, 22),
                (20, 9),
                (13, 9),
                (14, 2),
            ]),
            Wave => {
                for i in [6, 12, 18] {
                    path(&[(2, i), (6, i - 2), (12, i + 1), (18, i - 2), (22, i)])
                }
            }
            Plus => path(&[
                (9, 3),
                (15, 3),
                (15, 9),
                (21, 9),
                (21, 15),
                (15, 15),
                (15, 21),
                (9, 21),
                (9, 15),
                (3, 15),
                (3, 9),
                (9, 9),
                (9, 3),
            ]),
            Target => {
                ring(12., 12., 8.);
                ring(12., 12., 2.);
                for (a, b) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    path(&[(12 + 6 * a, 12 + 6 * b), (12 + 11 * a, 12 + 11 * b)])
                }
            }
            Twin => {
                ring(8., 12., 6.);
                ring(16., 12., 6.)
            }
            Star => path(&[
                (12, 2),
                (15, 9),
                (22, 12),
                (15, 15),
                (12, 22),
                (9, 15),
                (2, 12),
                (9, 9),
                (12, 2),
            ]),
            Blade => {
                path(&[(8, 14), (17, 4), (21, 3), (20, 8), (11, 17)]);
                path(&[(5, 11), (13, 19)]);
                path(&[(9, 15), (3, 21)])
            }
            Clock => {
                ring(12., 12., 9.);
                path(&[(12, 6), (12, 12), (17, 14)])
            }
            Pin => {
                ring(12., 10., 6.5);
                ring(12., 10., 1.5);
                path(&[(6, 13), (12, 22), (18, 13)])
            }
            Eye => {
                path(&[
                    (2, 12),
                    (7, 6),
                    (12, 5),
                    (17, 6),
                    (22, 12),
                    (17, 18),
                    (12, 19),
                    (7, 18),
                    (2, 12),
                ]);
                ring(12., 12., 3.)
            }
        }
    }
    pub fn dock(&self, slots: &[Slot<'_>]) {
        self.dock_with(slots, |i, x, y, accent| {
            self.icon(slots[i].art, x, y, 26., accent)
        });
    }
    /// A mode can paint a weapon sprite or a countdown instead of a line symbol.
    pub fn dock_with(&self, slots: &[Slot<'_>], paint: impl Fn(usize, f32, f32, u32)) {
        let l = self.layout;
        for (i, slot) in slots.iter().enumerate() {
            let r = l.slot(i, slots.len());
            let (x, y, w) = (r.x / l.k, r.y / l.k, r.w / l.k);
            let accent = if slot.active {
                SUN
            } else if slot.ready {
                MINT
            } else {
                MUTED
            };
            self.tile(
                x,
                y,
                w,
                76.,
                12.,
                tint(
                    if slot.active { SUN } else { 0xb2cedc },
                    if slot.active { 1. } else { 0.46 },
                ),
            );
            self.tile(
                x + 1.5,
                y + 1.5,
                w - 3.,
                73.,
                11.,
                tint(if slot.active { 0x493623 } else { NIGHT }, 0.96),
            );
            let compact = w < 28.;
            if !compact {
                paint(i, x + w * 0.5 - 13., y + 15., accent);
            }
            let key_w = if slot.key.len() > 1 { 34. } else { 23. };
            self.tile(
                x + (w - key_w) / 2.,
                y - 7.,
                key_w,
                19.,
                5.,
                c(if slot.active { SUN } else { 0xe0edf5 }),
            );
            self.center(slot.key, x + w / 2., y + 7., 14., NIGHT, key_w - 3.);
            self.center(
                slot.name,
                x + w / 2.,
                y + 62.,
                16.,
                if slot.ready { PAPER } else { MUTED },
                w - 5.,
            );
            if slot.fill > 0. {
                self.meter(x + 7., y + 68., w - 14., 3., slot.fill, accent);
            }
        }
    }
    pub fn identity(&self, mode: &str, detail: &str, stats: &[(&str, f32, u32)]) {
        self.surface(22., 22., 226., 64. + stats.len() as f32 * 25.);
        self.tile(35., 35., 38., 38., 11., c(0x18443f));
        self.icon(Mark::Campus, 42., 42., 24., MINT);
        self.text(mode, 85., 47., 19., PAPER);
        self.line(detail, pt(85., 69.), 14., MUTED, 153., false);
        for (i, (name, v, col)) in stats.iter().enumerate() {
            let y = 93. + 25. * i as f32;
            self.text(name, 36., y, 14., PAPER);
            self.meter(76., y - 10., 118., 8., *v, *col);
            self.center(
                &format!("{:.0}", v.clamp(0., 1.) * 100.),
                215.,
                y,
                14.,
                *col,
                36.,
            );
        }
    }
    pub fn toast(&self, s: &str, y: f32, color: u32) {
        let width =
            (text_width(self.font, s, 18) + 42.).clamp(138., (self.layout.w - 40.).min(530.));
        self.surface((self.layout.w - width) / 2., y, width, 42.);
        self.center(s, self.layout.w / 2., y + 28., 18., color, width - 24.);
    }
}

pub fn campus(g: &Game, s: &Scene, font: &Font) {
    use Mark::*;
    // The browser owns the touch controls. Leave room for both thumbs.
    #[cfg(target_arch = "wasm32")]
    let touch = crate::controls::nanhu_touch(
        i32::from(g.bike)
            | (i32::from(g.scooter) << 1)
            | (i32::from(g.driving) << 2)
            | (i32::from(g.bird) << 3)
            | (i32::from(g.trial) << 4)
            | (i32::from(g.mode == PlayMode::Invasion || g.trial) << 5),
    ) != 0;
    #[cfg(not(target_arch = "wasm32"))]
    let touch = false;
    let u = Hud::new(font);
    let l = u.layout;
    let (w, h) = (l.w, l.h);
    // Render the shared car interior behind prompts. Looking around,
    // dismounting or switching views restores the ordinary compact HUD.
    let cabin = g.driving
        && g.eye_view()
        && !g.vehicle_action_active()
        && g.head_pitch.abs() < 0.37
        && (g.yaw - g.face).cos() > 0.78;
    if cabin {
        crate::race::cockpit::draw(&u, g, g.velocity.length() * 3.6);
    }
    let hp = [(
        "生命",
        g.health / 100.,
        if g.health <= 30. { CORAL } else { MINT },
    )];
    let detail = if g.trial {
        "环校计时"
    } else if g.challenge.is_some() {
        "平稳通学"
    } else if touch {
        "南湖校区"
    } else {
        "南湖校区  /  F6 讲解"
    };
    u.identity(
        g.mode.label(),
        detail,
        if g.sightseeing() && g.health >= 100. {
            &[]
        } else {
            &hp
        },
    );
    let x = w - 248.;
    if (g.journal.workshop.target().is_some()
        || g.journal.active.is_some()
        || g.challenge.is_some()
        || g.deliveries.tracking.is_some())
        && g.pursuit.is_none()
    {
        u.surface(x, 22., 226., 89.);
    }
    if let Some(p) = &g.pursuit {
        let nearest = p
            .team()
            .min_by(|a, b| {
                a.guard
                    .distance_squared(g.p)
                    .total_cmp(&b.guard.distance_squared(g.p))
            })
            .unwrap_or(p);
        let d = nearest.guard - g.p;
        let v = p.escape_progress();
        u.surface(x, 22., 226., 90.);
        u.text(
            &format!("{}追捕  {:.0} m", nearest.who(), d.length()),
            x + 16.,
            50.,
            17.,
            PAPER,
        );
        direction_arrow(d, g.yaw, pt((x + 197.) * l.k, 43. * l.k), c(CORAL));
        u.meter(
            x + 16.,
            61.,
            194.,
            5.,
            if v > 0. { v } else { 1. - d.length() / 45. },
            if v > 0. { MINT } else { CORAL },
        );
        u.center(&p.status(), x + 113., 94., 15., SUN, 202.);
    } else if let Some((pack, run)) = g.journal.workshop.current() {
        let step = &pack.steps[run.index];
        u.center(
            &format!("{}  {}/{}", pack.title, run.index + 1, pack.steps.len()),
            x + 113.,
            46.,
            16.,
            MINT,
            202.,
        );
        u.center(
            &format!("{}  /  {}", STOPS[step.place].0, step.travel.label()),
            x + 113.,
            70.,
            17.,
            PAPER,
            202.,
        );
        let clock = if pack.limit == 0 {
            String::new()
        } else {
            format!(
                "  剩 {:.0} 秒",
                (f32::from(pack.limit) - run.elapsed).ceil()
            )
        };
        let action = if step.hold > 0 {
            format!("停留 {:.1}/{} 秒", run.held, step.hold)
        } else {
            format!("{:.0} m", g.p.distance(stop(step.place)))
        };
        u.center(&format!("{action}{clock}"), x + 113., 95., 15., SUN, 202.);
    } else if g.journal.active.is_some() {
        g.activity_hud(&u, x + 16., 24.);
    } else if let Some(ride) = &g.challenge {
        ride.hud(g, &u, x + 16.);
    } else if g.deliveries.tracking.is_some() {
        g.courier_panel(&u, x + 16., 24.);
    } else {
        u.surface(x, 22., 226., 89.);
        u.icon(Pin, x + 13., 34., 22., SUN);
        let name = match g.dorm {
            Some(zhiyuan::LIXIN) => "立心楼·艺设",
            Some(i) => zhiyuan::PLACES[i].name,
            None => STOPS[g.target_stop()].0,
        };
        let target = if g.path.is_empty() {
            "全部集齐".into()
        } else {
            format!("{}   {:.0} m", name, g.path_length())
        };
        u.center(&target, x + 116., 52., 17., PAPER, 151.);
        if let Some(p) = g.path.get(1) {
            direction_arrow(*p - g.p, g.yaw, pt((x + 201.) * l.k, 46. * l.k), c(SUN));
        }
        let status = if g.commuting && !g.path.is_empty() {
            let bands = commute::crossings(g.p, &g.path);
            bands.first().map_or("前方无减速带".into(), |(_, d)| {
                format!("前方减速带   {d:.0} m")
            })
        } else {
            format!("校园打卡     {} / 7", g.visited.count_ones())
        };
        u.text(&status, x + 17., 79., 15., MUTED);
        for i in 0..7 {
            u.tile(
                x + 17. + 28. * i as f32,
                91.,
                24.,
                5.,
                2.,
                c(if g.visited & (1 << i) != 0 {
                    SUN
                } else {
                    TRACK
                }),
            );
        }
    }
    if g.trial {
        u.surface(
            w / 2. - 85.,
            22.,
            170.,
            if g.best_trial.is_some() { 77. } else { 51. },
        );
        u.icon(Clock, w / 2. - 72., 36., 22., SUN);
        u.center(&trial_clock(g.elapsed), w / 2. + 12., 56., 23., PAPER, 120.);
        if let Some(best) = g.best_trial {
            u.center(
                &format!("最佳  {}", trial_clock(best)),
                w / 2.,
                85.,
                15.,
                MUTED,
                156.,
            );
        }
    }
    if g.ttl > 0. {
        u.toast(&g.toast, 121., SUN);
    }
    if g.bird {
        draw_circle(screen_width() / 2., screen_height() / 2., 7., WHITE);
        draw_circle(screen_width() / 2., screen_height() / 2., 5., c(0xc44235));
    }
    if h > 530. && !touch {
        map(g, s, font);
    }
    let vehicle = g.driving || g.bike;
    let (state, speed) = if let Some(action) = g.vehicle_action {
        (
            if action.entering { "上车" } else { "下车" },
            g.velocity.length(),
        )
    } else if g.driving {
        ("汽车", g.velocity.length())
    } else if g.bike {
        (
            if g.scooter { "滑板车" } else { "电动车" },
            g.velocity.length(),
        )
    } else if g.dodge_timer > 0. {
        ("侧闪", g.motion.step_speed)
    } else {
        (g.motion.name(), g.velocity.length())
    };
    let dashboard = g.eye_view()
        && g.view_vehicle() == Some(VehicleKind::Bike)
        && g.head_pitch.abs() <= 0.23
        && (g.yaw - g.face).cos() >= 0.72;
    let warning = if vehicle && g.motion.water > 0.13 {
        Some(if g.driving {
            "入水  C 下车游泳"
        } else if g.scooter {
            "入水  X 下车游泳"
        } else {
            "入水  F 下车游泳"
        })
    } else if g.bike && street::approaching(g.p, g.velocity) {
        Some("前方减速带  空格刹车")
    } else if vehicle && g.suspension.pulse > 0. {
        Some("减速带  注意减速")
    } else {
        None
    };
    if let Some(msg) = warning {
        u.toast(msg, h - 170., SUN);
    }
    if !dashboard && !cabin && !touch {
        let x = w - 204.;
        u.surface(x, h - 98., 182., 76.);
        u.text(state, x + 15., h - 67., 17., PAPER);
        u.center(
            &format!("{:02.0} km/h", speed * 3.6),
            x + 122.,
            h - 67.,
            18.,
            MINT,
            92.,
        );
        let hint = if g.bird {
            "B  返回地面".into()
        } else if g.driving {
            "空格  刹车   C  下车".into()
        } else if g.bike {
            "Shift 加速   空格 刹车".into()
        } else if g.can_dive() {
            "J 下潜   空格 上浮".into()
        } else if g.pursuit.is_some() {
            if g.dodge_cooldown > 0. {
                format!("侧闪  {:.1} 秒", g.dodge_cooldown)
            } else {
                "A / D + 空格  侧闪".into()
            }
        } else if g.motion.water > 0.3 {
            "Shift  加速游泳".into()
        } else if g.trial {
            "T  退出计时".into()
        } else if g.sightseeing() {
            "Shift  加速   空格  跳跃".into()
        } else if let Some(f) = g
            .raid
            .equipped_firearm_info()
            .filter(|_| g.has_firearm_rig())
        {
            format!("{}   {} 发", f.label(), g.raid.firearm_ammo(f).0)
        } else {
            format!("Tab   {}    左键攻击", g.weapon.label())
        };
        u.center(&hint, x + 91., h - 39., 14., MUTED, 162.);
    }
    if !touch && (!g.firearms_mode() || g.bird || vehicle) {
        let shortcut = if g.trial {
            Slot::new("T", "结束", Clock)
        } else if g.pursuit.is_some() {
            Slot::new("J", "下蹲", Shield)
        } else {
            Slot::new("F2", "手册", Book)
        };
        let main = if g.challenge.is_some() {
            Slot::new("J", "低速", Clock)
        } else if g.bird {
            Slot::new("B", "返回", Eye)
        } else if g.running() {
            Slot::new("Shift", "加速", Bolt)
        } else if !g.sightseeing() && !vehicle {
            Slot::new("Tab", g.weapon.label(), Blade)
        } else {
            Slot::new("G", "互动", Hand)
        };
        let mut slots = [
            Slot::new("M", "地图", Map),
            shortcut,
            Slot::new(
                "F",
                if g.bike && !g.scooter {
                    "下车"
                } else {
                    "电动车"
                },
                Bike,
            )
            .selected(g.bike && !g.scooter),
            Slot::new("X", if g.scooter { "下车" } else { "滑板车" }, Scooter).selected(g.scooter),
            Slot::new("C", if g.driving { "下车" } else { "汽车" }, Car).selected(g.driving),
            main,
        ];

        if g.running() && g.pursuit.is_none() {
            for slot in &mut slots[2..5] {
                slot.ready = false;
                slot.name = "停用";
            }
        }
        if cabin {
            // Keep the existing shortcuts, but let both gauges remain readable.
            let pitch = (w / 6.5).min(96.);
            let y = h - (h / 680.).min(w / 1170.) * 211. - 18.;
            u.tile(
                w * 0.5 - 3. * pitch,
                y,
                6. * pitch,
                29.,
                8.,
                tint(NIGHT, 0.86),
            );
            for (i, slot) in slots.iter().enumerate() {
                u.center(
                    &format!("{} {}", slot.key, slot.name),
                    w * 0.5 + (i as f32 - 2.5) * pitch,
                    y + 20.,
                    14.,
                    if slot.active { SUN } else { PAPER },
                    pitch - 5.,
                );
            }
        } else {
            u.dock(&slots);
        }
    }
    g.shop_book(font);
    if g.can_ask_lecturer(s) && g.ttl <= 0. {
        let x = w / 2. - 113.;
        let y = (h - 180.).max(h * 0.58);
        u.surface(x, y, 226., 48.);
        if touch {
            u.key("互动", x + 12., y + 13., 34., true);
        } else {
            u.key("G", x + 14., y + 13., 27., true);
        }
        u.text("请讲解师介绍玩法", x + 54., y + 31., 18., PAPER);
    } else if !g.prompt(font) {
        g.movement_prompt(font);
    }
}

pub fn weapon_icon(kind: invasion::FirearmKind) -> usize {
    use invasion::FirearmKind::*;
    match kind {
        AssaultRifle => 5,
        Shotgun => 6,
        RocketLauncher => 7,
        Smg => 8,
        SniperRifle => 9,
        Minigun => 10,
        GrenadeLauncher => 11,
        Flamethrower => 12,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn action_slots_keep_clear_of_corner_panels() {
        for (w, h) in [
            (560., 335.),
            (800., 450.),
            (960., 540.),
            (1280., 720.),
            (1920., 1080.),
            (2560., 1080.),
        ] {
            let l = Layout::new(w, h);
            for n in [6, 7, 8] {
                let left = l.slot(0, n);
                let right = l.slot(n - 1, n);
                assert!(left.x >= 216. * l.k && right.x + right.w <= w - 210. * l.k);
                assert!((left.x + right.x + right.w - w).abs() < 0.01);
                assert!(left.y + left.h < h);
            }
        }
    }
}
