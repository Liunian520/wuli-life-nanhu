//! East science court. The footage fixes the handedness of the corner,
//! the sill and the rhythm of the returns. Heights are approximate.
use super::*;
pub(super) const YUE_VERGE: [f32; 4] = [-19., -4., 14., 32.];
const CORNER: Vec2 = Vec2::new(217.5, -50.5);
fn treads() -> impl Iterator<Item = (Vec2, f32)> {
    (0..4).map(|i| {
        let run = (3 - i) as f32 * 0.36;
        (pt(4.55 + run, 3.75 + run), (i + 1) as f32 * 0.14)
    })
}
pub(super) fn height(p: Vec2) -> f32 {
    let d = (p - CORNER).abs();
    if d.x > 6. || d.y > 5. {
        return 0.;
    }
    treads()
        .filter(|(half, _)| d.cmple(*half).all())
        .last()
        .map_or(0., |(_, y)| y)
}
// Keep openings at both elevated links, the gates and the service lanes.
const BORDERS: [(f32, f32, f32, f32); 10] = [
    (133., 43., 26., 3.2),
    (155., 43., 15., 3.2),
    (184., 48., 20., 2.8),
    (132., 14., 10., 2.),
    (147., 14., 8., 2.),
    (182., -69.4, 18., 2.2),
    (210., -69.4, 16., 2.2),
    (200., -77.7, 14., 2.),
    (231., -77.7, 16., 2.),
    (207., -46.4, 8., 1.75),
];
pub(super) fn beds(plan: &mut Vec<Bed>) {
    // The service lane behind Math already has raised verges.
    plan.extend(
        BORDERS
            .into_iter()
            .filter(|&(_, z, _, _)| z > -60.)
            .map(|(x, z, w, d)| Bed::new(x, z, w, d)),
    );
}
pub(crate) fn plant(s: &mut Scene) {
    for (index, (x, z, w, d)) in BORDERS.into_iter().enumerate() {
        let count = (w / 1.45).floor() as i32;
        for j in 0..count {
            let q = x - w * 0.5 + (j as f32 + 0.5) * w / count as f32;
            let r = [0.58, 0.78, 0.66, 0.73][(index + j as usize) % 4];
            s.ball(
                vec3(q, 0.51, z),
                vec3(1., r, 0.39 * d),
                [0x536b31, 0x69843c, 0x495e2b][j as usize % 3],
            );
        }
    }
    for x in [124., 132., 140., 151., 159., 177., 185., 192.] {
        let z = if x < 170. { 43. } else { 48. };
        if clear(&s.walls, pt(x, z), 2.1) {
            s.scaled_tree(x, z, 4, 0.81);
        }
    }
}
pub(crate) fn corner(s: &mut Scene) {
    s.origin = xyz(CORNER, 0.);
    for (half, h) in treads() {
        s.cube(0., h - 0.085, 0., half.x * 2., 0.16, half.y * 2., 0x928e85);
        s.cube(
            0.,
            h,
            0.,
            half.x * 2. + 0.04,
            0.034,
            half.y * 2. + 0.04,
            0xd9d6c9,
        );
    }
    // The entrance is set back under the first balcony. A light
    // perforated screen stands to the left of the door (walk 07:57).
    s.cube(-0.44, 2.04, 1.83, 4.97, 2.96, 0.14, 0xe4d9bf);
    s.cube(0.23, 2.05, 1.94, 2.56, 2.96, 0.09, 0x243843);
    for j in -1..=1 {
        s.cube(
            0.23 + j as f32 * 1.23,
            2.05,
            2.02,
            0.074,
            2.96,
            0.093,
            0xaaa89b,
        );
    }
    s.cube(0.23, 2.94, 2.03, 2.56, 0.068, 0.094, 0xaaa89b);
    s.cube(-2.1, 1.94, 1.98, 1.43, 2.4, 0.07, 0x675d50);
    for j in -3..=3 {
        s.cube(
            -2.1 + j as f32 * 0.232,
            1.94,
            2.043,
            0.11,
            2.43,
            0.076,
            0xe9e7da,
        );
    }
    for j in 0..=10 {
        s.cube(
            -2.1,
            0.76 + j as f32 * 0.235,
            2.046,
            1.48,
            0.127,
            0.082,
            0xe9e7da,
        );
    }

    // Side landings and the warm-coloured corner return seen from the court.
    // The metal rails leave the recessed glazing visible between the slabs.
    s.cube(3.85, 9.94, 0.52, 0.92, 19.88, 4.54, 0xe5c694);
    s.cube(3.53, 9.73, -6.71, 0.13, 19.38, 9.88, 0x2c4351);
    for z in [-11.64, -7.06, -1.84] {
        s.cube(3.93, 9.86, z, 0.94, 19.72, 0.54, 0xe9e6db);
    }
    for level in 1..5 {
        let y = level as f32 * 3.9;
        s.cube(-0.4, y + 1.58, 1.83, 5.68, 3.31, 0.12, 0x2c4147);
        s.cube(-0.4, y, 2.71, 6., 0.32, 2.07, 0xe9dfcc);
        s.cube(3.97, y, -6.71, 1.16, 0.29, 9.81, 0xe9dfcc);
        for j in 0..4 {
            let rail = y + 0.41 + j as f32 * 0.21;
            s.cube(-0.4, rail, 3.54, 5.62, 0.052, 0.075, 0x354443);
            s.cube(4.48, rail, -6.71, 0.064, 0.053, 9.77, 0x354443);
        }
        for j in 0..=8 {
            s.cube(
                4.48,
                y + 0.62,
                -11.53 + j as f32 * 1.21,
                0.068,
                1.,
                0.064,
                0x354443,
            );
        }
        for x in [-2.9, -1.65, -0.4, 0.85, 2.1] {
            s.cube(x, y + 0.62, 3.54, 0.065, 1., 0.068, 0x354443);
        }
    }
    s.cube(-3.17, 10., 2.73, 0.73, 20., 1.98, 0xece7da);
    s.cube(2.71, 10., 2.73, 1.73, 20., 1.98, 0xe9e6db);
    for (j, ch) in ["数", "学", "与", "统", "计", "楼"].iter().enumerate() {
        s.lettering(
            ch,
            vec3(2.71, 14.6 - j as f32 * 1.64, 3.74),
            1.15,
            1.37,
            0x46382f,
        );
    }
    s.origin = Vec3::ZERO;
}
pub(crate) fn dining(s: &mut Scene) {
    for z in YUE_VERGE {
        for j in -2..=2 {
            s.ball(
                vec3(407.8, 0.64, z + j as f32 * 1.72),
                vec3(0.84, 0.76, 1.22),
                0x557536,
            );
        }
        s.scaled_tree(407.8, z, 1, 0.67);
    }
    // Paved forecourt and service walk along the Yue west elevation.
    s.floor(397.7, 9., 22.4, 78., 0.016, STONE);
    s.floor(409.7, 9., 1.85, 78., 0.018, STONE);
    s.floor(-462., 154., 51., 19., 0.018, STONE);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corner_has_four_equal_rises_on_both_returns() {
        for side in [Vec2::X, Vec2::Y] {
            let mut last = 0.;
            let mut count = 0;
            for j in 0..60 {
                let p = CORNER + side * (6. - j as f32 * 0.1);
                let h = grade(p);
                if h != last {
                    assert!((h - last - 0.14).abs() < 0.001);
                    count += 1;
                }
                last = h;
            }
            assert_eq!(count, 4);
        }
        assert_eq!(grade(pt(217., -42.)), 0.);
    }
}
