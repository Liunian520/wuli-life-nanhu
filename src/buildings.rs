//! Traced wings in campus metres. See docs/SURVEY.md for evidence and uncertainty.
use super::*;
pub mod hongshan;
mod park;
mod site;
use zhiyuan::PLACES;

impl Scene {
    // Route and inset use axis-aligned slices; the walking collider stays oriented.
    pub fn oriented_wall(&mut self, center: Vec2, angle: f32, w: f32, d: f32) {
        let u = dir(angle).perp();
        let (u, long, short) = if w >= d { (u, w, d) } else { (u.perp(), d, w) };
        let n = if angle.abs() < 0.001 {
            1
        } else {
            (long / 3.).ceil() as usize
        };
        let step = long / n as f32;
        // The bounding box of a skewed end wall can stick out several
        // metres into a side entrance. Subdivide only those end slices.
        let across = u.perp();
        let tiles = (short * u.x.abs().min(u.y.abs()) / 2.5).ceil().max(1.) as usize;
        for k in 0..n {
            let q = center + u * ((k as f32 + 0.5) * step - long * 0.5);
            let count = if k == 0 || k + 1 == n { tiles } else { 1 };
            let width = short / count as f32;
            let dim = u.abs() * step + across.abs() * width;
            for j in 0..count {
                let p = q + across * ((j as f32 + 0.5) * width - short * 0.5);
                self.wall(p.x, p.y, dim.x, dim.y);
            }
        }
    }
}

pub fn dorm_ids() -> impl Iterator<Item = usize> {
    PLACES.iter().filter_map(|p| p.residence)
}

// Floor counts are estimates where the elevations cannot be identified.
pub fn levels(i: usize) -> i32 {
    match i {
        1..=11 | 14..=19 | 27..=31 => 6,
        20..=26 => 7,
        39 | 40 | 42 => 6,
        _ => unreachable!("not a residence"),
    }
}

#[derive(Clone, Copy)]
pub struct Wing {
    pub center: Vec2,
    pub size: Vec2,
    pub angle: f32,
    pub floors: i32,
}
const fn wing(x: f32, z: f32, w: f32, d: f32, angle: f32, floors: i32) -> Wing {
    Wing {
        center: Vec2::new(x, z),
        size: Vec2::new(w, d),
        angle,
        floors,
    }
}

// Separate courtyards and skewed rows around the eastern perimeter.
pub const ACADEMIC: &[Wing] = &[
    // F3. Keep the player-reported name, trace the stepped roadside outline.
    wing(319., 33., 85., 22., 0., 6),
    // Chemistry: two equal bars joined on the east with a short return.
    wing(323.25, -75.5, 84.5, 20.5, 0., 6),
    wing(323.25, -15.75, 84.5, 20.5, 0., 6),
    wing(338.5, -45.625, 15.5, 39.25, 0., 6),
    // Resources: offset northern labs and a narrow spine, west court open.
    wing(303., -122.5, 42., 20., 0., 6),
    wing(345.5, -122.5, 43., 20., 0., 6),
    wing(328.6, -146.5, 8.2, 28., 0., 5),
    wing(299.5, -166., 34.5, 20., 0., 5),
    // Lixin: a splayed court with a central projecting stair.
    wing(424., -211.2, 53., 20.4, -0.266, 5),
    wing(464., -218., 31., 19., -0.087, 5),
    wing(479.8, -203.7, 17.8, 60., -0.087, 5),
    wing(403.4, -190., 15.7, 49., -0.01, 5),
    // North to south: Lixing, Liyan, Ligong, Lide. See docs/SURVEY.md.
    wing(470.7, -154.3, 50.6, 16.5, 0.085, 5),
    wing(473.1, -117.1, 46.4, 18.7, 0.39, 4),
    wing(467.7, -86.5, 51.6, 17.9, 0.326, 5),
    wing(433.5, -64.7, 54.5, 16.9, 0.25, 4),
    // D1: align the north wing with the lab footprint. Retain the two
    // southern bars from the local survey; the reference omits these.
    wing(116., 129., 24., 30., 0., 6),
    wing(142., 181., 81., 19., 0., 6),
    wing(142., 226., 81., 19., 0., 6),
    wing(110.5, 157.75, 13., 27.5, 0., 5),
    wing(176., 203.5, 13., 26., 0., 5),
    // D2 and D3: long and short laboratory buildings, department unconfirmed.
    wing(216., 173., 41., 107., 0., 4),
    wing(216., 263., 38., 57., 0., 4),
    // Roof breaks, set-back returns and the spine of the business park.
    wing(332., -170., 33., 20., -0.232, 5),
    wing(355.75, -45., 19., 17., 0., 4),
    wing(290.5, 46.25, 28.5, 4.5, 0., 6),
    wing(274.9, 36., 3.2, 4.6, 0., 5),
    wing(447.8, -124., 12.6, 34., -0.04, 3),
    wing(460.8, -105., 12., 14., 0.32, 3),
    wing(452., -76., 10.4, 14., 0.265, 3),
    wing(414.7, -77., 18., 14.5, 0.64, 4),
    wing(470., -137., 12., 19., 0.1, 3),
    // The civil engineering north bar steps back east of the west porch.
    wing(155., 124.5, 54., 21., 0., 6),
    wing(410., -169.4, 12., 14.9, 0.33, 5),
    wing(357.5, -174.25, 18.6, 19.5, 0., 5),
    wing(455.2, -204., 16.6, 9., -0.264, 5),
    wing(440., -212.5, 7.9, 33., -0.265, 6),
];

