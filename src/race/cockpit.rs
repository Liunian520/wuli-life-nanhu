//! Driver's-eye interior, drawn after the 3D camera. All shapes share one
//! design space with the origin at the bottom centre of the windscreen.
//! Vertex gradients give metal and leather a different response without an
//! extra texture, light, depth pass or change to the camera's near plane.
use super::*;
use macroquad::models::{Mesh, Vertex, draw_mesh};
use std::cell::RefCell;

const MINT: u32 = 0x59f5cf;
const GOLD: u32 = 0xffc363;
const RED: u32 = 0xff624b;
const WHITE_INK: u32 = 0xf0f9ff;
const BLACK_INK: u32 = 0x050a11;
const DIAL_X: f32 = 272.;
const DIAL_Y: f32 = -82.;
const HAND: f32 = 141.;
const HUB: Vec2 = Vec2::new(0., -43.);

thread_local! {
    static BUFFER:RefCell<Mesh>=const {RefCell::new(Mesh{vertices:Vec::new(),indices:Vec::new(),texture:None})};
}

struct Cabin<'a> {
    buf: &'a mut Mesh,
    origin: Vec2,
    // Physical pixels per design unit.
    scale: f32,
}

impl Cabin<'_> {
    fn flush(&mut self) {
        if self.buf.vertices.is_empty() {
            return;
        }
        draw_mesh(self.buf);
        self.buf.vertices.clear();
        self.buf.indices.clear();
    }
    fn quad(&mut self, points: [Vec2; 4], top: u32, bottom: u32) {
        // Keep even the densest wheel under Macroquad's batch limits.
        if self.buf.vertices.len() >= 3800 {
            self.flush();
        }
        let n = self.buf.vertices.len() as u16;
        for (i, p) in points.into_iter().enumerate() {
            let screen = self.origin + p * self.scale;
            self.buf.vertices.push(Vertex::new(
                screen.x,
                screen.y,
                0.,
                0.,
                0.,
                c(if i < 2 { top } else { bottom }),
            ));
        }
        self.buf
            .indices
            .extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    fn bar(&mut self, a: Vec2, b: Vec2, width: f32, color: u32) {
        let n = (b - a).normalize_or_zero().perp() * (width * 0.5);
        self.quad([a - n, b - n, b + n, a + n], color, color);
    }
    fn ring(&mut self, centre: Vec2, r: f32, inner: f32, rim: u32, face: u32) {
        let n = if r < 10. { 12 } else { 56 };
        let mut a = Vec2::X;
        for i in 1..=n {
            let b = Vec2::from_angle(2. * PI * (i as f32 / n as f32));
            self.quad(
                [
                    centre + a * r,
                    centre + b * r,
                    centre + b * inner,
                    centre + a * inner,
                ],
                rim,
                face,
            );
            a = b;
        }
    }

    fn dash(&mut self, half: f32, h: f32, g: &Game) {
        // A-pillars run into the dash at both edges. No rods across the road.
        for side in [-1., 1.] {
            let p = |x, y| pt(side * (half - x), y);
            for (inset, color, dark) in [
                (0., 0x1a252d, 0x070e15),
                (7., 0x62737e, 0x233541),
                (10., 0x37444f, 0x101924),
                (23., 0x192430, 0x050910),
            ] {
                self.quad(
                    [
                        p(-2., -h),
                        p(108. - inset, -h),
                        p(17. - inset, -152.),
                        p(-2., -152.),
                    ],
                    color,
                    dark,
                );
            }
            // Both rain arms pivot from below the windscreen. Reduced-motion
            // settings park them, and weather transitions fade the sweep.
            let sweep = if g.calm {
                0.
            } else {
                (g.weather_level() - 1.).clamp(0., 1.) * (1. - (g.time * 4.2).cos()) * 0.49
            };
            let mount = pt(side * half * 0.43 + 112., -138.);
            let axis = Vec2::from_angle(PI + 0.074 + sweep);
            let mid = mount + axis * 184.;
            let blade = Vec2::from_angle(PI + 0.033 + sweep * 1.2);
            self.bar(mount, mid, 6., 0x0a121b);
            self.bar(mid - blade * 115., mid + blade * 116., 5., 0x121c26);
            self.bar(
                mid - blade * 115. + pt(0., -2.),
                mid + blade * 116. + pt(0., -2.),
                1.,
                0x42515a,
            );
        }
        let top = |x: f32| -151. - 23. * (x / half).powi(2);
        // Padded, wrap-around dash and the aluminium separation strip.
        let bands = [
            (0., 0x586675),
            (3., 0x303d4b),
            (22., 0x18202b),
            (24., 0x526678),
            (27., 0x131d28),
            (31., 0x050b11),
            (34., 0x92a4b4),
            (37., 0x46596c),
            (42., 0x111820),
            (48., 0x283542),
            (100., 0x0c141f),
            (183., 0x04070e),
        ];
        for i in -32..32 {
            let a = half * i as f32 / 32.;
            let b = half * (i + 1) as f32 / 32.;
            let path = |x, dy| pt(x, top(x) + dy);
            for pair in bands.windows(2) {
                let [(up, light), (lo, dark)] = [pair[0], pair[1]];
                self.quad(
                    [path(a, up), path(b, up), path(b, lo), path(a, lo)],
                    light,
                    dark,
                );
            }
            self.bar(
                path(a, 39.),
                path(b, 39.),
                2.,
                if g.race.active && g.race.boost > 0. {
                    0x5affdf
                } else {
                    0x207d80
                },
            );
            for j in 0..3 {
                let x = a + (b - a) * j as f32 / 3.;
                self.bar(path(x, 17.), path(x + 3.8, 17.), 1.1, 0x899eaf);
            }
        }
        // Recessed trapezoidal vents and horizontal louvers.
        for side in [-1., 1.] {
            let p = |x, y| pt(side * (half - x), y);
            self.quad(
                [p(0., -105.), p(76., -98.), p(61., -41.), p(0., -34.)],
                0x84909b,
                0x344659,
            );
            self.quad(
                [p(0., -101.), p(71., -95.), p(57., -45.), p(0., -39.)],
                BLACK_INK,
                0x131d23,
            );
            for i in 0..5 {
                let a = i as f32;
                let y = -94. + a * 11.5;
                let end = p(64. - a * 2.8, y + 4. - a * 1.6);
                self.bar(p(0., y), end, 5., 0x202f39);
                self.bar(p(0., y - 2.), end - Vec2::Y * 2., 1.5, 0x536270);
            }
            self.bar(p(28., -70.), p(49., -70.), 6., 0xa2aeb5);
        }
        // Instrument binnacle. The bevel follows the two circular hoods.
        let hood = |x: f32| {
            -151. - 26. * (-((x.abs() - 263.) / 100.).powi(2)).exp()
                + 58. * ((x.abs() - 310.).max(0.) / 62.).powi(2)
        };
        for i in -31..31 {
            let x = i as f32 * 12.;
            let y = x + 12.;
            let a = pt(x, hood(x));
            let b = pt(y, hood(y));
            self.quad([a, b, pt(y, 0.), pt(x, 0.)], 0x2f3f4c, BLACK_INK);
        }
        // Paint the inset as a separate continuous band. Interleaving
        // overlapping trapezoids exposes vertical stripes on the left.
        for i in -31..31 {
            let x = i as f32 * 12.;
            let y = x + 12.;
            let a = pt(x, hood(x));
            let b = pt(y, hood(y));
            let p = |v: Vec2, d: f32| v + pt(-v.x * 0.003 * d, d);
            self.quad(
                [p(a, 9.), p(b, 9.), pt(y * 0.973, 0.), pt(x * 0.973, 0.)],
                0x04080c,
                0x162231,
            );
            self.bar(a, b, 2., 0x83919c);
            self.bar(p(a, 5.), p(b, 5.), 1.5, 0x0c1723);
        }
    }
    fn gauge(&mut self, side: f32, value: f32, accent: u32) {
        let centre = pt(side * DIAL_X, DIAL_Y);
        for (r, inner, outer, inside) in [
            (79., 75., BLACK_INK, 0x344452),
            (75., 72., 0xa7bac9, 0x425468),
            (72., 70., 0x29323b, 0x10151e),
            (70., 0., 0x142a38, 0x070b13),
        ] {
            self.ring(centre, r, inner, outer, inside);
        }
        let axis = |n: f32| Vec2::from_angle((146. + 248. * n).to_radians());
        for i in 0..=40 {
            let t = i as f32 / 40.;
            let d = axis(t);
            let major = i % 5 == 0;
            let active = t <= value;
            let color = if t >= 0.85 {
                RED
            } else if active {
                accent
            } else {
                0x375469
            };
            if i < 40 {
                let end = axis(t + 0.023);
                self.quad(
                    [
                        centre + d * 67.,
                        centre + end * 67.,
                        centre + end * 60.,
                        centre + d * 60.,
                    ],
                    color,
                    if active { color } else { 0x14202c },
                );
            }
            self.bar(
                centre + d * 60.,
                centre + d * if major { 51. } else { 56. },
                if major { 2. } else { 1. },
                if major { WHITE_INK } else { 0x82a1ad },
            );
        }
        // A tapered outer needle leaves the central readout unobstructed.
        let d = axis(value);
        let n = d.perp() * 3.8;
        self.quad(
            [
                centre + d * 68. - n,
                centre + d * 68. + n,
                centre + d * 45.,
                centre + d * 45.,
            ],
            WHITE_INK,
            accent,
        );
        self.bar(centre + pt(-14., 50.), centre + pt(14., 50.), 2., accent);
    }
    fn controls(&mut self, g: &Game, rev: f32) {
        // Shift lights and two separate pedal indicators.
        for i in 0..13 {
            let a = pt((i - 6) as f32 * 10., -118.);
            let col = if (i + 1) as f32 > rev * 13. {
                0x233748
            } else if i >= 11 {
                RED
            } else if i >= 8 {
                GOLD
            } else {
                MINT
            };
            self.bar(a - Vec2::X * 3.7, a + Vec2::X * 3.7, 6., col);
        }
        if !g.race.active || controls::touch_screen() {
            return;
        }
        for (level, y, color) in [
            (g.suspension.throttle.abs(), -64., MINT),
            (g.suspension.brake, -22., RED),
        ] {
            for i in 0..12 {
                let x = -477. + i as f32 * 7.;
                self.bar(
                    pt(x, y),
                    pt(x + 5., y),
                    9.,
                    if i as f32 + 0.5 <= level * 12. {
                        color
                    } else {
                        0x374858
                    },
                );
            }
        }
    }

    fn wheel(&mut self, g: &Game) {
        let rotation = Vec2::from_angle(
            wheel_angle(if g.race.active {
                g.race.steer
            } else {
                g.suspension.cabin_steer
            }) + PI * 0.5,
        );
        let point = |x, y| HUB + rotation.rotate(pt(x, y));
        for side in [-1., 1.] {
            let p = |x: f32, y| point(side * x, y);
            // Brushed paddles behind the two horizontal spokes.
            self.quad(
                [p(84., -66.), p(99., -72.), p(98., 23.), p(80., 24.)],
                0xa8bac9,
                0x263645,
            );
            self.bar(p(86., -54.), p(96., -54.), 2., BLACK_INK);
            if side > 0. {
                self.bar(p(91., -59.), p(91., -49.), 2., BLACK_INK);
            }
            self.quad(
                [p(25., -27.), p(138., -17.), p(134., 19.), p(22., 36.)],
                0x637683,
                0x0e1929,
            );
            self.quad(
                [p(39., -22.), p(126., -14.), p(122., 11.), p(42., 25.)],
                0x111d2c,
                0x02070d,
            );
            self.bar(p(49., 24.), p(132., 14.), 3., 0x8ba1ad);
            self.quad(
                [p(11., 29.), p(42., 24.), p(28., 124.), p(10., 127.)],
                0x445767,
                0x080d19,
            );
            self.bar(p(32., 39.), p(18., 115.), 5., 0x8fa4b0);
            for i in 0..3 {
                let x = 60. + i as f32 * 17.;
                let centre = p(x, 0.);
                self.ring(centre, 7., 0., 0x334659, 0x0d1823);
                self.bar(
                    p(x - 3., 0.),
                    p(x + 3., 0.),
                    1.7,
                    if i == 0 { MINT } else { WHITE_INK },
                );
            }
        }
        // A tapered D-rim, with separately shaded grip, double stitching
        // and a contrasting centre marker. All of these turn with the hub.
        let sections = if g.lite { 72 } else { 112 };
        let mut last = pt(0., -1.);
        for i in 0..sections {
            let a = 2. * PI * (i + 1) as f32 / sections as f32;
            let next = pt(a.sin(), -a.cos());
            let profile = |d: Vec2, r: f32| {
                let radius = r + 3. * d.x.powi(6);
                point(d.x * radius, (d.y * radius).min(110. + r - HAND))
            };
            let stripe = i == 0 || i == sections - 1;
            let bands = if stripe {
                [0x8c5216, 0xffdf9d, 0xffb938, 0xcb7515, 0x783c19]
            } else {
                [0x040912, 0x53616b, 0x27323f, 0x141e2a, 0x040811]
            };
            let curve = [156., 151., 143., 131., 125.];
            for j in 0..4 {
                let r = curve[j];
                let z = curve[j + 1];
                self.quad(
                    [
                        profile(last, r),
                        profile(next, r),
                        profile(next, z),
                        profile(last, z),
                    ],
                    bands[j],
                    bands[j + 1],
                );
            }
            if !stripe {
                self.bar(
                    profile(last, 131.),
                    profile(last.lerp(next, 0.58), 131.),
                    1.25,
                    0x74adbf,
                );
                if !g.lite && last.x.abs() > 0.54 {
                    self.bar(profile(last, 142.), profile(last, 144.), 1.4, 0x090d16);
                    self.bar(profile(last, 136.), profile(last, 138.), 1.3, 0x080f15);
                }
            }
            last = next;
        }
        self.ring(HUB, 54., 49., 0x080d14, 0x617283);
        self.ring(HUB, 49., 0., 0x18232d, 0x2e404f);
        self.ring(HUB, 30., 27., 0x74808c, 0xc6d3d7);
        self.ring(HUB, 27., 0., 0x111a25, 0x060c16);
        // An inset winged W mark, part of the rotating horn pad.
        for side in [-1., 1.] {
            let p = |x: f32, y| point(x * side, y);
            self.quad(
                [p(13., -9.), p(20., -9.), p(10., 11.), p(5., 11.)],
                0xe2f0f4,
                0x7f9aaa,
            );
            self.quad(
                [p(0., -6.), p(3., -6.), p(10., 11.), p(5., 11.)],
                MINT,
                0x33918c,
            );
            self.bar(p(0., -3.), p(7., 9.), 4., MINT);
            self.glove(p, side);
        }
    }

    fn glove(&mut self, p: impl Fn(f32, f32) -> Vec2, side: f32) {
        // Fixed elbow, moving wrist. Extend both forearms past the lower
        // frame edge even at full lock, then wrap fingers over the rim.
        let wrist = p(157., 16.);
        let elbow = pt(side * 274., 136.);
        let axis = (elbow - wrist).normalize();
        let n = axis.perp() * side;
        let sleeve = |x: f32, y: f32| wrist + axis * y + n * x;
        for (left, right, light, dark) in [
            (-35., 35., 0x3b4856, 0x0f1724),
            (-32., -21., 0x1f2c39, 0x080e19),
            (15., 20., 0x667885, 0x223041),
        ] {
            self.quad(
                [
                    sleeve(left, 0.),
                    sleeve(right, 0.),
                    sleeve(right * 1.85, 212.),
                    sleeve(left * 1.85, 212.),
                ],
                light,
                dark,
            );
        }
        for (start, end, light, dark) in [
            (14., 56., 0x131e2e, 0x283849),
            (26., 31., 0x83fae1, 0x37adac),
            (37., 44., 0xd9e7ef, 0x8099a5),
        ] {
            self.quad(
                [
                    sleeve(-36., start),
                    sleeve(36., start),
                    sleeve(38., end),
                    sleeve(-38., end),
                ],
                light,
                dark,
            );
        }
        // Padded leather back, knuckle guards and thumb seam.
        self.quad(
            [p(121., -27.), p(164., -31.), p(181., 21.), p(135., 43.)],
            0x496073,
            0x0c1420,
        );
        self.quad(
            [p(163., -29.), p(175., -16.), p(181., 22.), p(155., 33.)],
            0x243141,
            0x111e2e,
        );
        for j in 0..4 {
            let y = j as f32 * 12. - 29.;
            let x = if j == 3 { 132. } else { 123. };
            self.quad(
                [
                    p(x, y),
                    p(150., y - 3.),
                    p(154., y + 9.),
                    p(x + 2., y + 13.),
                ],
                0x060f1b,
                0x162635,
            );
            self.quad(
                [
                    p(x + 1., y + 1.),
                    p(146., y - 1.),
                    p(148., y + 8.),
                    p(x + 3., y + 11.),
                ],
                0xb1c0ca,
                0x506374,
            );
        }
        self.quad(
            [p(146., -29.), p(163., -27.), p(172., 13.), p(150., 21.)],
            0x6a7f92,
            0x243444,
        );
        self.quad(
            [p(145., -26.), p(156., -29.), p(165., 12.), p(154., 19.)],
            0x344155,
            0x0c1420,
        );
        self.bar(p(158., -21.), p(165., 7.), 3., MINT);
        self.quad(
            [p(110., -34.), p(125., -37.), p(141., 4.), p(118., 6.)],
            0x98aebb,
            0x1a2839,
        );
        self.quad(
            [p(108., -29.), p(112., -35.), p(121., 3.), p(113., -5.)],
            0x657d8e,
            0x111824,
        );
        self.quad(
            [p(118., 4.), p(132., -6.), p(152., 28.), p(134., 36.)],
            0x4f6476,
            0x162638,
        );
        self.bar(p(117., -15.), p(128., -20.), 2., 0x283d51);
        self.bar(p(124., 7.), p(136., 22.), 2., 0x80929d);
    }
}

