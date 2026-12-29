//! Raised overlays on the palm, knuckles and rotating cuff. Each inset is
//! attached to its own parent frame. No extra geometry on the fingertips.
use super::*;

struct Surface<'a> {
    b: &'a mut VfxBatch,
    f: Frame,
    origin: Vec3,
}

impl Surface<'_> {
    // A clipped octagon with a recessed skirt and bevelled shoulder. The
    // facing cap is three quads; the sidewall shares its normal rings.
    fn plate(&mut self, top: Vec3, size: Vec3, cut: f32, rim: u32, face: u32) {
        let f = self.f;
        let base = self.origin + f.at(top.x, top.y, top.z);
        let w = size.x * 0.5;
        let h = size.y * 0.5;
        let bevel = (cut * 0.52).min(2.5);
        let corner = |i: usize, inset: f32| {
            let x = w - inset;
            let y = h - inset;
            let m = cut - inset * 0.62;
            [
                vec2(-x + m, -y),
                vec2(x - m, -y),
                vec2(x, -y + m),
                vec2(x, y - m),
                vec2(x - m, y),
                vec2(-x + m, y),
                vec2(-x, y - m),
                vec2(-x, -y + m),
            ][i % 8]
        };
        self.b.push_smooth_grid(8, 2, |i, row| {
            let (inset, z, tilt, col) = match row {
                0 => (0., -size.z, 0., rim),
                1 => (0., -bevel, 0.38, rim),
                _ => (bevel, 0., 1., face),
            };
            let p = corner(i, inset);
            let chord = corner(i + 1, 0.) - corner(i + 7, 0.);
            let out = (f.x * chord.y - f.y * chord.x).normalize_or_zero();
            let n = out.lerp(f.z, tilt).normalize_or_zero();
            (base + f.at(p.x, p.y, z), Vec2::ZERO, c(col), n.extend(1.))
        });
        for strip in [[0, 1, 4, 5], [1, 2, 3, 4], [7, 0, 5, 6]] {
            let points = strip.map(|i| {
                let p = corner(i, bevel);
                base + f.at(p.x, p.y, 0.)
            });
            self.b
                .quad_uv(points, [Vec2::ZERO; 4], c(face), f.z.extend(1.));
        }
    }

    fn ink(&mut self, points: [[f32; 2]; 4], z: f32, color: u32) {
        self.b.quad_uv(
            points.map(|[x, y]| self.origin + self.f.at(x, y, z)),
            [Vec2::ZERO; 4],
            c(color),
            self.f.z.extend(1.),
        );
    }

    fn bar(&mut self, a: [f32; 2], d: [f32; 2], width: f32, z: f32, color: u32) {
        let a = Vec2::from_array(a);
        let d = Vec2::from_array(d);
        let u = (d - a).normalize_or_zero().perp() * (width * 0.5);
        self.ink(
            [
                (a - u).to_array(),
                (d - u).to_array(),
                (d + u).to_array(),
                (a + u).to_array(),
            ],
            z,
            color,
        );
    }

    fn race(&mut self, kit: Finish) {
        self.plate(
            vec3(0., 0., 26.),
            vec3(61., 40., 10.),
            6.,
            kit.rubber,
            kit.cloth,
        );
        // A pair of sweeping go-faster stripes and a checkered timing strip.
        self.ink(
            [[-26., -12.], [-21., -16.], [10., 16.], [0., 16.]],
            26.5,
            kit.panel,
        );
        self.ink(
            [[-16., -16.], [-11., -16.], [17., 16.], [12., 16.]],
            26.6,
            kit.tab,
        );
        self.ink(
            [[0., -16.], [19., -16.], [26., -9.], [26., 10.]],
            26.5,
            kit.rubber,
        );
        for row in 0..2 {
            for col in 0..4 {
                let x = -24. + col as f32 * 5.;
                let y = 5. + row as f32 * 5.;
                self.ink(
                    [[x, y], [x + 5., y], [x + 5., y + 5.], [x, y + 5.]],
                    26.9,
                    if (row + col) % 2 == 0 {
                        kit.rubber
                    } else {
                        kit.tab
                    },
                );
            }
        }
        for j in 0..3 {
            let x = 9. + j as f32 * 5.;
            self.bar([x, -12.], [x + 3., -8.], 1.6, 27., kit.panel)
        }
    }

    fn armor(&mut self, kit: Finish) {
        self.plate(
            vec3(0., -1., 25.),
            vec3(63., 44., 10.),
            8.,
            kit.rubber,
            kit.rubber,
        );
        for (i, (y, w)) in [(-14., 41.), (-2., 52.), (11., 57.)]
            .into_iter()
            .enumerate()
        {
            let z = 29. + i as f32 * 1.4;
            let col = if i == 1 { kit.panel } else { kit.cloth };
            self.plate(
                vec3(0., y, z),
                vec3(w, 15., 7. + i as f32 * 1.4),
                4.5,
                kit.rubber,
                col,
            );
            let x = w * 0.5 - 7.;
            for side in [-1., 1.] {
                self.bar(
                    [x * side, y - 2.],
                    [(x - 3.) * side, y + 2.],
                    2.5,
                    z + 0.5,
                    kit.tab,
                )
            }
            if i == 2 {
                self.bar([-9., y], [9., y], 3., z + 0.5, kit.rubber);
                self.bar([-6., y], [6., y], 1.6, z + 1., kit.tab);
            }
        }
    }

    fn street(&mut self, kit: Finish) {
        // Broad woven patch, overlaid cut-paper bolt and contrasting
        // running stitches. The pulls have their own raised rim.
        self.plate(
            vec3(0., 0., 25.),
            vec3(62., 41., 10.),
            6.,
            kit.panel,
            kit.cloth,
        );
        self.ink(
            [[-24., -10.], [-18., -15.], [12., 15.], [-7., 15.]],
            25.6,
            kit.panel,
        );
        self.ink(
            [[-6., -15.], [16., -15.], [25., 1.], [24., 14.]],
            25.6,
            kit.panel,
        );
        for (offset, z, col) in [(2., 26., kit.rubber), (-1., 26.6, kit.tab)] {
            self.ink(
                [
                    [-13. + offset, -3.],
                    [4. + offset, 0.],
                    [12. + offset, 14.],
                    [-2. + offset, 14.],
                ],
                z,
                col,
            );
            self.ink(
                [
                    [-9. + offset, -15.],
                    [-5. + offset, -15.],
                    [14. + offset, 4.],
                    [-2. + offset, 3.],
                ],
                z + 0.1,
                col,
            );
        }
        for i in 0..4 {
            let y = -10. + i as f32 * 6.;
            self.bar([21., y], [25., y + 3.], 1.5, 26.5, kit.tab);
            self.bar([-25., y + 3.], [-21., y], 1.5, 26.5, kit.rubber);
        }
    }
}

