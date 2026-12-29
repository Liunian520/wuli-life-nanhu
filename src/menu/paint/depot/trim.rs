use super::*;

pub(super) fn right(l: &Layout, f: &Font, s: &str, x: f32, y: f32, size: f32, tone: u32) {
    l.text(
        f,
        s,
        x - text_width(f, s, 36) * size / 36.,
        y,
        size,
        c(tone),
    );
}

pub(super) fn outline(l: &Layout, r: Rect, w: f32, col: u32) {
    for bar in [
        Rect::new(r.x, r.y, r.w, w),
        Rect::new(r.x, r.y + r.h - w, r.w, w),
        Rect::new(r.x, r.y, w, r.h),
        Rect::new(r.x + r.w - w, r.y, w, r.h),
    ] {
        l.rect(bar, c(col));
    }
}
pub(super) fn tile(l: &Layout, r: Rect, selected: bool, hot: bool) {
    l.rect(
        r,
        c(if selected {
            0x163e49
        } else if hot {
            0x1c3649
        } else {
            0x132839
        }),
    );
    if selected || hot {
        outline(
            l,
            r,
            if selected { 2. } else { 1. },
            if selected { MINT } else { 0x5b8697 },
        );
    }
    if selected {
        let v = l.point(r.x + r.w, r.y);
        draw_triangle(
            v,
            v - Vec2::X * 19. * l.scale,
            v + Vec2::Y * 19. * l.scale,
            c(MINT),
        );
    }
}
pub(super) fn swatch(l: &Layout, at: Vec2, colors: [u32; 4]) {
    for (i, tone) in colors[..3].iter().enumerate() {
        let x = at.x + i as f32 * 17.;
        l.line(pt(x, at.y + 4.), pt(x + 3., at.y - 4.), 14., c(*tone));
    }
}
pub(super) fn badge(l: &Layout, f: &Font, r: Rect, label: &str, tone: u32) {
    l.rect(r, c(0x0a1e2e));
    l.rect(Rect::new(r.x, r.y, 3., r.h), c(tone));
    center(l, f, label, r.center().x, r.center().y + 5., 15., tone);
}

// A soft pool of light echoes the item color. Geometry is drawn beneath
// the transparent off-screen camera and never baked into the inventory art.
pub(super) fn backdrop(l: &Layout, r: Rect, tint: u32) {
    use macroquad::models::{Mesh, Vertex, draw_mesh};
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(25 * 13),
        indices: Vec::with_capacity(24 * 12 * 6),
        texture: None,
    };
    let tone = c(tint);
    for j in 0..=12 {
        for i in 0..=24 {
            let u = i as f32 / 24.;
            let v = j as f32 / 12.;
            let t = (1. - (u - 0.55).powi(2) * 2.6 - (v - 0.47).powi(2) * 2.).max(0.);
            let glow = t * t;
            let color = Color::new(
                0.06 + 0.06 * t + 0.19 * tone.r * glow,
                0.129 + 0.1 * t + 0.2 * tone.g * glow,
                0.19 + 0.12 * t + 0.24 * tone.b * glow,
                1.,
            );
            mesh.vertices.push(Vertex::new2(
                l.point(r.x + r.w * u, r.y + r.h * v).extend(0.),
                Vec2::ZERO,
                color,
            ));
            let k = j * 25 + i;
            if i > 0 && j > 0 {
                mesh.indices.extend([k - 26, k - 25, k, k - 26, k, k - 1]);
            }
        }
    }
    draw_mesh(&mesh);
    let ink = Color::new(0.65, 0.85, 1., 0.105);
    let p = r.center();
    let radius = r.h * 0.39;
    l.ring(p, radius, 1., ink);
    for i in 0..60 {
        let v = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 60.);
        l.line(
            p + v * (radius + 4.),
            p + v * (radius + if i % 5 == 0 { 12. } else { 7. }),
            1.,
            ink,
        );
    }
    for j in [-1., 1.] {
        for i in 0..7 {
            let x = (r.w * 0.5 - 21. - i as f32 * 9.) * j;
            l.line(
                p + pt(x, 0.),
                p + pt(x, if i == 0 { 9. } else { 4. }),
                1.4,
                ink,
            );
        }
    }
}

pub(super) fn header(l: &Layout, f: &Font, g: &Game, section: usize) {
    draw_rectangle(0., 0., l.w, l.h, Color::new(0.008, 0.025, 0.046, 0.78));
    l.rect(Rect::new(0., 0., WIDTH, HEIGHT), c(0x0b1826));
    outline(l, Rect::new(0., 0., WIDTH, HEIGHT), 1., 0x29445b);
    // Three folded panels around the central seam form the crate emblem.
    let poly = |a: (f32, f32), b: (f32, f32), d: (f32, f32), e: (f32, f32), tone| {
        let point = |(x, y)| l.point(x + 45., y + 41.);
        draw_triangle(point(a), point(b), point(d), c(tone));
        draw_triangle(point(a), point(d), point(e), c(tone));
    };
    poly((0., -21.), (20., -11.), (0., -1.), (-20., -11.), MINT);
    poly((-20., -8.), (-1.5, 1.5), (-1.5, 22.), (-20., 12.), 0x428b93);
    poly((1.5, 1.5), (20., -8.), (20., 12.), (1.5, 22.), 0x54c7b2);
    l.text(f, "仓库商店", 81., 54., 30., WHITE);
    l.text(f, "南湖突围    /    出击准备", 229., 51., 16., c(DIM));
    if g.stash_warning {
        l.text(f, "本次会话有效", 462., 51., 16., c(SUN));
    }
    let sum = g.extraction_bank.to_string();
    right(l, f, &sum, 853., 53., 23., SUN);
    let p = pt(832. - text_width(f, &sum, 36) * 23. / 36., 44.);
    l.ring(p, 9., 2., c(SUN));
    l.line(p - pt(2., -4.), p + pt(2., -4.), 3., c(SUN));
    right(l, f, "余额", p.x - 20., 50., 16., DIM);
    button(l, f, BACK, "返回准备   B", TILE);
    l.line(pt(24., 80.), pt(1034., 80.), 1., c(RULE));
    l.line(pt(24., 133.), pt(1034., 133.), 1., c(RULE));
    for (i, label) in TABS.iter().enumerate() {
        let r = tab(i);
        let sel = i == section;
        let hover = r.contains(l.local(mouse_position().into()));
        if sel || hover {
            l.rect(r, c(if sel { 0x143642 } else { 0x142a3b }));
            l.rect(
                Rect::new(r.x, r.y + r.h - 3., r.w, 3.),
                c(if sel { MINT } else { DIM }),
            );
        }
        let tone = if sel {
            MINT
        } else if i == 8 {
            SUN
        } else if hover {
            0xffffff
        } else {
            0xbad0dd
        };
        center(l, f, label, r.center().x, r.center().y + 6., 18., tone);
    }
}
