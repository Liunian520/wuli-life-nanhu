//! Details visible on the walk south from the maths building (docs/RECHECK.md).
use super::*;

const PLASTER: u32 = 0xefe9dc;
const RAIL: u32 = 0x42515a;
const GLASS: u32 = 0x365767;

// Only the planted return rises above the lane. The north leg falls away at
// the entrance. These are model heights, not surveyed spot elevations.
fn bed_y(x: f32) -> f32 {
    0.56 - (x - 276.5).max(0.) * 0.016
}

pub(super) fn height(p: Vec2) -> f32 {
    if (267.7..=302.).contains(&p.x)
        && (14.0..=33.6).contains(&p.y)
        && p.x + p.y >= 285.
        && (p.x <= 276.5 || p.y <= 22.)
    {
        bed_y(p.x)
    } else {
        0.
    }
}

fn return_bed(s: &mut Scene) {
    let a = pt(267.7, 33.6);
    let b = pt(267.7, 17.3);
    let d = pt(271., 14.);
    let e = pt(276.5, 14.);
    let f = pt(302., 14.);
    let g = pt(302., 22.);
    let h = pt(276.5, 22.);
    let i = pt(276.5, 33.6);
    let top = |p: Vec2| xyz(p, bed_y(p.x));
    for face in [[a, b, d, i], [i, d, e, h], [h, e, f, g]] {
        s.quad(face.map(top), c(0x719646), geometry::surface(GRASS));
    }
    // Mitre the coping at the clipped corner, without open vertical seams.
    let edge = [i, a, b, d, e, f, g];
    let normal = |j: usize| -(edge[j + 1] - edge[j]).normalize().perp();
    let offset = |j: usize| {
        let u = normal(j.saturating_sub(1));
        let v = normal(j.min(edge.len() - 2));
        (u + v) * (0.14 / (1. + u.dot(v)))
    };
    for j in 0..edge.len() - 1 {
        let (p, q) = (edge[j], edge[j + 1]);
        let (u, v) = (offset(j), offset(j + 1));
        let (l, r) = (p + u, q + v);
        let cap = |a| top(a) + Vec3::Y * 0.065;
        s.quad(
            [xyz(l, 0.), xyz(r, 0.), top(r), top(l)],
            c(0xbcb9ad),
            geometry::surface(STONE),
        );
        for face in [
            [top(l), top(r), cap(r), cap(l)],
            [cap(l), cap(r), cap(q - v), cap(p - u)],
            [top(p - u), cap(p - u), cap(q - v), top(q - v)],
        ] {
            s.quad(face, c(0xe2dfd2), geometry::surface(STONE));
        }
    }
    // Occupied planting stays out of the road and leaves the canopy approach clear.
    s.wall(272.1, 25.6, 8.7, 16.);
    s.wall(286.5, 18., 31., 7.94);
    for (x, z, w, d) in [(269., 25.6, 1.55, 15.), (273., 20., 5., 2.2)] {
        s.cube(x, bed_y(x) + 0.34, z, w, 0.72, d, HEDGE);
    }
    for j in 0..10 {
        let x = 272.7 + j as f32 * 3.;
        s.cube(x, bed_y(x) + 0.31, 15.5, 3.02, 0.7, 1.63, 0x547333);
    }
    for (x, z, r) in [
        (271., 18., 1.36),
        (273.6, 23., 1.85),
        (271.7, 28., 1.53),
        (274., 31., 1.32),
        (279., 18.3, 1.53),
        (284., 18., 1.31),
        (289., 18.6, 1.6),
        (296., 18., 1.36),
    ] {
        s.ball(vec3(x, bed_y(x) + 0.52, z), vec3(r, r * 0.84, r), 0x3d6133);
    }
}

