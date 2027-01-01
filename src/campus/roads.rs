//! Ground traces from 56889 B / R / D / L / F and the later roof mosaic.
//! X/Z are campus metres. Road profiles are estimates, not measured levels.
use super::*;
pub(super) mod entrance;
mod wayfinding;

// The drive between the two roundabouts excludes the tiled teaching
// forecourts. The west lab lane is classed by its use, not its width.
pub(crate) const BOXUE_DRIVE: f32 = 8.2;
// Phase I general plan dimensions. The cross street between halls
// is narrower than the drive along their west walls.
const COURT_DRIVE: f32 = 6.;
const HALL_LINK: f32 = 4.;
const HALL_Z: f32 = 230.5;
// The short white bars across the side streets stop at the kerbs. Exclude
// the parking aprons and keep narrow vehicle links in the asphalt network.
const LAB_SPUR: f32 = 6.2;
const DACHUANG_WIDTH: f32 = 8.4;
// Kerb-to-kerb fits. The east service drive stops at the southern link,
// and the two halves of Zhuoyue Avenue flank a 10.2 m planted strip.
pub(crate) const LAB_DRIVE: f32 = 6.2;
pub(crate) const SOUTH_LANE: f32 = 10.8;
pub(crate) const SOUTH_OFFSET: f32 = (SOUTH_LANE + 10.2) * 0.5;
const SOUTH_SPAN: f32 = 2. * SOUTH_LANE + 10.2;
pub(crate) const LINK_WIDTH: f32 = 23.6;
pub(super) const CIRCLE_ZEBRA: f32 = -172.5;
const EAST: f32 = 82.;
const WEST: f32 = -86.;
const HALF: f32 = 5.3;
const VERGE: f32 = 9.85;
const TOE: f32 = 12.35;
const KERB: f32 = 0.145;
const ISLANDS: [(f32, f32, f32, f32); 4] = [
    (-250., -217., 26., 16.5),
    (254., -213., 23., 11.5),
    (359., -323., 35., 25.),
    (-426., 416., 14., 6.35),
];

pub(super) fn distance(r: Road, p: Vec2) -> f32 {
    let v = r.b - r.a;
    let t = (p - r.a).dot(v) / v.length_squared();
    // The parking strip starts at a straight transverse edge. A round cap
    // here would classify the first two tree wells as part of the junction.
    if !(0. ..=1.).contains(&t) && (r.width == LINK_WIDTH || entrance::section(r)) {
        let u = v.normalize();
        let past = p - if t < 0. { r.a } else { r.b };
        let half = 0.5 * r.width;
        return half + past.dot(u).hypot((past.perp_dot(u).abs() - half).max(0.));
    }
    p.distance(r.a + v * t.clamp(0., 1.))
}
/// Narrow service drives are asphalt, even where a footpath is wider.
/// The radial approach segments extend underneath the planting islands.
pub fn on_road(s: &Scene, p: Vec2) -> bool {
    for (x, z, outer, inner) in ISLANDS {
        let r = p.distance_squared(pt(x, z));
        if r <= outer * outer {
            return r >= inner * inner;
        }
    }
    if let Some(on_avenue) = entrance::carriageway(p) {
        return on_avenue;
    }
    if (p.x + 7.).abs() <= 6.8 && ((500. ..517.).contains(&p.y) || (711. ..734.).contains(&p.y)) {
        return true;
    }
    s.roads
        .iter()
        .any(|r| r.carriageway && distance(*r, p) <= r.width * 0.5)
}

pub fn islands(mid: Vec2, k: f32) {
    for (x, z, r, inner) in ISLANDS {
        let p = mid + pt(x, z) * k;
        draw_circle(p.x, p.y, k * r, c(0xf6f0df));
        draw_circle(
            p.x,
            p.y,
            k * inner,
            c(if x == -426. { STONE } else { 0x749363 }),
        );
    }
}

// Piecewise linear stations shared by the rendered profile, feet, camera and wheels.
// Kerbs drop to street level at the crossings and the lab's service path.
const STATIONS: &[f32] = &[
    94., 107., 109., 116., 124., 126.5, 131.5, 134., 166., 222., 277., 308., 317., 320., 325.,
    328., 344., 359., 361.5, 366.5, 369., 379., 388., 390., 394., 396., 409., 412.,
];
fn lift(z: f32) -> f32 {
    if !(116. ..394.).contains(&z) {
        return 0.;
    }
    let knots = [
        (116., 0.),
        (166., 0.14),
        (222., 0.40),
        (277., 0.49),
        (308., 0.22),
        (320., 0.),
        (325., 0.),
        (344., 0.20),
        (361.5, 0.),
        (366.5, 0.),
        (379., 0.055),
        (390., 0.),
        (394., 0.),
    ];
    let i = knots.partition_point(|&(t, _)| t <= z);
    let (a, y) = knots[i - 1];
    let (b, h) = knots[i];
    y + (h - y) * (z - a) / (b - a)
}
fn lip(z: f32) -> f32 {
    KERB * ((z - 107.) / 2.)
        .min((390. - z) / 2.)
        .min(((z - 364.).abs() - 2.5) / 2.5)
        .min(((z - 322.5).abs() - 2.5) / 3.)
        .clamp(0., 1.)
}
// Drop just the east kerb for the west approach to the civil engineering lab.
fn kerb_profile(x: f32) -> fn(f32) -> f32 {
    if x > EAST {
        |z| lip(z).min(KERB * (((z - 129.).abs() - 2.5) / 2.5).clamp(0., 1.))
    } else {
        lip
    }
}
pub(super) fn axial_grade(p: Vec2) -> f32 {
    if !(94. ..412.).contains(&p.y) {
        return 0.;
    }
    let d = (p.x - EAST).abs().min((p.x - WEST).abs());
    if d > TOE {
        return 0.;
    }
    let base = if p.x > 0. { lift(p.y) } else { 0. };
    if d <= HALF {
        return base;
    }
    (base + kerb_profile(p.x)(p.y)) * ((TOE - d) / (TOE - VERGE)).min(1.)
}

