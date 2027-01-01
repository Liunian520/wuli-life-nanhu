use super::*;

pub(super) fn enabled(mode: PlayMode, detailed: bool) -> bool {
    detailed && matches!(mode, PlayMode::Sightseeing | PlayMode::Daily)
}

pub(super) fn nose(s: &mut Scene, head: Vec3) {
    let upper = head + vec3(0., -0.007, -0.093);
    let lower = head + vec3(0., -0.015, -0.094);
    for side in [-1., 1.] {
        let a = head + vec3(side * 0.009, -0.007, -0.090);
        let b = head + vec3(side * 0.004, -0.015, -0.091);
        let face = if side > 0. {
            [upper, a, b, lower]
        } else {
            [a, upper, lower, b]
        };
        s.face(face, c(if side < 0. { 0x98534d } else { 0xa76056 }));
    }
}

fn mouth_path(head: Vec3, side: f32) -> [Vec3; 3] {
    [
        head + vec3(0., -0.029, -0.088),
        head + vec3(side * 0.009, -0.031, -0.086),
        head + vec3(side * 0.017, -0.027, -0.082),
    ]
}
pub(super) fn mouth(s: &mut Scene, head: Vec3) {
    for side in [-1., 1.] {
        let [a, b, q] = mouth_path(head, side);
        s.rod(a, b, 0.001, 0.0008, 0x58342d, 4);
        s.rod(b, q, 0.0008, 0.00045, 0x58342d, 4);
    }
}

pub(super) fn ear(s: &mut Scene, top: Vec3, left: Vec3, right: Vec3) {
    let a = top.lerp(left, 0.5);
    let b = left.lerp(right, 0.5);
    let c0 = right.lerp(top, 0.5);
    let middle = (top + left + right) / 3.;
    for (quad, color) in [
        ([top, a, middle, c0], 0xcd8d7c),
        ([left, b, middle, a], 0xbc786d),
        ([right, c0, middle, b], 0xe2a095),
    ] {
        s.face(quad, c(color));
    }
}

fn bend(a: Vec3, b: Vec3) -> Vec3 {
    a.lerp(b, 0.55) + Vec3::Y * ((b.y - a.y).abs() * 0.16).min(0.003)
}
pub(super) fn whisker(s: &mut Scene, a: Vec3, b: Vec3) {
    let mid = bend(a, b);
    s.rod(a, mid, 0.00078, 0.00048, 0xf5e7cd, 3);
    s.rod(mid, b, 0.00048, 0.00024, 0xf5e7cd, 3);
}