// Construction scene: canteen, four eastern and two western dormitories.
// Individual levels and progress are estimated from the campus view and
// the topped-out shell, not a statement of occupancy or room assignments.
pub const SITE: &[Wing] = &[
    wing(131., 477., 55., 73., 0., 4),
    wing(210., 443., 60., 21., 0., 11),
    wing(210., 503., 60., 21., 0., 11),
    wing(209., 563., 59., 21., 0., 11),
    wing(208., 623., 59., 21., 0., 11),
    wing(129., 565., 52., 21., 0., 11),
    wing(128., 623., 52., 21., 0., 11),
];

// Each traced wing belongs to one destination. Keep the same mapping for
// the map, hover, and navigation, including the oblique eastern rows.
pub fn academic_wings() -> impl Iterator<Item = (usize, Wing)> {
    let [civil, long, short] = zhiyuan::LABS;
    let [resources, chemistry, physics, ..] = zhiyuan::EAST;
    let [lide, ligong, liyan, lixing, lixin] = zhiyuan::PARK;
    [
        (physics, 0..1),
        (chemistry, 1..4),
        (resources, 4..8),
        (lixin, 8..12),
        (lixing, 12..13),
        (liyan, 13..14),
        (ligong, 14..15),
        (lide, 15..16),
        (civil, 16..18),
        (zhiyuan::CIVIL_SOUTH, 18..19),
        (civil, 19..20),
        (zhiyuan::CIVIL_SOUTH, 20..21),
        (long, 21..22),
        (short, 22..23),
        (resources, 23..24),
        (chemistry, 24..25),
        (physics, 25..27),
        (liyan, 27..29),
        (ligong, 29..30),
        (lide, 30..31),
        (liyan, 31..32),
        (civil, 32..33),
        (lixin, 33..34),
        (resources, 34..35),
        (lixin, 35..37),
    ]
    .into_iter()
    .flat_map(|(id, range)| ACADEMIC[range].iter().map(move |&wing| (id, wing)))
    .chain(central::TEACHING.map(|(id, x0, x1, z0, z1)| {
        (
            id,
            wing((x0 + x1) * 0.5, (z0 + z1) * 0.5, x1 - x0, z1 - z0, 0., 5),
        )
    }))
}

