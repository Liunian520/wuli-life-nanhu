//! A borrowed stack of book bins. The route owns the solid; all the
//! moulding, tape and decals here are recessed inside its footprint.
use super::*;

const INK: u32 = 0x172537;
const TAPE: u32 = 0xffce39;
const PAPER: u32 = 0xfff1cf;
const PLASTIC: f32 = 31.;
const PRINT: f32 = 32.;

#[derive(Clone, Copy)]
struct Face {
    origin: Vec3,
    right: Vec3,
    out: Vec3,
}

impl Face {
    // Coordinates run left to right as seen from this side of the stack.
    fn quad(self, s: &mut Scene, points: [Vec2; 4], inset: f32, tint: u32) {
        let p = self.origin - self.out * inset;
        s.quad(
            points.map(|q| p + self.right * q.x + Vec3::Y * q.y),
            c(tint),
            if inset <= 0.05 { PRINT } else { PLASTIC },
        );
    }

    fn rect(self, s: &mut Scene, p: Vec2, size: Vec2, inset: f32, tint: u32) {
        let a = Vec2::X * (size.x * 0.5);
        let b = Vec2::Y * (size.y * 0.5);
        self.quad(s, [p - a - b, p + a - b, p + a + b, p - a + b], inset, tint);
    }

    fn cutout(self, s: &mut Scene, p: Vec2, radius: Vec2, inset: f32, tint: u32) {
        let mut last = [Vec2::ZERO; 2];
        for (i, (y, width)) in [(-1., 0.5), (-0.48, 1.), (0.48, 1.), (1., 0.5)]
            .into_iter()
            .enumerate()
        {
            let row = [-width, width].map(|x| p + pt(x, y) * radius);
            if i > 0 {
                self.quad(s, [last[0], last[1], row[1], row[0]], inset, tint);
            }
            last = row;
        }
    }

    fn badge(self, s: &mut Scene, scale: f32) {
        // Wide yellow cheeks, raised eyes and a split smile. The white
        // catches stay on the same side of both pupils, even from behind.
        let egg = 0xffcf46;
        let oval = |s: &mut Scene, p: Vec2, r: Vec2, d, col| {
            self.cutout(s, p * scale, r * scale, d, col);
        };
        self.rect(s, Vec2::ZERO, pt(2.65, 1.87) * scale, 0.039, PAPER);
        self.rect(s, Vec2::ZERO, pt(2.51, 1.73) * scale, 0.033, INK);
        oval(s, pt(0., -0.13), pt(1.03, 0.55), 0.026, egg);
        oval(s, pt(0., -0.49), pt(0.71, 0.21), 0.019, PAPER);
        for side in [-1., 1.] {
            let eye = pt(side * 0.54, 0.33);
            oval(s, eye, Vec2::splat(0.39), 0.026, egg);
            oval(s, eye, Vec2::splat(0.22), 0.014, INK);
            self.rect(
                s,
                (eye + pt(-0.055, 0.075)) * scale,
                Vec2::splat(0.105 * scale),
                0.,
                0xffffff,
            );
            oval(s, pt(side * 0.76, -0.17), pt(0.145, 0.082), 0.012, 0xf97965);
            let a = pt(side * 0.12, -0.25);
            let b = pt(side * 0.31, -0.105);
            let u = Vec2::Y * 0.045;
            self.quad(
                s,
                [a - u, b - u, b + u, a + u].map(|p| p * scale),
                0.008,
                INK,
            );
        }
        self.rect(s, pt(0., -0.25) * scale, pt(0.24, 0.09) * scale, 0.008, INK);
    }

    fn warning(self, s: &mut Scene, half_width: f32, h: f32) {
        let width = half_width * 2.;
        self.rect(s, Vec2::ZERO, pt(width, h + 0.044), 0.049, 0x171f24);
        let n = (width / 0.43).round().max(1.) as usize;
        let pitch = width / n as f32;
        for i in 0..n {
            let x = (i as f32 + 0.04) * pitch - half_width;
            self.quad(
                s,
                [
                    pt(x, -h * 0.5),
                    pt(x + 0.48 * pitch, -h * 0.5),
                    pt(x + 0.92 * pitch, h * 0.5),
                    pt(x + 0.44 * pitch, h * 0.5),
                ],
                0.043,
                TAPE,
            );
        }
    }

    fn bin(self, s: &mut Scene, p: Vec2, size: Vec2, blue: bool) {
        let (shell, edge, trim) = colors(blue);
        self.rect(s, p, size - Vec2::splat(0.036), 0.087, shell);
        self.rect(
            s,
            p + pt(0., size.y * 0.42),
            pt(size.x - 0.024, 0.102),
            0.065,
            edge,
        );
        self.rect(s, p + pt(0., size.y * 0.29), pt(0.37, 0.089), 0.072, INK);
        if blue {
            // A glimpse of differently bound books through the lower slot.
            let at = p - Vec2::Y * (size.y * 0.236);
            self.rect(s, at, pt(size.x * 0.78, 0.31), 0.079, trim);
            for (i, ink) in [PAPER, 0xe87842, 0x729da7, 0xdeb361, PAPER]
                .into_iter()
                .enumerate()
            {
                let x = (i as f32 - 2.) * 0.142;
                let height = [0.22, 0.25, 0.18, 0.245, 0.20][i];
                self.rect(
                    s,
                    at + pt(x, height * 0.5 - 0.137),
                    pt(0.126, height),
                    0.066,
                    ink,
                );
            }
        } else {
            for x in [-0.40, -0.28, 0.28, 0.40] {
                self.rect(
                    s,
                    p + pt(x * size.x, -0.063),
                    pt(0.048, size.y * 0.65),
                    0.069,
                    trim,
                );
            }
        }
    }
}