pub(super) fn toes(s: &mut Scene, foot: Vec3, cream: u32) {
    // A little separation between the existing overlapping toe lobes,
    // inside the original paw dimensions, not additional claws.
    for side in [-1., 1.] {
        let x = side * 0.0055;
        let y = 0.0045;
        s.face(
            [
                foot + vec3(x - 0.00035, y, -0.036),
                foot + vec3(x - 0.00035, y, -0.030),
                foot + vec3(x + 0.00035, y, -0.030),
                foot + vec3(x + 0.00035, y, -0.036),
            ],
            c(dim_hex(cream, 0.78)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        Scene {
            solids: Some(Vec::new()),
            ..Scene::default()
        }
    }
    fn vertices(s: &Scene) -> Vec<Vec3> {
        assert!(s.walls.is_empty() && s.solids.as_ref().unwrap().is_empty());
        let p: Vec<_> = s
            .parts
            .iter()
            .flat_map(|m| m.vertices.iter().map(|v| v.position))
            .collect();
        assert!(!p.is_empty() && p.iter().all(|v| v.is_finite()));
        p
    }
    fn area(q: &[Vec3]) -> f32 {
        (q[1] - q[0]).cross(q[2] - q[0]).length() * 0.5
            + (q[2] - q[0]).cross(q[3] - q[0]).length() * 0.5
    }
    #[test]
    fn only_ordinary_near_cat_mesh_enables_details() {
        for mode in [PlayMode::Sightseeing, PlayMode::Daily] {
            assert!(enabled(mode, true));
            assert!(!enabled(mode, false));
        }
        assert!(!enabled(PlayMode::Invasion, true));
        assert!(!enabled(PlayMode::Invasion, false));
    }
    #[test]
    fn two_nose_facets_fit_the_existing_nose_envelope() {
        let mut s = scene();
        nose(&mut s, Vec3::ZERO);
        let p = vertices(&s);
        assert_eq!(p.len(), 8);
        let (faces, remainder) = p.as_chunks::<4>();
        assert!(remainder.is_empty());
        for q in faces {
            assert!(area(q) > 0.);
        }
        assert!(p.iter().all(|v| v.x.abs() <= 0.009001
            && v.y >= -0.016
            && v.y <= -0.006
            && v.z >= -0.094001
            && v.z <= -0.084));
    }
    #[test]
    fn mouth_forks_share_original_center_and_mirror() {
        let a = mouth_path(Vec3::ZERO, -1.);
        let b = mouth_path(Vec3::ZERO, 1.);
        assert_eq!(a[0], b[0]);
        assert_eq!(a[0], vec3(0., -0.029, -0.088));
        for (pair, mirrored) in a.windows(2).zip(b.iter().skip(1)) {
            assert_eq!(pair[1], vec3(-mirrored.x, mirrored.y, mirrored.z));
            assert!(pair[1].distance(pair[0]) > 0.);
        }
        let mut s = scene();
        mouth(&mut s, Vec3::ZERO);
        assert_eq!(vertices(&s).len(), 64);
    }
    #[test]
    fn ear_interior_three_facets_cover_original_triangle_without_degenerate_faces() {
        let a = vec3(0.064, 0.1, -0.02);
        let b = vec3(0.032, 0.051, -0.042);
        let q = vec3(0.064, 0.033, -0.028);
        let mut s = scene();
        ear(&mut s, a, b, q);
        let p = vertices(&s);
        assert_eq!(p.len(), 12);
        let mut total = 0.;
        let (faces, remainder) = p.as_chunks::<4>();
        assert!(remainder.is_empty());
        for x in faces {
            let v = area(x);
            assert!(v > 0.);
            total += v;
        }
        assert!((total - (b - a).cross(q - a).length() * 0.5).abs() < 1e-7);
    }
    #[test]
    fn whisker_midpoint_stays_between_unchanged_endpoints() {
        for side in [-1., 1.] {
            for j in 0..3 {
                let u = j as f32;
                let a = vec3(side * 0.033, -0.018 - u * 0.004, -0.086);
                let b = vec3(side * 0.115, -0.007 - u * 0.016, -0.102 + u * 0.008);
                let m = bend(a, b);
                assert!(m.cmpge(a.min(b) - Vec3::splat(1e-6)).all());
                assert!(m.cmple(a.max(b) + Vec3::splat(1e-6)).all());
                assert!(m.distance(a) > 0. && m.distance(b) > 0.);
                let mut s = scene();
                whisker(&mut s, a, b);
                assert_eq!(vertices(&s).len(), 24);
            }
        }
    }
    #[test]
    fn toe_seams_have_nonzero_area_inside_existing_lobes() {
        let mut s = scene();
        toes(&mut s, Vec3::ZERO, 0xffeed6);
        let p = vertices(&s);
        assert_eq!(p.len(), 8);
        let (faces, remainder) = p.as_chunks::<4>();
        assert!(remainder.is_empty());
        for q in faces {
            assert!(area(q) > 0.);
        }
        assert!(p.iter().all(|v| v.x.abs() >= 0.005
            && v.x.abs() <= 0.006
            && v.y == 0.0045
            && v.z >= -0.036001
            && v.z <= -0.029999));
    }
}