pub(super) fn back(b: &mut VfxBatch, mut f: Frame, wrist: Vec3, tips: Vec3, kit: Finish) {
    // A short closed fist must not drive the palm details over the cuff.
    f.y *= (wrist.distance(tips) / 0.084).clamp(0.66, 1.08);
    let mut surface = Surface {
        b,
        f,
        origin: wrist.lerp(tips, 0.46),
    };
    match kit.style {
        0 => {
            surface.plate(
                vec3(0., 0., 25.),
                vec3(58., 39., 10.),
                7.,
                kit.rubber,
                kit.cloth,
            );
            surface.plate(
                vec3(0., 0., 27.),
                vec3(50., 31., 4.),
                6.,
                kit.edge,
                kit.panel,
            );
            for i in 0..4 {
                let x = -14. + 8. * i as f32;
                surface.bar(
                    [x - 2., -6.],
                    [x + 3., 6.],
                    4.1,
                    27.5,
                    if i == 3 { kit.tab } else { kit.rubber },
                );
            }
            for side in [-1., 1.] {
                for i in 0..5 {
                    let x = -16. + 7. * i as f32;
                    surface.bar([x, side * 11.], [x + 3., side * 11.], 1.1, 27.55, kit.edge);
                }
            }
        }
        1 => surface.race(kit),
        2 => surface.armor(kit),
        _ => surface.street(kit),
    }
}