fn academic_entrances(s: &mut Scene) {
    for i in zhiyuan::LABS
        .into_iter()
        .chain([zhiyuan::CIVIL_SOUTH])
        .chain(zhiyuan::EAST)
    {
        let p = PLACES[i];
        let front = p.center + p.along().perp() * (p.depth * 0.5);
        let datum = if zhiyuan::PARK.contains(&i) {
            campus::terraces::height(front)
        } else {
            0.
        };
        s.origin = xyz(front, datum);
        s.yaw = p.angle;
        let w = if i == zhiyuan::LABS[0] { 17. } else { 12. };
        let blue = if zhiyuan::EAST.contains(&i) {
            0x255960
        } else {
            0x234864
        };
        s.cube(0., 1.8, 0.3, 9., 3.6, 0.64, 0x244860);
        for x in [-4.5, -2.25, 0., 2.25, 4.5] {
            s.cube(x, 1.8, 0.66, 0.12, 3.6, 0.1, 0xd8cbbb);
        }
        s.cube(0., 3.69, 1.34, w + 0.9, 0.28, 3.1, 0xece5d6);
        // Mount the name on the canopy lip so it remains legible from street level.
        s.cube(0., 4.72, 2.56, w, 1.81, 0.65, blue);
        let sign = if i == zhiyuan::LABS[0] {
            "土木工程教学实验中心"
        } else {
            p.name
        };
        s.board(sign, vec3(0., 4.72, 2.92), w - 0.12, 1.72, blue);
        if datum > 0. {
            let across = p.along() * 5.15;
            let outer = front + p.along().perp() * 7.08;
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
            campus::terraces::paving(
                s,
                [
                    front - across,
                    front + across,
                    outer + across,
                    outer - across,
                ],
                0.034,
                0xd5d7cc,
            );
        } else {
            s.floor(0., 3.55, 10., 7., 0.034, 0xd5d7cc);
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

pub fn districts(s: &mut Scene) {
    for (i, b) in ACADEMIC.iter().enumerate() {
        let datum = park::datum(i);
        s.origin = xyz(b.center, datum);
        s.yaw = b.angle;
        if datum > 0. {
            s.cube(
                0.,
                -0.5 * datum,
                0.,
                b.size.x + 0.08,
                datum + 0.03,
                b.size.y + 0.08,
                0x9c9c96,
            );
        }
        landmarks::wing(s, 0., 0., b.size.x, b.size.y, b.floors);
        elevation(s, i, *b);
        park::facade(s, i, *b);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
    courtyards(s);
    academic_entrances(s);
    hongshan::build(s);
    site::build(s);
    for (x, z, w, d) in [
        (89., 535., 0.2, 236.),
        (245., 535., 0.2, 236.),
        (167., 417., 156., 0.2),
        (167., 653., 156., 0.2),
    ] {
        s.wall(x, z, w, d);
        s.cube(x, 1.28, z, w, 2.56, d, 0x446782);
        s.cube(x, 2.56, z, w + 0.12, 0.14, d + 0.12, 0xf5c06b);
    }
}

fn elevation(s: &mut Scene, i: usize, b: Wing) {
    let h = b.floors as f32 * 3.6;
    let w = b.size.x;
    let d = b.size.y;
    let z = d * 0.5;
    let top = h + 0.68;
    // West-facing lab link and the studio entrance overlook different courts.
    if matches!(i, 3 | 11) {
        let x = -w * 0.5 - 0.83;
        let tint = if i == 3 { 0xe3d1a8 } else { 0xb37956 };
        for side in [-1., 1.] {
            let bay = (z - 10.) * 0.5;
            let middle = side * (8.8 + bay);
            for f in 1..b.floors {
                let y = f as f32 * 3.6;
                s.cube(x, y + 1.64, middle, 0.21, 2.58, 2. * bay, 0x36566a);
                s.cube(
                    x - 0.18,
                    y + 3.01,
                    middle,
                    0.86,
                    0.2,
                    2. * bay + 0.42,
                    0xe9e2d6,
                );
            }
            for j in -3..=3 {
                let dz = middle + bay * j as f32 / 3.;
                s.cube(x - 0.17, (h + 3.42) * 0.5, dz, 0.74, h - 3.32, 0.31, tint);
            }
        }
        if i == 11 {
            for j in -4..=4 {
                s.cube(
                    x - 0.18,
                    (h + 5.8) * 0.5,
                    j as f32 * 1.9,
                    0.84,
                    h - 5.4,
                    0.13,
                    0xe1d9cc,
                );
            }
            s.cube(x - 0.17, h + 0.11, 0., 1.43, 0.31, 16., 0xe1d9cc);
        }
    }
    match i {
        // The physics building has a broken rear edge and a dense service roof.
        0..=2 => {
            if i == 0 {
                // Clerestory on the long, eastern roof. The west bay steps toward Ligong Ave.
                s.cube(10., top + 1.71, 0., 34., 3.42, 11., 0x45748a);
                s.cube(10., top + 3.52, 0., 34.5, 0.36, 11.6, 0xebe9df);
                for j in 0..=14 {
                    s.cube(
                        -7. + j as f32 * 34. / 14.,
                        top + 1.67,
                        5.59,
                        0.13,
                        3.42,
                        0.18,
                        0xebe9df,
                    );
                }
            } else {
                for side in [-1., 1.] {
                    let front = side * (z + 0.78);
                    // Warm concrete sunbreakers stand proud of the dark glazing.
                    for j in 0..=25 {
                        let x = w * (j as f32 / 25. - 0.5);
                        if x.abs() < 6. {
                            continue;
                        }
                        s.cube(x, h * 0.5, front, 0.27, h + 0.9, 0.85, 0xe3d1a8);
                    }
                    for f in 1..=b.floors {
                        s.cube(0., f as f32 * 3.6, front, w + 0.28, 0.36, 0.93, 0xe3d1a8);
                    }
                }
            }
            for side in [-1., 1.] {
                for bay in 0..4 {
                    let x = side * (9. + bay as f32 * 8.);
                    if i == 0 && x > 0. && x < 30. {
                        continue;
                    }
                    s.cube(x, top + 0.43, -1., 4.36, 0.86, 2.31, 0xb7b3a8);
                    for offset in [-1., 1.] {
                        s.rod(
                            vec3(x + offset, top + 0.84, -1.),
                            vec3(x + offset, top + 1.14, -1.),
                            0.81,
                            0.81,
                            0x566268,
                            10,
                        );
                        s.oval(x + offset, top + 1.16, -1., 0.72, 0.72, 0x394851);
                    }
                }
                let x = side * (w * 0.5 - 8.25);
                s.cube(x, h * 0.5, z + 0.7, 5.08, h + 0.56, 1.62, 0x45748a);
                for j in -2..=2 {
                    s.cube(
                        x + j as f32 * 1.2,
                        h * 0.5,
                        z + 1.61,
                        0.17,
                        h + 0.5,
                        0.39,
                        0xd8cbbb,
                    );
                }
                s.oriented_wall(
                    b.center + b.size.y * 0.5 * Vec2::Y + pt(x, 0.7),
                    b.angle,
                    5.08,
                    1.62,
                );
                if i == 0 {
                    s.cube(x, top + 0.4, z + 0.6, 6.81, 0.36, 3.55, 0xb37956);
                }
            }
        }
        4 | 5 | 7 | 23 | 34 => {
            // Horizontal bands wrap the two sides of the fold on the north.
            for side in [-1., 1.] {
                let face = side * (z + 0.51);
                for f in 1..b.floors {
                    let y = f as f32 * 3.6;
                    s.cube(0., y, face, w + 0.06, 0.82, 0.29, 0xb39580);
                    s.cube(
                        0.,
                        y + 0.45,
                        face + side * 0.16,
                        w + 0.12,
                        0.11,
                        0.22,
                        0xe1d9cc,
                    );
                    s.cube(0., y + 1.18, face, w - 1.24, 1.24, 0.13, 0x36637a);
                }
                for j in 1..(w / 3.) as i32 {
                    s.cube(
                        j as f32 * 3. - w * 0.5,
                        h * 0.5,
                        face + 0.08 * side,
                        0.13,
                        h,
                        0.18,
                        0xe1d9cc,
                    );
                }
            }
            // Lawn-coloured roof areas, with a lower terrace at the east end.
            s.floor(0., 0., w - 5., d - 4., top, 0x989582);
            for j in [-1., 1.] {
                s.cube(0., top + 0.065, j * 4.2, w - 7., 0.12, 0.53, 0xb5b4a6);
            }
            for j in 0..(w / 6.) as i32 {
                s.cube(
                    4. + 5.4 * j as f32 - w * 0.5,
                    top + 0.24,
                    -2.6,
                    1.45,
                    0.48,
                    2.46,
                    0xe1d9cc,
                );
            }
            for x in [-w * 0.5 + 2., w * 0.5 - 2.] {
                s.cube(x, h * 0.5, z + 0.54, 2.46, h + 0.4, 1.6, 0xb39580);
            }
        }
        8..=11 | 35 | 36 => {
            if i == 36 {
                // The taller projection runs right through the folded roof.
                for side in [-1., 1.] {
                    s.cube(0., h * 0.5, side * (z + 0.53), w - 0.74, h, 0.21, 0x45748a);
                    for f in 1..=b.floors {
                        s.cube(
                            0.,
                            3.6 * f as f32,
                            side * (z + 0.63),
                            w,
                            0.32,
                            0.39,
                            0xd8cbbb,
                        );
                    }
                    for j in -2..=2 {
                        s.cube(
                            j as f32 * 1.51,
                            h * 0.5,
                            side * (z + 0.68),
                            0.09,
                            h,
                            0.1,
                            0xc7c0b1,
                        );
                    }
                }
                return;
            }
            if matches!(i, 10 | 11) {
                let side = if i == 11 { 1. } else { -1. };
                let x = side * (w * 0.5 + 0.76);
                s.cube(x, h * 0.5, 0., 0.29, h - 0.35, d - 0.6, 0x45748a);
                for j in 0..=b.floors {
                    s.cube(x, 3.6 * j as f32, 0., 0.65, 0.47, d, 0xb39580);
                }
                for j in 0..=16 {
                    s.cube(
                        x + side * 0.24,
                        h * 0.5,
                        d * (j as f32 / 16. - 0.5),
                        0.34,
                        h,
                        0.17,
                        0xd8cbbb,
                    );
                }
                let end = if i == 11 { -1. } else { 1. };
                for j in -5..=5 {
                    s.cube(
                        j as f32 * 1.24,
                        top + 0.55,
                        end * (z - 7.),
                        0.2,
                        0.78,
                        12.,
                        0xe1d9cc,
                    );
                }
            }
            // A deep reveal behind the fins and a broad studio roof monitor.
            let n = (w / 2.1) as i32;
            for j in 0..=n {
                let x = (w - 1.6) * (j as f32 / n as f32 - 0.5);
                s.cube(x, 0.5 * h + 1.9, z + 0.74, 0.21, h - 3.36, 1.36, 0xb37956);
            }
            s.cube(0., top + 0.71, 0., w * 0.56, 1.42, d * 0.52, 0x45748a);
            s.cube(0., top + 1.5, 0., w * 0.58, 0.19, d * 0.54, 0xebe9df);
        }
        12..=15 => {
            for j in 1..=b.floors {
                s.cube(0., 3.6 * j as f32, z + 0.87, w + 0.92, 0.24, 2.03, 0xe1d9cc);
            }
            s.cube(-w * 0.34, h * 0.5, z + 0.87, 3.74, h, 1.74, 0x45748a);
        }
        17 | 18 | 32 => {
            for side in [-1., 1.] {
                let x = side * (w * 0.5 - 6.);
                s.cube(x, 0.5 * h, z + 0.77, 7.6, h + 1.6, 2., 0xb39580);
                s.cube(x, 0.5 * h, z + 1.81, 4.1, h - 0.26, 0.09, 0x45748a);
                s.cube(x, top + 0.36, z - 1.44, 8.23, 0.32, 7.2, 0xebe9df);
                s.wall(b.center.x + x, b.center.y + z + 0.77, 7.6, 2.);
            }
        }
        21 | 22 => {
            // Long workshop sides face the approach road. Break up blank end
            // walls with glazed bands, projecting portal ribs and rooflights.
            for k in [-1., 1.] {
                let x = k * (w * 0.5 + 0.64);
                for y in [6.7, 11.7] {
                    s.cube(x, y, 0., 0.19, 2.55, d - 1.22, 0x45748a);
                    s.cube(x, y + 1.37, 0., 0.76, 0.18, d - 1.22, 0xebe9df);
                }
                let n = (d / 7.2).round() as i32;
                for j in 0..=n {
                    let u = (d - 1.) * (j as f32 / n as f32 - 0.5);
                    s.cube(x, h * 0.5, u, 1.32, h + 0.5, 0.62, 0xebe9df);
                }
                for j in 0..n / 2 {
                    let u = (d - 12.) * ((j as f32 + 0.5) / (n / 2) as f32 - 0.5);
                    s.cube(k * w * 0.24, top + 0.47, u, 9.2, 0.96, 4.32, 0x45748a);
                    s.cube(k * w * 0.24, top + 1.01, u, 9.54, 0.14, 4.63, 0xc7c0b1);
                }
            }
        }
        _ => {}
    }
}

fn courtyards(s: &mut Scene) {
    for (x, z, w, d) in [
        (301., -144., 26., 11.),
        (349., -146., 21., 12.),
        (299., -43., 33., 17.),
    ] {
        s.floor(x, z, w + 5., d + 5., 0.027, 0xe9deca);
        s.floor(x, z, w, d, 0.033, 0x94c876);
        for k in [-1., 1.] {
            let q = pt(x + k * w * 0.32, z);
            s.tree(q.x, q.y, 3);
            s.cube(q.x, 0.34, q.y + d * 0.4, 4.5, 0.62, 0.76, 0x4b652f);
        }
    }
    // Continue the existing verge around the east bend and between courtyards.
    for (i, (x, z)) in [
        (390., -204.),
        (393., -169.),
        (400., -90.),
        (390., -73.),
        (430., -166.),
        (458., -133.),
        (460., -48.),
        (490., -134.),
        (488., -96.),
        (278., -109.),
        (288., -109.),
        (349., -95.),
        (358., -108.7),
        (284., -1.6),
        (340., -1.),
        (121., 205.),
        (141., 205.),
        (155., 205.),
        (154., 158.),
        (174., 158.),
    ]
    .into_iter()
    .enumerate()
    {
        s.origin.y = campus::terraces::height(pt(x, z));
        s.tree(x, z, i as i32 + 2);
        s.origin.y = 0.;
    }
    campus::terraces::garden(s);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dorm_frontages_and_roads_do_not_cross_residence_bars() {
        let scene = world();
        assert_eq!(dorm_ids().count(), 32);
        for i in dorm_ids() {
            let p = PLACES[i];
            let u = p.along();
            let local = |v: Vec2| pt((v - p.center).dot(u), (v - p.center).dot(u.perp()));
            let half = pt(p.width, p.depth) * 0.5;
            for j in dorm_ids().filter(|j| *j > i) {
                let b = PLACES[j];
                let v = b.along();
                let gap = b.center - p.center;
                assert!(
                    [u, u.perp(), v, v.perp()]
                        .iter()
                        .any(|&axis| gap.dot(axis).abs()
                            >= half.x * axis.dot(u).abs()
                                + half.y * axis.dot(u.perp()).abs()
                                + 0.5
                                    * (b.width * axis.dot(v).abs()
                                        + b.depth * axis.dot(v.perp()).abs())),
                    "{} overlaps {}",
                    p.name,
                    b.name
                );
            }
            for r in &scene.roads {
                let a = local(r.a);
                let b = local(r.b);
                let normal = (b - a).perp();
                let mid = (a + b) * 0.5;
                let delta = mid.abs() - half - (a - b).abs() * 0.5;
                assert!(
                    delta.max_element() >= 0. || mid.dot(normal).abs() >= normal.abs().dot(half),
                    "{} intersects {:?} to {:?}",
                    p.name,
                    r.a,
                    r.b
                );
            }
            assert!(!clear(&scene.walls, p.center, 0.1));
            assert!(clear(&scene.walls, p.approach(), 2.2));
        }
    }
    #[test]
    fn teaching_lanes_stay_open_between_the_traced_wings() {
        let scene = world();
        for (a, b) in [
            (pt(106., 6.), pt(209., 6.)),
            (pt(148., -42.), pt(226., -42.)),
        ] {
            assert!(clear_segment(&scene.walls, a, b, 1.25), "{a:?} to {b:?}");
        }
        assert!(clear(&scene.walls, pt(152., -33.), 1.25));
        for id in zhiyuan::SCIENCE.into_iter().chain(zhiyuan::EAST) {
            let p = PLACES[id];
            assert!(clear(&scene.walls, p.approach(), 1.2), "{}", p.name);
            let mut count = 0;
            for (_, w) in academic_wings().filter(|(i, _)| *i == id) {
                assert!(
                    !clear(&scene.walls, w.center, 0.1),
                    "{} {:?}",
                    p.name,
                    w.center
                );
                count += 1;
            }
            assert!(count > 0);
        }
    }
    #[test]
    fn construction_and_linked_courts() {
        let scene = world();
        assert_eq!(SITE.len(), 7);
        assert_eq!(SITE[0].floors, 4);
        for i in 27..=31 {
            assert_eq!(levels(i), 6);
        }
        for w in SITE {
            assert!(!clear(&scene.walls, w.center, 0.1));
            assert!(w.center.x > 84. && w.center.x < 254.);
        }
        for i in [39, 40] {
            let b = PLACES[i].center;
            assert!(clear(&scene.walls, b - pt(0., 19.), 2.));
            for v in [pt(0., 38.), pt(19., 19.)] {
                assert!(!clear(&scene.walls, b - v, 0.1));
            }
        }
        assert!(clear(&scene.walls, pt(305., 550.), 2.2));
    }
}
