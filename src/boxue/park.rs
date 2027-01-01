//! South of Boxue East, between the avenue and the eastern roundabout.
//! Clearings and forks follow the ground projection of 56889 B. Neither
//! survey elevations nor the details beneath the canopy are available.
use super::*;
use campus::Road;
use light::Seed;

mod bole;
mod foot;
pub(crate) use bole::{hedge as garden_hedge, lamp as garden_lamp};
mod flight;
mod meiling;
mod paving;
mod sculpture;
const STOPS: [Vec2; 2] = [Vec2::new(151., -166.), Vec2::new(182., -152.)];

// Generic groves also extend into this park. Keep their full-size trees
// off the stair, the clipped beds and the young trees on the open slope.
pub(crate) fn east_planting_reserved(p: Vec2) -> bool {
    flight::reserved(p)
        || meiling::frontage(p)
        || ((183. ..248.).contains(&p.x) && (-236. ..-217.).contains(&p.y))
        || ((154. ..226.).contains(&p.x) && (-206. ..-180.).contains(&p.y))
}

fn relief(p: Vec2) -> f32 {
    // Compact ellipses close with zero slope at the kerbs.
    let hill = |x, z, w, d, peak| {
        let q = (p - pt(x, z)) / pt(w, d);
        let weight = (1. - q.length_squared()).max(0.);
        peak * weight * weight
    };
    if p.y < -220. {
        // Leave the east bank and the two exits of the stone court level.
        let t = ((p.x - 250.) / 17.).clamp(0., 1.);
        let edge = t * t * (3. - 2. * t);
        // Ease into the paved fork at the foot of Meiling. The apron is
        // level with the lakeside path; the slope resumes behind its kerb.
        let t = ((p.y + 364.) / 15.).clamp(0., 1.);
        let ramp = t * t * (3. - 2. * t);
        return ramp
            * edge
            * (hill(262., -343., 45., 36., 6.35) + hill(287., -338., 31., 29., 3.30))
            + hill(234., -260., 31., 30., 3.7)
            + hill(212., -273., 19., 18., 1.42);
    }
    hill(142., -169., 43., 36., 5.45)
        + hill(123., -143., 24., 31., 1.85)
        + hill(176., -157., 37., 41., 3.75)
        + hill(182., -184., 27., 20., 2.62)
        + hill(202., -172., 27., 27., 1.93)
        + hill(148., -127., 34., 28., 1.55)
        + hill(209., -117., 29., 27., 1.1)
}

pub(super) fn height(p: Vec2) -> f32 {
    if (153. ..=170.).contains(&p.x) && (-81. ..=-67.).contains(&p.y) {
        return foot::landing(p).max(ground(p));
    }
    flight::height(p, ground(p))
}
fn ground(p: Vec2) -> f32 {
    if (192. ..=319.).contains(&p.x) && (-380. ..=-229.).contains(&p.y) {
        return relief(p);
    }
    if !(98. ..=239.).contains(&p.x) || !(-206. ..=-53.).contains(&p.y) {
        return 0.;
    }
    // Low rise around the lawn. The open centre and pads stay nearly level.
    let mut h = relief(p) + foot::lawn(p);
    for q in STOPS {
        let d = p.distance_squared(q);
        if d < 100. {
            let t = ((d.sqrt() - 3.6) / 6.4).clamp(0., 1.);
            h = relief(q) + (h - relief(q)) * t * t * (3. - 2. * t);
        }
    }
    h
}

fn land(s: &mut Scene, origin: Vec2, cols: i32, rows: i32) {
    // Align the two triangles of adjacent cells on the same shared edge.
    for j in 0..rows {
        for i in 0..cols {
            let p = origin + pt(i as f32, j as f32) * 1.25;
            let cell = [p, p + pt(0., 1.25), p + Vec2::splat(1.25), p + pt(1.25, 0.)];
            let verts = cell.map(|q| xyz(q, ground(q) - 0.009));
            if verts.iter().any(|v| v.y > -0.009) {
                s.quad(verts, c(0x8cb451), 25.);
            }
        }
    }
}