// Display-only estimate for the automatic transmission. It must never feed
// back into the tyre model, acceleration, input handling or leaderboard.
pub(super) fn transmission(speed: f32, backwards: bool) -> (&'static str, f32) {
    if speed < 0.5 {
        return ("N", 0.11);
    }
    if backwards {
        return ("R", (0.12 + speed / 48.).min(1.));
    }
    let limits = [36., 66., 99., 133., 162., 192.];
    let index = limits.iter().position(|&n| speed < n).unwrap_or(5);
    let load = (speed / limits[index]).min(1.);
    (
        ["D1", "D2", "D3", "D4", "D5", "D6"][index],
        0.115 + 0.85 * load,
    )
}

pub(crate) fn draw(u: &overlay::Hud, g: &Game, speed: f32) {
    let l = u.layout;
    let logical = (l.w / 1170.).min(l.h / 680.);
    // A glance in ordinary driving moves the instruments with the car,
    // while the fixed racing camera stays centred.
    let look = if g.race.active {
        0.
    } else {
        (g.yaw - g.face).sin()
    };
    // Move the gauge labels and mesh together as the seat rebounds.
    let kick = g.suspension.bump.x * if g.calm { 22. } else { 100. };
    let centre = pt(l.w * 0.5 - 210. * look * logical, l.h + kick * logical);
    let (gear, rev) = transmission(speed, g.velocity.dot(dir(g.face)) < 0.);
    BUFFER.with_borrow_mut(|buf| {
        let mut mesh = Cabin {
            buf,
            origin: centre * l.k,
            scale: logical * l.k,
        };
        mesh.dash((l.w * 0.5) / logical + 210. * look.abs(), l.h / logical, g);
        mesh.gauge(-1., (speed / 200.).min(1.), MINT);
        mesh.gauge(1., rev, if rev > 0.85 { RED } else { GOLD });
        mesh.controls(g, rev);
        mesh.wheel(g);
        mesh.flush();
    });
    let label = |s: &str, x: f32, y: f32, size: f32, col, width: f32| {
        let p = centre + pt(x, y) * logical;
        u.center(s, p.x, p.y, size * logical, col, width * logical);
    };
    for (i, angle) in [208f32, 270., 332.].into_iter().enumerate() {
        let d = Vec2::from_angle(angle.to_radians()) * 40.;
        for (x, numbers) in [(-DIAL_X, ["50", "100", "150"]), (DIAL_X, ["2", "4", "6"])] {
            label(numbers[i], x + d.x, DIAL_Y + d.y + 4., 11., 0xafc5d8, 25.);
        }
    }
    label(&format!("{speed:.0}"), -DIAL_X, -68., 36., WHITE_INK, 81.);
    label("km/h", -DIAL_X, -46., 14., 0xbad1dd, 65.);
    label(
        gear,
        DIAL_X,
        -68.,
        34.,
        if gear == "R" { RED } else { GOLD },
        75.,
    );
    label("x1000 rpm", DIAL_X, -46., 12., 0xbad1dd, 80.);
    if !controls::touch_screen() {
        if !g.race.active {
            label("空格  刹车", 428., -69., 16., WHITE_INK, 117.);
            label("C  下车", 428., -36., 16., MINT, 117.);
            return;
        }
        label("油门", -435., -77., 14., 0xc0d4df, 65.);
        label("制动", -435., -35., 14., 0xc0d4df, 65.);
        for (i, split) in g.race.splits.iter().enumerate() {
            let time = if *split > 0. {
                race_clock(*split)
            } else {
                "—".into()
            };
            label(
                &format!("{}   {}", i + 1, time),
                432.,
                -87. + i as f32 * 28.,
                16.,
                if Some(*split) == g.race.best {
                    MINT
                } else {
                    0xd5e2ef
                },
                129.,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revs_drop_on_upshift_and_never_change_the_physics() {
        assert_eq!(transmission(0., true).0, "N");
        assert_eq!(transmission(15., true).0, "R");
        let mut previous = ("N", 0.);
        for i in 1..=190 {
            let next = transmission(i as f32, false);
            assert!((0. ..=1.).contains(&next.1));
            if previous.0 != next.0 && i > 1 {
                assert!(next.1 < previous.1);
            }
            previous = next;
        }
        assert_eq!(previous.0, "D6");
    }
}