fn rear(s: &mut Scene) {
    // The recessed opening faces the cross street, separate from the map destination.
    let x = 316.;
    s.floor(x, 17., 12., 10., 0.046, STONE);
    s.cube(x, 1.85, 21.54, 8.3, 3.7, 0.25, 0x233643);
    s.cube(x, 3.85, 20.32, 9.76, 0.34, 3.6, PLASTER);
    s.cube(x, 3.64, 20.23, 8.8, 0.09, 2.84, 0x998474);
    for k in -3..=3 {
        s.cube(x + k as f32 * 1.32, 1.52, 21.38, 0.09, 3.04, 0.1, RAIL);
    }
    for j in 0..=20 {
        let u = 276.8 + j as f32 * 4.22;
        let start = if (u - x).abs() < 4.3 { 4. } else { 0. };
        s.cube(
            u,
            (21.6 + start) * 0.5,
            21.52,
            0.47,
            21.6 - start,
            1.12,
            PLASTER,
        );
    }
    for j in 1..6 {
        let y = j as f32 * 3.6;
        s.cube(319., y, 21.56, 85., 0.39, 1., 0xe7e0d3);
        for dy in [0.55, 0.99] {
            s.cube(319., y + dy, 21.11, 84.7, 0.068, 0.074, RAIL);
        }
    }
    // Return glazing, cantilevered gallery and the open corner under it.
    s.cube(273.13, 9., 36., 0.25, 18., 3.34, GLASS);
    s.cube(272.97, 9., 36., 0.1, 18., 0.085, RAIL);
    s.cube(273.7, 10.8, 47.8, 1.04, 21.6, 1.37, PLASTER);
    s.wall(273.7, 47.8, 1.04, 1.37);
    s.cube(274.85, 21.31, 43.4, 3.68, 0.71, 10.05, PLASTER);
    for j in 1..=5 {
        let y = j as f32 * 3.6;
        s.cube(273., y, 36., 0.12, 0.11, 3.36, RAIL);
        s.cube(274.94, y, 42.75, 3.54, 0.37, 8.96, PLASTER);
        for dy in [0.43, 0.75, 1.07] {
            s.cube(273.35, y + dy, 42.75, 0.085, 0.068, 8.93, RAIL);
        }
        for k in 0..=6 {
            s.cube(
                273.35,
                y + 0.54,
                38.43 + k as f32 * 1.44,
                0.082,
                1.08,
                0.08,
                RAIL,
            );
        }
    }
    s.cube(273.48, 6.56, 42.7, 2.13, 0.11, 8.67, 0x687877);
}

fn chemistry(s: &mut Scene) {
    const Z: f32 = -45.625;
    s.floor(303., Z, 55., 31., 0.031, STONE);
    for side in [-1., 1.] {
        let z = Z + side * 9.;
        s.floor(303., z, 38., 11., 0.044, GRASS);
        s.cube(303., 0.105, z - side * 5.51, 38., 0.15, 0.24, 0xc8c6b6);
        for x in [289., 301., 313.] {
            s.tree(x, z, 2);
        }
    }
    for j in 0..14 {
        s.floor(277. + j as f32 * 3.75, Z, 0.07, 6.72, 0.044, 0xbcb8a7);
    }
    // West-facing gallery at the closed end of the U.
    s.cube(330.23, 2., Z, 0.62, 4., 8.84, GLASS);
    for k in [-1., 1.] {
        s.cube(329.04, 2.18, Z + k * 5.04, 3.64, 4.36, 0.87, 0x875b48);
        s.wall(329.04, Z + k * 5.04, 3.64, 0.87);
    }
    s.cube(329.04, 4.41, Z, 3.64, 0.83, 10.95, 0x8c604b);
    for k in -4_i32..=4 {
        let z = Z + k as f32 * 4.34;
        let base = if k.abs() <= 1 { 4.7 } else { 0. };
        s.cube(
            330.01,
            (base + 23.95) * 0.5,
            z,
            1.56,
            23.95 - base,
            0.49,
            PLASTER,
        );
        if k.abs() > 1 {
            for j in 1..6 {
                s.cube(329.71, j as f32 * 3.6 + 1.67, z, 0.93, 2.99, 3.78, GLASS);
            }
        }
    }
    for j in 2..=6 {
        s.cube(329.76, j as f32 * 3.6, Z, 1.44, 0.46, 38.9, PLASTER);
    }
    s.cube(329.55, 23.85, Z, 1.89, 0.55, 39., PLASTER);
    s.cube(328.95, 23.91, Z, 3.67, 0.61, 9.12, PLASTER);
}

pub(crate) fn build(s: &mut Scene) {
    return_bed(s);
    rear(s);
    chemistry(s);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raised_return_stops_before_lanes_and_entrance() {
        assert!(grade(pt(269., 21.)) > 0.5);
        assert!(grade(pt(276., 17.)) > grade(pt(299., 17.)));
        for p in [
            pt(268., 14.),
            pt(267., 25.),
            pt(275., 34.),
            pt(316., 17.),
            pt(283., 7.),
            pt(254., 23.),
        ] {
            assert_eq!(height(p), 0.);
        }
    }
}