fn walk(s: &mut Scene, width: f32, knots: &[(f32, f32)]) {
    trail(s, width, knots, false);
}

fn trail(s: &mut Scene, width: f32, knots: &[(f32, f32)], flagstone: bool) {
    // Interpolate the traced waypoints, with a single normal shared by
    // the strips on both sides of each station. Short spans follow the hill.
    let at = |i: usize| Vec2::from(knots[i.min(knots.len() - 1)]);
    let mut pts = Vec::new();
    for i in 0..knots.len() - 1 {
        let (a, b) = (at(i), at(i + 1));
        let u = (b - at(i.saturating_sub(1))) * 0.5;
        let v = (at(i + 2) - a) * 0.5;
        let n = (a.distance(b) / 0.78).ceil() as usize;
        for j in 0..n {
            let t = j as f32 / n as f32;
            pts.push(a.lerp(b, t * t * (3. - 2. * t)) + (u * (1. - t) - v * t) * t * (1. - t));
        }
    }
    pts.push(at(knots.len() - 1));
    let last = pts.len() - 1;
    let w = width * 0.5;
    let row = |i: usize| {
        let n = (pts[(i + 1).min(last)] - pts[i.saturating_sub(1)])
            .normalize()
            .perp();
        [-w - 0.15, -w, -w + 0.105, 0., w - 0.105, w, w + 0.15].map(|a| {
            let p = pts[i] + n * a;
            xyz(p, height(p) + if a.abs() > w { 0.014 } else { 0.029 })
        })
    };
    let mut prev = row(0);
    for i in 1..=last {
        let next = row(i);
        if flagstone {
            paving::course(s, i, [prev[2], prev[4]], [next[2], next[4]]);
        }
        for j in 0..6 {
            let color = match j {
                2 | 3 if flagstone => continue,
                1 | 4 if flagstone => 0x84796b,
                0 | 5 => 0x91846d,
                1 | 4 => 0xbfa780,
                _ => 0xe2d4b9,
            };
            let mut strip = [prev[j], prev[j + 1], next[j + 1], next[j]];
            // At the west fork both paths share their first few metres.
            // Let the paving cover the overlapping kerb of the other leg.
            if knots[0] == (90., -93.) && matches!(j, 2 | 3) {
                for p in &mut strip {
                    p.y += (98. - p.x).clamp(0., 1.) * 0.013;
                }
            }
            s.quad(strip, c(color), 24.);
        }
        prev = next;
    }
    // A less dense polyline is enough for the map and clearance queries.
    for j in (0..last).step_by(6) {
        s.roads.push(Road {
            a: pts[j],
            b: pts[(j + 6).min(last)],
            width,
            carriageway: false,
        });
    }
}

// At a fork one continuous stone apron covers the converging edge bands.
fn junction(s: &mut Scene, p: Vec2, r: f32) {
    for j in 0..24 {
        let a = dir(j as f32 * TAU / 24.);
        let b = dir((j + 1) as f32 * TAU / 24.);
        // The flagstones have a higher crown than the sand-coloured paths.
        // Follow the grade in smaller rings so they cannot pierce the junction.
        let raised = p.y < -229.;
        let rings = if raised { 5 } else { 2 };
        let f = |q: Vec2| xyz(q, height(q) + if raised { 0.073 } else { 0.047 });
        for i in 0..rings {
            let t = i as f32 / rings as f32;
            let next = (i + 1) as f32 / rings as f32;
            s.quad(
                [
                    f(p + a * r * next),
                    f(p + b * r * next),
                    f(p + b * r * t),
                    f(p + a * r * t),
                ],
                c(0xe2d4b9),
                24.,
            );
        }
    }
}