fn axial(s: &mut Scene, x: f32) {
    let height = |z| if x == EAST { lift(z) } else { 0. };
    let a = pt(x, 94.);
    let b = pt(x, 412.);
    s.roads.push(Road {
        a,
        b,
        width: 2. * HALF,
        carriageway: true,
    });
    for pair in STATIONS.windows(2) {
        let (z, t) = (pair[0], pair[1]);
        let band = |s: &mut Scene,
                    l: f32,
                    r: f32,
                    lo: &dyn Fn(f32) -> f32,
                    hi: &dyn Fn(f32) -> f32,
                    color| {
            let p = |u, h: f32, z| vec3(x + u, h + height(z), z);
            s.quad(
                [
                    p(l, lo(z), z),
                    p(r, hi(z), z),
                    p(r, hi(t), t),
                    p(l, lo(t), t),
                ],
                c(color),
                geometry::surface(color),
            );
        };
        let low = |_| 0.022;

        band(s, -HALF, HALF, &low, &low, TAR);
        for k in [-1., 1.] {
            let lip = kerb_profile(x + k * HALF);
            // Dropped ends run underneath the through road. Keep their
            // kerb and paving together, without changing the ride profile.
            let high = |q| {
                let rise = lip(q);
                0.022 + rise - 0.006 * (1. - rise / KERB)
            };
            band(s, k * HALF, k * HALF, &low, &high, 0x89887f);
            band(s, k * HALF, k * (HALF + 0.24), &high, &high, 0xc8bca7);
            band(s, k * (HALF + 0.24), k * VERGE, &high, &high, STONE);
            if lip(z) > 0. && lip(t) > 0. {
                band(
                    s,
                    k * (HALF + 2.83),
                    k * (HALF + 3.12),
                    &|q| 0.031 + lip(q),
                    &|q| 0.031 + lip(q),
                    0xcbab67,
                );
            }
            let edge = |j| vec3(x + k * VERGE, height(j) + high(j), j);
            let toe = |j| vec3(x + k * TOE, 0.003, j);
            let apron = x == EAST && k > 0. && z >= 126.5 && t <= 131.5;
            s.quad(
                [edge(z), toe(z), toe(t), edge(t)],
                c(if apron { STONE } else { 0x94c876 }),
                2.,
            );
        }
    }
    for k in [-1., 1.] {
        // On 56889/D each small crown sits in a square pit inside the
        // paving. Lamps use a separate offset, clear of the guide strip.
        for j in 0..47 {
            let z = 112. + 6. * j as f32;
            if kerb_profile(x + k * HALF)(z) < KERB
                || (z - 322.).abs() < 6.
                || (z - 364.).abs() < 6.
            {
                continue;
            }
            let p = pt(x + k * (HALF + 1.29), z);
            if !clear(&s.walls, p, 1.4) || street::POSTS.iter().any(|q| q.distance(p) < 3.2) {
                continue;
            }
            for (half, h, col) in [(0.81, 0.033, 0x988e79), (0.68, 0.038, 0x67563c)] {
                let rim = [pt(-1., -1.), pt(-1., 1.), Vec2::ONE, pt(1., -1.)].map(|v| {
                    let q = p + v * half;
                    xyz(q, axial_grade(q) + h)
                });
                s.face(rim, c(col));
            }
            s.origin.y = axial_grade(p);
            s.scaled_tree(
                p.x,
                z,
                [4, 1, 7, 4, 5][j % 5],
                [0.53, 0.62, 0.58, 0.66][j % 4],
            );
            s.origin.y = 0.;
            if j % 5 == 1 {
                let q = pt(x + k * (HALF + 0.51), z + 2.9);
                s.origin.y = axial_grade(q);
                lamp(s, q.x, q.y);
                s.origin.y = 0.;
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Crossing {
    p: Vec2,
    width: f32,
    yaw: f32,
}
const fn zebra(x: f32, z: f32, width: f32, yaw: f32) -> Crossing {
    Crossing {
        p: Vec2::new(x, z),
        width,
        yaw,
    }
}
const EW: f32 = PI * 0.5;
const ZEBRAS: &[Crossing] = &[
    zebra(-403.5, 87., 10.6, EW),
    zebra(-250., 73., 10., 0.),
    zebra(-264., 87., 10.5, EW),
    zebra(-80., 74., 11.2, 0.),
    zebra(WEST, 103., 10.25, 0.),
    zebra(EAST, 103., 10.25, 0.),
    zebra(84., 74., 11.4, 0.),
    zebra(69., 87., 10.4, EW),
    zebra(98., 87., dividers::PAVED - 0.6, EW),
    zebra(239., 87., dividers::PAVED + 72. * dividers::SPLAY - 0.6, EW),
    // The inner drive crosses the gap between phases, then passes
    // the paired stripes either side of the turn between the two halls.
    zebra(188., 96., COURT_DRIVE - 0.45, 0.),
    zebra(188., 148., COURT_DRIVE - 0.45, 0.),
    zebra(188., 222.5, COURT_DRIVE - 0.45, 0.),
    zebra(188., 240., COURT_DRIVE - 0.45, 0.),
    zebra(245., HALL_Z, HALL_LINK - 0.3, EW),
    zebra(188., 285., COURT_DRIVE - 0.45, 0.),
    zebra(254., CIRCLE_ZEBRA, dividers::PAVED - 0.6, 0.),
    zebra(272., -231.86, LINK_WIDTH - 0.7, 0.76214),
    zebra(279.6, -199.4, 8.8, 2.05913),
    // Xiongchu: across BOTH directions before the nose, then the narrow
    // crossing on the northwest spur leading towards the lake.
    zebra(387.1992, -359.443, entrance::SPAN - 0.8, 0.71718),
    zebra(323.79535, -355.6287, 9.4, -0.82335),
    // Three junctions along Dachuang. The middle arm is a walk and
    // has no third zebra. Project each pair onto its own road segment.
    zebra(380.54, -113.5, DACHUANG_WIDTH - 0.5, -0.054002),
    zebra(381.13, -95.5, DACHUANG_WIDTH - 0.5, -0.013333),
    zebra(371., -104.23, LAB_SPUR - 0.5, EW - 0.07677),
    zebra(381.74, -49.7, DACHUANG_WIDTH - 0.5, -0.013333),
    zebra(381.97, -32.3, DACHUANG_WIDTH - 0.5, -0.013333),
    zebra(382., -4.5, DACHUANG_WIDTH - 0.5, 0.),
    zebra(382., 16.4, DACHUANG_WIDTH - 0.5, 0.),
    zebra(371.8, 7., LAB_SPUR - 0.5, EW),
    zebra(254., 7., dividers::PAVED - 0.6, 0.),
    zebra(254., 74., dividers::PAVED - 0.6, 0.),
    zebra(254., 102., LAB_DRIVE - 0.5, 0.),
    // The zebra crosses the short hall's service drive near its eastern end.
    zebra(229., 298., 5.1, EW),
    zebra(-80., -199., 11.5, 0.),
    zebra(84., -199., 11.5, 0.),
    zebra(-219., -217., BOXUE_DRIVE - 0.55, EW),
    zebra(224., -213.7, BOXUE_DRIVE - 0.55, EW - 0.0235),
    zebra(-255., 400., 10.5, 0.),
    zebra(-106., 412.1, 9.6, EW),
    zebra(WEST, 404., 10.3, 0.),
    zebra(EAST, 402., 10.3, 0.),
    zebra(254., 400., 10.4, 0.),
    zebra(-7., 551., SOUTH_SPAN - 0.6, 0.),
    zebra(-7., 573., SOUTH_SPAN - 0.6, 0.),
    zebra(-395.35, 44., 7.1, -0.01075),
];
pub(crate) fn crosswalks() -> impl Iterator<Item = (Vec2, Vec2)> {
    ZEBRAS
        .iter()
        .map(|c| (c.p, dir(c.yaw).perp() * 0.5 * c.width))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn export_markings(csv: &mut String) {
    use std::fmt::Write;
    for (p, d) in crosswalks() {
        let (a, b) = (p - d, p + d);
        writeln!(csv, "Z,{},{},{},{},5.2", a.x, a.y, b.x, b.y).unwrap();
    }
    for (x, z, r, inner) in ISLANDS {
        writeln!(csv, "I,{x},{z},{r},{inner},0").unwrap();
    }
}

pub(super) fn marking(s: &mut Scene, a: Vec2, b: Vec2, w: f32, col: u32) {
    // Split longitudinal stripes at the same slope breaks as the mesh.
    // A chord between two grades can pass right through the asphalt.
    let axial =
        a.x == b.x && (a.x - EAST).abs() < HALF && a.y.min(b.y) >= 94. && a.y.max(b.y) <= 412.;
    let height = |p| 0.043 + if axial { axial_grade(p) } else { grade(p) };
    let (mut start, end) = if axial && a.y > b.y { (b, a) } else { (a, b) };
    let n = (end - start).normalize().perp() * w * 0.5;
    let mut draw = |end: Vec2| {
        let (y, z) = (height(start), height(end));
        s.face(
            [
                xyz(start - n, y),
                xyz(start + n, y),
                xyz(end + n, z),
                xyz(end - n, z),
            ],
            c(col),
        );
        start = end;
    };
    if axial {
        for &z in STATIONS {
            if z > a.y.min(b.y) && z < end.y {
                draw(pt(a.x, z));
            }
        }
    }
    draw(end);
}
pub(super) fn on_island(p: Vec2) -> bool {
    ISLANDS
        .iter()
        .any(|&(x, z, r, _)| p.distance_squared(pt(x, z)) < (r + 1.).powi(2))
}

fn clear_line(r: Road, p: Vec2, roads: &[Road]) -> bool {
    let d = (r.b - r.a).normalize();
    !ISLANDS
        .iter()
        .any(|&(x, z, rad, _)| p.distance_squared(pt(x, z)) < (rad + 2.).powi(2))
        && !ZEBRAS
            .iter()
            .any(|c| p.distance_squared(c.p) < (c.width * 0.5 + 2.).powi(2))
        && !street::HUMPS
            .iter()
            .any(|h| p.distance_squared(h.p) < 3.1 * 3.1)
        && !roads.iter().any(|b| {
            b.carriageway
                && d.dot((b.b - b.a).normalize()).abs() < 0.97
                && distance(*b, p) < b.width * 0.5 + 2.8
        })
}
fn paint(s: &mut Scene, r: Road) {
    let d = (r.b - r.a).normalize();
    let len = r.a.distance(r.b);
    if dividers::flared(r)
        || entrance::section(r)
        || len < 5.
        || r.width < 9.5
        || (r.a.x == lake::CENTER.x && r.a.y < -355.)
    {
        return;
    }
    if r.a == pt(-7., 548.) {
        return;
    }
    let divided = (r.a.x + 7.).abs() == SOUTH_OFFSET && r.a.y >= 522.;
    let count = (len / 5.6).round().max(1.) as usize;
    for j in 0..count {
        let p = r.a.lerp(r.b, (j as f32 + 0.5) / count as f32);
        if !clear_line(r, p, &s.roads) {
            continue;
        }
        let h = d * (len / count as f32 * 0.5);
        let dash = d * 1.16;
        if r.a == pt(84., 87.) && (106. ..178.).contains(&p.x) {
            // Short double yellow centre section below the delineators.
            for sign in [-1., 1.] {
                let at = p + Vec2::Y * (0.18 * sign);
                marking(s, at - h, at + h, 0.105, 0xe5b34f);
            }
        } else {
            marking(
                s,
                p - dash,
                p + dash,
                0.145,
                if divided { LINE } else { 0xe5b34f },
            );
        }
        for side in [-1., 1.] {
            let at = p + d.perp() * side * (r.width * 0.5 - 0.37);
            if clear_line(r, at, &s.roads) {
                marking(s, at - h, at + h, 0.125, LINE);
            }
        }
    }
}

fn furniture(s: &mut Scene) {
    // Diamonds on the approach lanes and small drain grates at the gutter.
    for (x, z) in [
        (EAST + 2.65, 119.),
        (EAST + 2.65, 139.),
        (EAST - 2.65, 356.),
        (EAST - 2.65, 379.),
        (WEST + 2.65, 120.),
        (WEST - 2.65, 381.),
    ] {
        for u in [-1., 1.] {
            for v in [-1., 1.] {
                marking(s, pt(x + u * 0.55, z), pt(x, z + v * 1.46), 0.13, LINE);
            }
        }
    }
    for x in [EAST, WEST] {
        for k in [-1., 1.] {
            for j in 0..9 {
                let z = 119. + j as f32 * 34.;
                let q = pt(x + k * (HALF - 0.36), z);
                s.origin = xyz(q, grade(q));
                s.floor(0., 0., 0.48, 0.87, 0.052, 0x444c4b);
                for idx in -4..=4 {
                    s.floor(0., idx as f32 * 0.09, 0.44, 0.041, 0.057, 0x888d88);
                }
                s.origin = Vec3::ZERO;
            }
        }
        for i in 0..6 {
            let z = 131. + i as f32 * 46.;
            let x = x + if i % 2 == 0 { 1.6 } else { -1.6 };
            let h = grade(pt(x, z));
            for (r, y, col) in [
                (0.39, 0.036, 0x525659),
                (0.335, 0.043, 0x898c88),
                (0.21, 0.048, 0x747674),
            ] {
                s.oval(x, h + y, z, r, r, col);
            }
        }
    }
    for &cross in ZEBRAS {
        let n = dir(cross.yaw);
        let count = (cross.width / 0.96).round() as i32;
        for j in 0..count {
            let p = cross.p + n.perp() * cross.width * ((j as f32 + 0.5) / count as f32 - 0.5);
            marking(s, p - n * 2.6, p + n * 2.6, 0.45, LINE);
        }
    }
}

pub(super) fn finish(s: &mut Scene) {
    for j in 0..s.roads.len() {
        paint(s, s.roads[j]);
    }
    furniture(s);
    verges::build(s);
    wayfinding::build(s);
}

pub(crate) const DACHUANG: [Vec2; 6] = [
    Vec2::new(371., -212.),
    Vec2::new(377., -179.),
    Vec2::new(381., -105.),
    Vec2::new(382., -30.),
    Vec2::new(382., 56.),
    Vec2::new(382., 94.),
];

// From the small circle towards the underpass. The surface, central
// separator and westbound commute share these bends.
pub(super) const RAMP: [Vec2; 9] = [
    Vec2::new(254., -213.),
    Vec2::new(286., -196.),
    Vec2::new(311., -193.),
    Vec2::new(345., -198.),
    Vec2::new(379., -216.),
    Vec2::new(402., -232.),
    Vec2::new(458., -266.),
    Vec2::new(487., -253.),
    Vec2::new(501., -219.),
];

// The diagonal is two through lanes flanking a parking strip. Keep it
// distinct from the much narrower divided bend to the east of the circle.
fn circle_link(s: &mut Scene, hub: Vec2) {
    let center = pt(254., -213.);
    let forward = (hub - center).normalize();
    let at = |u, v| center + forward * u + forward.perp() * v;
    let half_bay = 4.4;
    let lane = LINK_WIDTH * 0.5 - half_bay;
    let mid = half_bay + lane * 0.5;
    let (start, end) = (39., 115.);
    // Butt the two approaches up to the parking row. The parking stalls
    // themselves are separate from the continuous through tracks.
    for (a, b) in [(center, at(start, 0.)), (at(end, 0.), hub)] {
        s.roads.push(Road {
            a,
            b,
            width: LINK_WIDTH,
            carriageway: true,
        });
    }
    strip(s, center, hub, LINK_WIDTH + 4.4, 0.008, STONE);
    strip(s, center, hub, LINK_WIDTH, 0.022, TAR);
    for side in [-1., 1.] {
        let x = mid * side;
        s.roads.push(Road {
            a: at(start, x),
            b: at(end, x),
            width: lane,
            carriageway: true,
        });
        for i in 0..14 {
            let u = start + 1.8 + i as f32 * 5.4;
            marking(s, at(u, x), at(u + 2.12, x), 0.13, LINE);
        }
        marking(
            s,
            at(start, half_bay * side),
            at(end, half_bay * side),
            0.12,
            LINE,
        );
    }
    // Three planted pockets at the south end and one break between rows.
    for (i, u) in [42., 49., 56., 86.].into_iter().enumerate() {
        let p = at(u, 0.);
        for (r, y, col) in [(2.93, 0.048, STONE), (2.59, 0.064, GRASS)] {
            s.oval(p.x, y, p.y, r, r, col);
        }
        s.scaled_tree(p.x, p.y, i as i32 + 2, 0.69);
    }
    for (a, b, n) in [(59., 83., 8), (89., 114., 8)] {
        for j in 0..=n {
            let u = a + (b - a) * j as f32 / n as f32;
            marking(s, at(u, -half_bay), at(u, half_bay), 0.11, LINE);
        }
    }
}

pub(super) fn districts(s: &mut Scene) {
    // Campus service roads, through links and the return behind the east labs.
    chain(s, 8.4, &[(-250., -32.), (-80., -32.)]);
    // The motor lane ends above the garden steps, west of Maths.
    pave(s, pt(170., -74.), pt(194., -74.), LAB_SPUR, true);
    curve_road(s, &RAMP, 9.);
    curve_road(s, &DACHUANG, DACHUANG_WIDTH);
    for points in [
        &[pt(194., -74.), pt(236., -74.), pt(254., -65.)][..],
        &[pt(254., -101.), pt(329., -101.), pt(381., -105.)],
        &[pt(254., 7.), pt(382., 7.)],
    ] {
        for pair in points.windows(2) {
            pave(s, pair[0], pair[1], LAB_SPUR, true);
        }
    }
    road(s, pt(381., -105.), pt(411., -97.), 8.);
    chain(s, 5., &[(379., -153.), (425., -153.)]);
    // The southern path stops short of the canteen. Route to each
    // forecourt, not to a single point in the centre of the park.
    chain(s, 4., &[(382., -41.), (430., -41.), (490., -43.)]);
    let [lide, ligong, liyan, lixing, lixin] = zhiyuan::PARK;
    for (id, from, width) in [
        (lide, pt(430., -41.), 4.),
        (ligong, pt(425., -96.), 3.2),
        (lixing, pt(425., -153.), 5.),
        (lixin, pt(375., -190.), 4.),
        (zhiyuan::LABS[0], pt(82., 129.), 4.),
        (
            zhiyuan::CIVIL_SOUTH,
            pt(188., zhiyuan::PLACES[zhiyuan::CIVIL_SOUTH].approach().y),
            4.,
        ),
    ] {
        road(s, from, zhiyuan::PLACES[id].approach(), width);
    }
    chain(s, 7.4, &[(254., 60.), (382., 60.)]);
    // Turnaround outside the smaller east courtyard. The walk continues
    // through the garden between the two staggered blocks.
    let center = pt(411., -97.);
    let ring = |i: i32| center + dir(i as f32 * TAU / 32.) * 6.5;
    for j in (0..32).step_by(2) {
        terraces::paving(s, [center, ring(j), ring(j + 1), ring(j + 2)], 0.029, TAR);
    }
    let yan = zhiyuan::PLACES[liyan].approach();
    chain(
        s,
        3.2,
        &[
            (411., -97.),
            (425., -96.),
            (434., -112.),
            (yan.x, yan.y),
            (432., -141.),
            (425., -153.),
        ],
    );
    // The north-south drive ends at the southern street, before the site.
    for (start, end) in [(87., 103.), (103., HALL_Z), (HALL_Z, 298.)] {
        pave(s, pt(188., start), pt(188., end), COURT_DRIVE, true);
    }
    chain(s, 5., &[(188., 298.), (188., 322.), (82., 322.)]);
    // Follow the short hall's south wall. The construction apron to the
    // south is not a second, parallel road.
    pave(s, pt(188., 298.), pt(254., 298.), 5.6, true);
    let long = zhiyuan::PLACES[zhiyuan::LABS[1]].approach();
    road(s, long, pt(254., long.y), 4.);
    // Aprons at the doorways are generated from the same geometry
    // as the walking surface in buildings::civil.
    chain(s, 3.5, pocket::EAST);
    // The transversal at the east mouth spans the lane between halls,
    // not the whole north-south street. Leave the adjoining walks intact.
    pave(s, pt(254., HALL_Z), pt(188., HALL_Z), HALL_LINK, true);
    // Southwest: separate the parking aisle from the road beneath the bridges.
    chain(
        s,
        10.,
        &[
            (-543., 435.),
            (-477., 425.),
            (-426., 416.),
            (-352., 414.),
            (-255., 413.),
            (WEST, 412.),
        ],
    );
    chain(
        s,
        9.,
        &[(-255., 566.), (-107., 566.), (-19., 562.), (5., 562.)],
    );
    chain(
        s,
        8.,
        &[
            (-111.5, 412.),
            (-114., 525.),
            (-114., 552.),
            (-107., 566.),
            (-107., 605.),
            (-107., 692.),
        ],
    );
    chain(s, 7.4, &[(-107., 605.), (-19., 605.)]);
    chain(s, 8., &[(-255., 692.), (-107., 692.)]);
    chain(s, 8., &[(-476., 687.), (-255., 692.)]);
    chain(s, 9., &[(EAST, 412.), (254., 412.), (350., 413.)]);
    chain(s, 7.4, &[(85., 668.), (250., 668.)]);
    chain(
        s,
        7.4,
        &[(82., 412.), (82., 474.), (83., 607.), (85., 668.)],
    );
    // Hui's lane tracks the gables rather than bisecting the courts.
    curve_road(
        s,
        &[
            pt(-402., 87.),
            pt(-412., 148.),
            pt(-429., 194.),
            pt(-446., 249.),
            pt(-453., 295.),
            pt(-450., 332.),
            pt(-439., 374.),
            pt(-426., 416.),
        ],
        7.5,
    );
    circle_link(s, entrance::HUB);
    entrance::build(s);
    for ((x, z, r, inner), bed) in ISLANDS.into_iter().zip([
        features::Island::West,
        features::Island::East,
        features::Island::North,
        features::Island::Southwest,
    ]) {
        s.oval(x, 0.027, z, r, r, TAR);
        s.oval(x, 0.049, z, inner + 0.55, inner + 0.55, STONE);
        if !matches!(bed, features::Island::Southwest) {
            s.oval(x, 0.068, z, inner, inner, GRASS);
        }
        features::island(s, pt(x, z), inner, bed);
        let p = pt(x, z);
        for j in -4..=4 {
            let h = inner * 2. / 9.;
            let off = j as f32 * h;
            let half = (inner * inner - (off.abs() + h * 0.5).powi(2))
                .max(0.)
                .sqrt();
            if half > 0.1 {
                s.wall(x, z + off, 2. * half, h);
            }
        }
        for i in 0..32 {
            let a = i as f32 * TAU / 32.;
            let next = (i + 1) as f32 * TAU / 32.;
            let q = p + dir(a) * (inner + 0.13);
            let t = p + dir(next) * (inner + 0.13);
            let len = q.distance(t);
            s.origin = xyz((q + t) * 0.5, 0.);
            s.yaw = (a + next) * 0.5;
            s.cube(0., 0.085, 0., len + 0.04, 0.17, 0.39, 0xb7b1a5);
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
        }
    }
}

pub(super) fn southern_arc(s: &mut Scene) {
    for side in [-1., 1.] {
        let x = if side > 0. { EAST } else { WEST };
        let a = if side > 0. { 84. } else { -80. };
        road(s, pt(a, 87.), pt(x, 94.), 10.6);
        axial(s, x);
        let mut arc = Vec::new();
        for j in 0..=22 {
            let t = j as f32 * PI / 44.;
            arc.push(pt(-2. + side * 84. * t.cos(), 412. + 84. * t.sin()));
        }
        curve_road(s, &arc, 10.6);
        let lane = -7. + side * SOUTH_OFFSET;
        let split = [
            arc[18],
            pt(-7. + side * 19., 499.),
            pt(-7. + side * 13., 505.),
            pt(lane, 513.),
            pt(lane, 522.),
        ];
        curve_road(s, &split, SOUTH_LANE);
        road(s, pt(lane, 522.), pt(lane, 759.), SOUTH_LANE);
        for j in 0..19 {
            let t = (j as f32 + 0.5) * PI / 38.;
            let p = pt(-2. + 73.45 * side * t.cos(), 412. + 73.45 * t.sin());
            s.origin.y = grade(p);
            s.scaled_tree(p.x, p.y, j, 0.61);
            s.origin.y = 0.;
        }
    }
    // A traversable Y junction, then two islands with an open break at the gym.
    s.oval(-7., 0.024, 500., 19., 10., TAR);
    s.floor(-7., 510.5, 13.6, 17., 0.026, TAR);
    s.floor(-7., 721., 13.6, 27., 0.026, TAR);
    // A median opening, shared by both carriageways and the transverse road.
    s.roads.push(Road {
        a: pt(-7., 548.),
        b: pt(-7., 576.),
        width: 10.2,
        carriageway: true,
    });
    s.floor(-7., 562., SOUTH_SPAN, 30., 0.026, TAR);
    // Yellow box between the two zebras at the sports hall access. Clip
    // each diagonal at the box instead of painting through the crossings.
    let box_point = |x, z| pt(-7. + x, 562. + z);
    for sign in [-1., 1.] {
        for j in -4..=4 {
            let shift = 2.5 * j as f32;
            let end = |x: f32| box_point(x, sign * (x + shift));
            marking(
                s,
                end((-4.85_f32).max(-6.9 - shift)),
                end(4.85_f32.min(6.9 - shift)),
                0.14,
                0xd9ae53,
            );
        }
        marking(
            s,
            box_point(4.85 * sign, -6.9),
            box_point(4.85 * sign, 6.9),
            0.17,
            0xd9ae53,
        );
        marking(
            s,
            box_point(-4.85, 6.9 * sign),
            box_point(4.85, 6.9 * sign),
            0.17,
            0xd9ae53,
        );
    }
    for (start, end) in [(517., 548.), (576., 711.)] {
        let len = end - start;
        let center = (start + end) * 0.5;
        s.wall(-7., center, 7.8, len - 4.);
        for (w, y, col) in [(10.2, 0.033, STONE), (9.5, 0.043, GRASS)] {
            s.floor(-7., center, w, len - w, y, col);
            for z in [start + w * 0.5, end - w * 0.5] {
                s.oval(-7., y, z, w * 0.5, w * 0.5, col);
            }
        }
        for i in 0..(len - 8.) as i32 {
            let z = start + 4. + i as f32;
            s.cube(
                -7. + 2.25 * (z * 0.20).sin(),
                0.37,
                z,
                2.2,
                0.67,
                1.38,
                HEDGE,
            );
            if i % 26 == 10 {
                lamp(s, -7., z);
            }
        }
    }
    for (z, k) in [(517., -1.), (711., 1.)] {
        for i in 0..9 {
            let p = pt(-7., z + k * (1. + i as f32 * 1.02));
            let v = pt(3.92 - 0.32 * i as f32, k * 1.55);
            strip(s, p - v, p + v, 0.28, 0.047, LINE);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coplanar_crossings_keep_the_footway_edge_below_the_paving() {
        let mut s = Scene::default();
        pave(&mut s, pt(-14., 0.), pt(0., 0.), 3.2, false);
        pave(&mut s, pt(0., -14.), pt(0., 14.), 10., true);
        let quads = s.parts[0].vertices.as_chunks::<4>().0;
        let [edge, foot, verge, road] = std::array::from_fn(|i| quads[i][0].position.y);
        assert!(edge < verge && verge < foot && foot < road);
    }

    #[test]
    fn coplanar_axial_drop_does_not_overlay_the_cross_street() {
        let mut s = Scene::default();
        axial(&mut s, WEST);
        let end = s
            .parts
            .iter()
            .flat_map(|m| &m.vertices)
            .filter(|v| v.position.z == 412. && v.normal.w == 1.)
            .map(|v| v.position.y)
            .collect::<Vec<_>>();
        assert!(!end.is_empty() && end.iter().all(|y| *y < 0.022), "{end:?}");
    }
    #[test]
    fn stripe_follows_the_asphalt_at_grade_changes() {
        let mut s = Scene::default();
        marking(&mut s, pt(EAST, 311.), pt(EAST, 305.), 0.125, LINE);
        let vertices = &s.parts[0].vertices;
        assert_eq!(vertices.len(), 8);
        for quad in vertices.as_chunks::<4>().0 {
            let middle = (quad[0].position + quad[2].position) * 0.5;
            assert!((middle.y - lift(middle.z) - 0.043).abs() < 1e-5);
        }
    }
    #[test]
    fn crossings_fit_roads_and_bands_stay_outside_the_paint() {
        let s = world();
        for cross in ZEBRAS {
            let n = dir(cross.yaw);
            for k in [-0.49, 0., 0.49] {
                let p = cross.p + n.perp() * k * cross.width;
                assert!(
                    s.roads.iter().any(|r| r.carriageway
                        && distance(*r, p) <= r.width * 0.5
                        && (r.b - r.a).normalize().dot(n).abs() > 0.99),
                    "floating crosswalk {p:?}"
                );
            }
            for h in street::HUMPS {
                let d = h.p - cross.p;
                assert!(
                    d.dot(n).abs() > 3. || d.dot(n.perp()).abs() > (h.span + cross.width) * 0.5,
                    "bump {:?} on zebra",
                    h.p
                );
            }
        }
    }
    #[test]
    fn halls_share_a_clear_drive_with_perpendicular_crossings() {
        let s = world();
        for (p, across) in [
            (pt(188., 148.), Vec2::X),
            (pt(188., 222.5), Vec2::X),
            (pt(188., 240.), Vec2::X),
            (pt(245., HALL_Z), Vec2::Y),
            (pt(69., 87.), Vec2::Y),
        ] {
            let (_, half) = crosswalks().find(|(q, _)| *q == p).unwrap();
            assert!(across.dot(half.normalize()).abs() > 0.999);
            for offset in [-2., 0., 2.] {
                let q = p + across.perp() * offset;
                assert!(clear_segment(&s.walls, q - half, q + half, 0.42), "{q:?}");
            }
        }
        for z in [HALL_Z - 0.96, HALL_Z, HALL_Z + 0.96] {
            assert!(clear_segment(&s.walls, pt(188., z), pt(254., z), 1.12));
        }
    }
    #[test]
    fn dachuang_crossings_follow_the_kerbs_and_keep_the_three_mouths_clear() {
        let s = world();
        let mut groups = [0; 3];
        for (p, half) in crosswalks()
            .filter(|(p, _)| (370. ..384.).contains(&p.x) && (-120. ..20.).contains(&p.y))
        {
            groups[if p.y < -70. {
                0
            } else if p.y < -20. {
                1
            } else {
                2
            }] += 1;
            let across = half.normalize();
            for offset in [-2., 0., 2.] {
                let q = p + across.perp() * offset;
                assert!(
                    clear_segment(&s.walls, q - half, q + half, 0.42),
                    "blocked zebra {q:?}"
                );
                for side in [-1., 1.] {
                    assert!(on_road(&s, q + half * side));
                    assert!(
                        !on_road(&s, q + (half + across * 0.45) * side),
                        "kerb {q:?}"
                    );
                }
            }
        }
        assert_eq!(groups, [3, 2, 3]);
    }
    #[test]
    fn laboratory_drives_are_asphalt_and_the_gym_box_has_two_open_crossings() {
        let s = world();
        for (p, across, span) in [
            (pt(254., 166.), Vec2::X, LAB_DRIVE),
            (pt(213., 298.), Vec2::Y, 5.6),
            (pt(213., HALL_Z), Vec2::Y, HALL_LINK),
            (pt(220., -74.), Vec2::Y, LAB_SPUR),
            (pt(245., -69.5), pt(-1., 2.).normalize(), LAB_SPUR),
            (pt(291., -101.), Vec2::Y, LAB_SPUR),
            (pt(355., -103.), pt(1., 13.).normalize(), LAB_SPUR),
            (pt(338., 7.), Vec2::Y, LAB_SPUR),
            (pt(188., 154.), Vec2::X, COURT_DRIVE),
            (pt(188., 274.), Vec2::X, COURT_DRIVE),
            (pt(-171., -217.), Vec2::Y, BOXUE_DRIVE),
            (pt(169., -215.), pt(-4., 170.).normalize(), BOXUE_DRIVE),
        ] {
            for sign in [-1., 1.] {
                let curb = across * sign * (span * 0.5);
                assert!(on_road(&s, p + curb * 0.98));
                assert!(!on_road(&s, p + curb * 1.09));
            }
        }
        for z in [551., 562., 573.] {
            assert!(clear_segment(&s.walls, pt(-22., z), pt(8., z), 0.46));
            assert!(on_road(&s, pt(-7., z)));
        }
    }

    #[test]
    fn driving_lanes_have_clear_centres_and_tracks() {
        let s = world();
        for &(x, z, r, i) in &ISLANDS {
            for k in 0..120 {
                let p = pt(x, z) + dir(k as f32 * TAU / 120.) * (i + r) * 0.5;
                assert!(
                    clear(&s.walls, p, 1.3),
                    "island at {x},{z} blocked at {p:?}"
                );
                assert!(
                    !s.solids
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|o| o.overlaps(p, 1.01, 0.095, 1.53)),
                    "island {x},{z} roadway obstacle at {p:?}"
                );
            }
        }
        for (j, r) in s.roads.iter().enumerate() {
            if !r.carriageway {
                continue;
            }
            let a = r.a;
            let b = r.b;
            let n = (b - a).normalize().perp();
            let steps = (a.distance(b) * 2.).ceil() as usize;

            let nearby: Vec<_> = s
                .solids
                .as_ref()
                .unwrap()
                .iter()
                .filter(|b| {
                    b.base < 2.25
                        && b.top > 0.095
                        && distance(*r, b.p) < r.width * 0.5 + b.radius.length() + 2.
                })
                .collect();
            for i in 0..=steps {
                let m = a.lerp(b, i as f32 / steps as f32);
                // Sample the actual carriageways. On the divided section
                // the former road centre runs through the delineators.
                let whole = [0., 0.24 * r.width, -0.24 * r.width];
                let separated = [-2.08_f32, -1.77, -1.47, 1.47, 1.77, 2.08]
                    .map(|z| z + z.signum() * dividers::spread(m.x));
                let bypass = [-2.08, -1.77, 0., 1.77, 2.08];
                // The inbound cycle lane occupies only the right edge of
                // the fork. The other carriageway keeps its full width.
                let fork = [-2.4, -1.7, 0., 1.32, 2.64, 4.4];
                let gate = [0., -3.8, 4.56];
                let tracks: &[f32] = if (a == pt(84., 87.) || dividers::flared(*r))
                    && (106. ..254.).contains(&m.x)
                {
                    &separated
                } else if RAMP[..5].windows(2).any(|pair| pair == [a, b])
                    && (285. ..347.).contains(&m.x)
                {
                    // Check the inside, centre and outside of both ramp lanes.
                    &[-3.1, -2.25, -1.62, 1.62, 2.25, 3.1]
                } else if a == pt(254., -213.) && (-177. ..58.).contains(&m.y) {
                    &bypass
                } else if entrance::section(*r) && r.width == entrance::INBOUND {
                    &fork
                } else if b == GATE {
                    &gate
                } else {
                    &whole
                };
                for &offset in tracks {
                    let q = m + n * offset;
                    if ISLANDS
                        .iter()
                        .any(|&(x, z, _, i)| q.distance(pt(x, z)) < i + 2.)
                    {
                        continue;
                    }
                    let y = grade(q) + lake::deck(q);
                    let hit = nearby
                        .iter()
                        .find(|o| o.overlaps(q, 1.01, y + 0.095, y + 1.53));
                    assert!(hit.is_none(), "road {j} {a:?} to {b:?} at {q:?}: {hit:?}");
                    let obstruction = s.walls.iter().find(|w| w.hit(q, 1.18));
                    assert!(
                        obstruction.is_none(),
                        "road {j} {a:?} to {b:?} at {q:?} near {:?}",
                        obstruction.map(|o| o.p)
                    );
                }
            }
        }
    }
}