pub(super) fn knuckle(b: &mut VfxBatch, f: Frame, origin: Vec3, i: usize, kit: Finish) {
    let mut s = Surface { b, f, origin };
    match kit.style {
        0 => {
            s.plate(
                vec3(0., 0., 7.),
                vec3(16., 21., 13.),
                4.,
                kit.rubber,
                kit.panel,
            );
            s.bar([-4., 1.], [4., 1.], 1.6, 7.6, kit.edge);
        }
        1 => {
            s.plate(
                vec3(0., 0., 7.),
                vec3(15., 20., 12.),
                4.,
                kit.rubber,
                kit.panel,
            );
            for y in [-3., 2.] {
                s.bar([-4., y], [4., y], 2., 7.6, kit.rubber)
            }
        }
        2 => {
            s.plate(
                vec3(0., 0., 8.),
                vec3(18., 24., 15.),
                5.,
                kit.rubber,
                kit.panel,
            );
            s.plate(
                vec3(0., 0., 11.),
                vec3(12., 16., 4.),
                3.5,
                kit.cloth,
                kit.cloth,
            );
            s.bar([-3., 2.], [3., 2.], 2.3, 11.6, kit.tab);
        }
        _ => {
            let panel = if i == 1 || i == 2 { kit.tab } else { kit.panel };
            s.plate(vec3(0., 0., 6.), vec3(14., 15., 10.), 3., kit.rubber, panel);
            s.bar([-3., -3.], [3., 3.], 2., 6.6, kit.rubber);
        }
    }
}

pub(super) fn strap(b: &mut VfxBatch, f: Frame, wrist: Vec3, kit: Finish) {
    let at = |y| wrist + f.at(0., y, 0.);
    let (width, band) = match kit.style {
        1 => (41., kit.cloth),
        2 => (45., kit.rubber),
        _ => (42., kit.panel),
    };
    loft(
        b,
        f,
        &[
            (at(-38.), 0.01, 0.01, kit.rubber),
            (at(-38.), 38., 36., kit.rubber),
            (at(-31.), width, 39., kit.cloth),
            (at(-27.), width + 1., 40., kit.tab),
            (at(-24.), width, 39., band),
            (at(-6.), width - 1., 35., band),
            (at(-3.), width, 35., kit.cloth),
            (at(2.), 36., 28., kit.rubber),
            (at(5.), 0.1, 0.1, kit.rubber),
        ],
    );
    let mut s = Surface {
        b,
        f,
        origin: at(-15.),
    };
    match kit.style {
        1 => {
            s.plate(
                vec3(0., 0., 40.),
                vec3(47., 19., 8.),
                4.,
                kit.rubber,
                kit.panel,
            );
            for x in [-12., -1., 10.] {
                s.bar([x - 3., -5.], [x + 4., 5.], 5., 40.6, kit.rubber);
            }
        }
        2 => {
            s.plate(
                vec3(0., 0., 42.),
                vec3(52., 26., 12.),
                6.,
                kit.panel,
                kit.cloth,
            );
            s.plate(
                vec3(0., 0., 45.),
                vec3(34., 16., 5.),
                4.,
                kit.rubber,
                kit.rubber,
            );
            for x in [-8., 0., 8.] {
                s.bar([x, -4.], [x, 4.], 3.2, 45.6, kit.tab)
            }
        }
        _ => {
            s.plate(
                vec3(4., 0., 41.),
                vec3(52., 19., 9.),
                4.,
                kit.rubber,
                kit.cloth,
            );
            s.plate(
                vec3(-16., 0., 43.),
                vec3(19., 23., 10.),
                3.,
                kit.panel,
                kit.tab,
            );
            s.bar([-21., -6.], [-11., 6.], 2., 43.6, kit.rubber);
            s.bar([-21., 6.], [-11., -6.], 2., 43.7, kit.rubber);
            for x in [-1., 6., 13., 20.] {
                s.bar([x, 3.], [x + 4., 3.], 1.6, 41.6, kit.tab)
            }
        }
    }
}

// Contrasting suede palm, flex cut and herringbone grip. Unlike the nameplate,
// the lining is fixed to the palmar side through a full wrist roll.
pub(super) fn lining(b: &mut VfxBatch, palm: Frame, origin: Vec3, kit: Finish) {
    let f = Frame {
        x: -palm.x,
        y: palm.y,
        z: -palm.z,
    };
    let mut s = Surface { b, f, origin };
    s.plate(
        vec3(0., -4., 23.9),
        vec3(63., 51., 10.),
        9.,
        kit.rubber,
        kit.rubber,
    );
    for j in 0..5 {
        let x = if j % 2 == 0 { 4. } else { -4. };
        let y = -18. + j as f32 * 7.;
        for side in [-1., 1.] {
            s.bar(
                [x, y + 2.],
                [x + side * 18., y - 1.],
                2.5,
                24.4,
                dim_hex(kit.panel, 0.64),
            );
        }
    }
    s.bar([-23., -18.], [-23., -9.], 2., 24.6, kit.tab);
}