fn walks(s: &mut Scene) {
    walk(
        s,
        2.5,
        &[
            (90., -93.),
            (104., -96.),
            (118., -113.),
            (122., -137.),
            (134., -152.),
            (155., -163.),
            (161., -176.),
            (154., -191.),
            (149., -209.),
        ],
    );
    walk(
        s,
        2.35,
        &[
            (90., -155.),
            (106., -148.),
            (122., -137.),
            (138., -126.),
            (149., -117.),
            (163., -134.),
            (179., -146.),
            (196., -155.),
            (212.80, -171.80),
        ],
    );
    foot::paths(s);
    walk(
        s,
        2.25,
        &[
            (137., -103.),
            (149., -117.),
            (174., -125.),
            (202., -120.),
            (228., -115.),
            (246., -115.),
        ],
    );
    walk(s, 2.2, &[(155., -163.), (167., -155.), (179., -146.)]);
    walk(
        s,
        2.1,
        &[(161., -176.), (177., -185.), (194., -179.), (196., -155.)],
    );
}

// Small dark fastener heads align with the two existing supports. They are
// decorative faces, not new colliders or changes to the seat dimensions.
fn bench_fasteners() -> [[Vec3; 4]; 16] {
    std::array::from_fn(|i| {
        let x = if i % 2 == 0 { -0.79 } else { 0.79 };
        if i < 10 {
            let p = vec3(x, 0.474, (i / 2) as f32 * 0.116 - 0.232);
            let a = Vec3::X * 0.018;
            let b = Vec3::Z * 0.014;
            [p - a - b, p + a - b, p + a + b, p - a + b]
        } else {
            let p = vec3(x, 0.63 + ((i - 10) / 2) as f32 * 0.118, -0.186);
            let a = Vec3::X * 0.018;
            let b = Vec3::Y * 0.014;
            [p - a - b, p + a - b, p + a + b, p - a + b]
        }
    })
}

#[cfg(test)]
#[test]
fn bench_fasteners_remain_on_existing_slats_and_supports() {
    for (i, face) in bench_fasteners().into_iter().enumerate() {
        let p = face.into_iter().sum::<Vec3>() * 0.25;
        assert!((p.x.abs() - 0.79).abs() < 1e-5);
        assert!(
            face.iter()
                .all(|v| { v.is_finite() && v.x.abs() <= 1.08 && (v.x.abs() - 0.79).abs() < 0.04 })
        );
        assert!((face[1] - face[0]).cross(face[3] - face[0]).length() > 0.0009);
        if i < 10 {
            assert!((p.y - (0.43 + 0.036)).abs() < 0.009);
            assert!((p.z - ((i / 2) as f32 - 2.) * 0.116).abs() < 1e-5);
            assert!(face.iter().all(|v| (v.z - p.z).abs() < 0.049));
        } else {
            assert!((p.z - (-0.223 + 0.029)).abs() < 0.009);
            assert!((p.y - (0.63 + ((i - 10) / 2) as f32 * 0.118)).abs() < 1e-5);
            assert!(face.iter().all(|v| (v.y - p.y).abs() < 0.0495));
        }
    }
}

fn bench(s: &mut Scene, p: Vec2, yaw: f32) {
    s.origin = xyz(p, height(p));
    s.yaw = yaw;
    for x in [-0.79, 0.79] {
        s.cube(x, 0.1, 0., 0.19, 0.62, 0.6, 0x958e80);
        s.cube(x, 0.62, -0.26, 0.065, 0.62, 0.07, 0x4e514a);
    }
    for j in -2..=2 {
        s.cube(0., 0.43, j as f32 * 0.116, 2.16, 0.072, 0.098, 0x925b38);
    }
    for j in 0..3 {
        s.cube(
            0.,
            0.63 + j as f32 * 0.118,
            -0.223,
            2.16,
            0.099,
            0.058,
            0xa46d40,
        );
    }
    for face in bench_fasteners() {
        s.face(face, c(0x756d60));
    }
    s.oriented_wall(p, yaw, 2.16, 0.6);
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
}

fn margin(paths: &[Road], p: Vec2, r: f32) -> bool {
    !flight::reserved(p)
        && paths.iter().all(|walk| {
            let ab = walk.b - walk.a;
            let t = (p - walk.a).dot(ab) / ab.length_squared();
            p.distance_squared(walk.a + ab * t.clamp(0., 1.)) > (walk.width * 0.5 + r).powi(2)
        })
        && STOPS.iter().all(|q| q.distance(p) > 3.7 + r)
}