fn colors(blue: bool) -> (u32, u32, u32) {
    if blue {
        (0x18858a, 0x5fc9be, 0x123849)
    } else {
        (0xf7852b, 0xffbb48, 0xbf4b1b)
    }
}

pub(super) fn draw(s: &mut Scene, center: Vec2, half: Vec2, height: f32) {
    let mid = xyz(center, height * 0.5);
    // Two overlapping 6 m boxes cover the long wall and its near shadow.
    let offset = Vec3::X * (half.x * 0.5);
    if !s.needs_walker(mid - offset) && !s.needs_walker(mid + offset) {
        return;
    }
    let tall = height > 1.5;
    let rows = if tall { 2 } else { 1 };
    let cols = (half.x * 2. / 1.45).round().max(1.) as usize;
    let size = pt(half.x * 2. / cols as f32, height / rows as f32);
    let is_blue = |i: usize, row: usize| (i + row) % 3 == 1;

    // Side panels and one continuous, flat line of lids at collision height.
    // Draw no shared internal faces, and never register extra collision boxes.
    for sign in [-1., 1.] {
        let side = Face {
            origin: mid + Vec3::X * (sign * half.x),
            right: Vec3::NEG_Z * sign,
            out: Vec3::X * sign,
        };
        let col = if sign > 0. { cols - 1 } else { 0 };
        for row in 0..rows {
            let y = (row as f32 + 0.5) * size.y - height * 0.5;
            side.rect(
                s,
                pt(0., y),
                pt(2. * half.y, size.y),
                0.094,
                colors(is_blue(col, row)).0,
            );
            side.rect(s, pt(0., y + 0.26), pt(0.39, 0.097), 0.079, INK);
        }
        side.warning(s, half.y, 0.165);
        // The four corner guards and lid meet the collision silhouette;
        // the bin walls sit slightly inside them.
        for end in [-1., 1.] {
            let post = mid + vec3(sign * (half.x - 0.063), 0., end * (half.y - 0.063));
            for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                Face {
                    origin: post + out * 0.063,
                    right: Vec3::Y.cross(out),
                    out,
                }
                .rect(s, Vec2::ZERO, pt(0.126, height), 0., 0x25384b);
            }
        }
        let face = Face {
            origin: mid + Vec3::Z * (sign * half.y),
            right: Vec3::X * sign,
            out: Vec3::Z * sign,
        };
        face.rect(s, Vec2::ZERO, pt(2. * half.x, height), 0.099, INK);
        for row in 0..rows {
            for i in 0..cols {
                let p = pt(
                    (i as f32 + 0.5) * size.x - half.x,
                    (row as f32 + 0.5) * size.y - height * 0.5,
                );
                face.bin(
                    s,
                    p,
                    size,
                    is_blue(if sign > 0. { i } else { cols - 1 - i }, row),
                );
            }
        }
        face.warning(s, half.x, if tall { 0.24 } else { 0.17 });
        face.badge(s, if tall { 0.76 } else { 0.47 });
    }
    for i in 0..cols {
        let a = size.x * i as f32 - half.x;
        let b = a + size.x;
        for (l, r, col) in [
            (a, a + 0.034, INK),
            (a + 0.034, b, colors(is_blue(i, rows - 1)).1),
        ] {
            let corner = |x, z| xyz(center + pt(x, z), height);
            s.quad(
                [
                    corner(l, -half.y),
                    corner(l, half.y),
                    corner(r, half.y),
                    corner(r, -half.y),
                ],
                c(col),
                PLASTIC,
            );
        }
    }
}

#[cfg(test)]
#[test]
fn barricade_stays_inside_its_single_gameplay_solid() {
    for (width, height) in [(2.6, 1.04), (4.5, 2.35)] {
        let mut s = Scene::stage();
        let center = pt(-38., -119.);
        let half = pt(width, 0.52);
        draw(&mut s, center, half, height);
        assert!(s.solids.as_ref().unwrap().is_empty() && s.walls.is_empty());
        let vertices = s.parts.iter().flat_map(|m| &m.vertices);
        assert!((1..=1600).contains(&vertices.clone().count()));
        let mut lids = 0;
        for v in vertices {
            let delta = (v.position.xz() - center).abs() - half;
            assert!(delta.max_element() < 0.0001 && v.normal.is_finite());
            assert!((-0.0001..=height + 0.0001).contains(&v.position.y));
            if v.normal.y > 0.99 {
                assert_eq!(v.position.y, height);
                lids += 1;
            }
        }
        assert!(lids >= 4);
    }
}