// Low shrubs and small flowering sprays keep sight lines across the grass.
fn thicket(s: &mut Scene, p: Vec2, scale: f32, tone: u32, seed: &mut Seed) {
    for i in 0..7 {
        let q = p + dir(2.4 * i as f32) * scale * (0.16 * i as f32);
        let r = scale * (0.54 + 0.19 * seed.unit());
        let pivot = xyz(q, height(q) + 0.35 * r);
        let a = dir(1.36 * i as f32 + seed.unit());
        for j in 0..3 {
            let u = xyz(if j == 0 { a } else { a.perp() }, 0.) * r;
            let v = if j == 2 {
                xyz(a, 0.19) * r
            } else {
                Vec3::Y * r * 0.9
            };
            let col = if j == 2 { tone } else { 0x4d722d };
            s.quad(
                [pivot - u - v, pivot + u - v, pivot + u + v, pivot - u + v],
                shade(col, 0.92 + seed.unit() * 0.32),
                6.,
            );
        }
    }
}

fn plant(s: &mut Scene, start: usize) {
    let mut seed = Seed(48159);
    // Open NW meadow, a few tall accents on the ridge, then a denser
    // grove to the east. Avoid both sculpture courts and the path edges.
    for (x, z, w, d, count) in [
        (108., -170., 8., 30., 22),
        (130., -198., 21., 5., 7),
        (180., -197., 21., 5., 8),
        (134., -163., 10., 17., 3),
        (167., -174., 7., 14., 4),
        (206., -169., 22., 25., 32),
        (219., -131., 17., 31., 30),
        (180., -110., 22., 19., 18),
        (119., -130., 15., 7., 7),
        (150., -102., 8., 14., 6),
    ] {
        for i in 0..count {
            let p = pt(x + seed.signed() * w, z + seed.signed() * d);
            if !margin(&s.roads[start..], p, 1.75) || !clear(&s.walls, p, 3.75) {
                continue;
            }
            s.origin.y = height(p) - 0.08;
            let species = [4, 1, 6, 0, 5, 7, 4, 3, 2][i % 9];
            let scale = 0.6 + seed.unit() * 0.41;
            if p.y < -188. && (154. ..217.).contains(&p.x) {
                if (p.x - 181. - (p.y + 202.) * 0.5).abs() < 1.85 {
                    s.origin.y = 0.;
                    continue;
                }
                s.scaled_tree(p.x, p.y, species, scale * 0.68);
                s.rod(xyz(p, 0.), xyz(p, 1.08), 0.244, 0.22, 0xdcd8c7, 7);
            } else {
                s.scaled_tree(p.x, p.y, species, scale);
            }
            s.origin.y = 0.;
        }
    }
    for (x, z, spread, amount) in [
        (112., -186., 12., 21),
        (132., -174., 11., 8),
        (171., -174., 11., 14),
        (145., -148., 13., 12),
        (118., -126., 12., 17),
        (189., -139., 14., 18),
        (206., -169., 16., 21),
        (154., -105., 12., 13),
        (207., -117., 15., 18),
    ] {
        for i in 0..amount {
            let p = pt(x + seed.signed() * spread, z + seed.signed() * spread);
            let r = 0.55 + seed.unit() * 0.97;
            if !margin(&s.roads[start..], p, r * 1.53) || !clear(&s.walls, p, 1.) {
                continue;
            }
            let tone = [0x95a737, 0xa39e34, 0x709445, 0x466b35, 0xb45052, 0x659232][i % 6];
            thicket(s, p, r, tone, &mut seed);
        }
    }
}

impl Game {
    pub(crate) fn visit_garden(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.say("计时中无法传送".into());
            return;
        }
        let views = [
            (pt(319., -329.), pt(310., -328.), "梅岭公园"),
            (pt(297., -336.5), pt(282., -346.), "梅岭公园"),
            (pt(154., -162.6), STOPS[0], "博学东楼"),
            (pt(179., -146.), STOPS[1], "博学东楼"),
            (pt(-10., -257.), pt(-6., -276.), "博学主楼"),
            // Stand left of the axis so the third-person avatar does
            // not cover the red characters on the right of the planter.
            (pt(237.6, -195.2), pt(233.7, -191.3), "伯乐山"),
        ];
        let (p, look, name) = views[self.garden_stop];
        self.garden_stop = (self.garden_stop + 1) % views.len();
        self.reset_motion();
        self.clear_activity();
        self.p = p;
        self.h = grade(p);
        self.bird = false;
        self.driving = false;
        self.bike = false;
        self.scooter = false;
        self.suspension = Default::default();
        self.dorm = None;
        self.path.clear();
        self.face = (look.x - p.x).atan2(p.y - look.y);
        self.yaw = self.face;
        self.pitch = if self.garden_stop == 2 { -0.06 } else { 0.063 };
        self.zoom = 4.7;
        self.say(format!("{name}    /    O"));
    }
}

pub(crate) fn east_garden(s: &mut Scene) {
    let start = s.roads.len();
    land(s, pt(98., -206.), 113, 123);
    walks(s);
    flight::build(s);
    for p in [
        pt(122., -137.),
        pt(149., -117.),
        pt(137., -103.),
        pt(155., -163.),
        pt(161., -176.),
        pt(179., -146.),
        pt(196., -155.),
    ] {
        junction(s, p, 1.85);
    }
    for (i, p) in STOPS.into_iter().enumerate() {
        sculpture::court(s, p, i);
    }
    for (x, z, a) in [(140., -151., 2.62), (172., -155., 0.6)] {
        bench(s, pt(x, z), a);
    }
    foot::build(s);
    plant(s, start);
    bole::verge(s);
    meiling::build(s);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hill_planting_preserves_both_forks_and_the_lake_walk() {
        let scene = world();
        for (a, b) in [
            (pt(90., -93.), pt(102., -95.)),
            (pt(90., -155.), pt(103., -149.5)),
            (pt(246., -115.), pt(228., -115.)),
            (pt(165., -366.), pt(182., -367.)),
            (pt(182., -367.), pt(195., -370.)),
            (pt(195., -370.), pt(206., -366.8)),
        ] {
            assert!(
                clear_segment(&scene.walls, a, b, 0.65),
                "blocked path {a:?} to {b:?}"
            );
        }
        // Low hedges have no solid wall. Check the foliage itself against
        // both branches of the fork and the walk beside the science block.
        for (x, a, b, _) in bole::HEDGES {
            for i in 0..=100 {
                let p = pt(x, a + (b - a) * (i as f32 / 100.));
                assert!(margin(&scene.roads, p, 0.65), "hedge on path {p:?}");
            }
        }
        for p in [
            pt(91.38, -99.),
            pt(91.38, -87.8),
            pt(155., -407.) + pt(1., 0.3).normalize() * 5. + pt(-0.3, 1.).normalize() * 7.35,
        ] {
            assert!(
                scene.trees.iter().any(|(q, _)| p.distance(*q) < 0.01),
                "missing tree {p:?}"
            );
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|v| v.overlaps(p, 0.08, 0.22, 1.3)),
                "missing trunk {p:?}"
            );
        }
    }
    #[test]
    fn paths_clear_plantings_and_roads_remain_at_grade() {
        let s = world();
        for r in &s.roads {
            let n = (r.b - r.a).normalize().perp();
            for i in 0..=(r.a.distance(r.b).ceil() as usize) {
                let p = r.a.lerp(r.b, i as f32 / r.a.distance(r.b).ceil());
                if !(90. ..=328.).contains(&p.x) || !(-390. ..=-84.).contains(&p.y) {
                    continue;
                }
                if r.carriageway {
                    for offset in [0., 0.5, -0.5] {
                        let q = p + n * r.width * offset;
                        assert!(height(q) < 0.006, "road lifts at {q:?} by {}", height(q));
                    }
                } else if r.width <= 2.9 && r.a.distance(r.b) < 5.5 {
                    assert!(height(p) < 8.0, "trail terrain out of range at {p:?}");
                }
            }
        }
    }
}
