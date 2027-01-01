//! Small render-only surfaces on existing generic dining props.
//! No new furniture, collision, interaction, data or service location.
use super::*;
const EPS: f32 = 0.0008;

fn top(x: f32, z: f32, w: f32, d: f32, y: f32) -> [Vec3; 4] {
    let (hx, hz) = (w * 0.5, d * 0.5);
    [
        vec3(x - hx, y, z - hz),
        vec3(x - hx, y, z + hz),
        vec3(x + hx, y, z + hz),
        vec3(x + hx, y, z - hz),
    ]
}
fn front(x: f32, y: f32, w: f32, h: f32, z: f32) -> [Vec3; 4] {
    let (hx, hy) = (w * 0.5, h * 0.5);
    [
        vec3(x - hx, y - hy, z),
        vec3(x + hx, y - hy, z),
        vec3(x + hx, y + hy, z),
        vec3(x - hx, y + hy, z),
    ]
}

pub(super) fn tray(s: &mut Scene, x: f32, z: f32) {
    // Existing tray 0.58 x 0.58, food block 0.50 x 0.48. The
    // highlight band lies entirely in the exposed top annulus.
    let y = 1.185 + EPS;
    for side in [-1., 1.] {
        s.face(top(x + side * 0.270, z, 0.03, 0.572, y), c(0xd3cdbc));
        s.face(top(x, z + side * 0.265, 0.51, 0.042, y), c(0xd3cdbc));
    }
}

pub(super) fn food_surface(s: &mut Scene, x: f32, z: f32, tint: u32, variant: usize) {
    // Low-budget irregular flat highlights, not a literal food identity or
    // menu change. Deterministic offsets use the existing display index and
    // never consume gameplay RNG or extend the original food block.
    let shift = (variant % 3) as f32 * 0.008 - 0.008;
    for (i, (dx, dz)) in [
        (-0.16, -0.12),
        (0.02, -0.15),
        (0.15, -0.04),
        (-0.09, 0.13),
        (0.12, 0.13),
    ]
    .into_iter()
    .enumerate()
    {
        let x = x + dx + shift;
        let z = z + dz;
        let y = 1.255 + EPS;
        let w = 0.033 + (i % 3) as f32 * 0.006;
        s.face(
            [
                vec3(x - w, y, z - 0.025),
                vec3(x - w * 0.80, y, z + 0.036),
                vec3(x + w, y, z + 0.023),
                vec3(x + w * 0.67, y, z - 0.035),
            ],
            c(dim_hex(tint, if i % 2 == 0 { 0.89 } else { 1.11 })),
        );
    }
}

pub(super) fn table_holder(s: &mut Scene, x: f32, z: f32) {
    // Existing cream tabletop prop: a modest top lip around the original
    // cap and one seam on its front, not a new physical object.
    for side in [-1., 1.] {
        s.face(
            top(x, z + side * 0.045, 0.19, 0.011, 0.981 + EPS),
            c(0xbfb8a9),
        );
    }
    s.face(front(x, 0.943, 0.18, 0.004, z + 0.075 + EPS), c(0xc8c0b1));
}

pub(super) fn display(s: &mut Scene, x: f32, z: f32) {
    // Existing neutral payment-display-shaped prop. Only frame and a soft
    // reflection; no content, identity, keypad or actual transaction data.
    let z = z + 0.4985 + EPS;
    for side in [-1., 1.] {
        s.face(front(x + side * 0.148, 1.39, 0.012, 0.248, z), c(0x4a666e));
        s.face(front(x, 1.39 + side * 0.118, 0.284, 0.012, z), c(0x4a666e));
    }
    s.face(
        [
            vec3(x - 0.107, 1.452, z),
            vec3(x + 0.050, 1.452, z),
            vec3(x + 0.090, 1.477, z),
            vec3(x - 0.067, 1.477, z),
        ],
        c(0x78c3a9),
    );
}

pub(super) fn paper_fold(s: &mut Scene, x: f32, mid: f32, bottom: f32, top_y: f32, color: u32) {
    // Existing ordinary pickup bag model at origin z=0. The fold marks are
    // flat and avoid the original centre label and the existing handle.
    let z = 0.14 + EPS;
    let h = (top_y - bottom - 0.04).max(0.);
    if h <= 0. {
        return;
    }
    for side in [-1., 1.] {
        s.face(
            front(x + side * 0.126, mid, 0.009, h, z),
            c(dim_hex(color, 0.87)),
        );
    }
    s.face(
        top(x, -0.057, 0.28, 0.009, top_y + EPS),
        c(dim_hex(color, 0.91)),
    );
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
    fn mesh(s: &Scene) -> Vec<[Vec3; 4]> {
        assert!(s.walls.is_empty() && s.solids.as_ref().unwrap().is_empty());
        let mut out = Vec::new();
        for part in &s.parts {
            let (a, rest) = part.vertices.as_chunks::<4>();
            assert!(rest.is_empty());
            for q in a {
                out.push(q.each_ref().map(|v| v.position));
            }
        }
        for q in &out {
            let [a, b, c, d] = *q;
            assert!([a, b, c, d].into_iter().all(Vec3::is_finite));
            assert!(
                (b - a).cross(c - a).length_squared() + (c - a).cross(d - a).length_squared()
                    > 1e-18
            );
        }
        out
    }
    #[test]
    fn tray_border_stays_on_exposed_existing_annulus() {
        let mut s = scene();
        tray(&mut s, 0., 0.);
        let q = mesh(&s);
        assert_eq!(q.len(), 4);
        for p in q.iter().flatten() {
            assert!((p.y - (1.185 + EPS)).abs() < 1e-6);
            assert!(p.x.abs() <= 0.290001 && p.z.abs() <= 0.290001);
            assert!(p.x.abs() >= 0.25 - 1e-6 || p.z.abs() >= 0.24 - 1e-6);
        }
    }
    #[test]
    fn food_highlight_faces_are_bounded_deterministic_and_generic() {
        for i in 0..7 {
            let mut s = scene();
            food_surface(&mut s, 0., 0., 0xbc6e32, i);
            let q = mesh(&s);
            assert_eq!(q.len(), 5);
            for p in q.iter().flatten() {
                assert!((p.y - (1.255 + EPS)).abs() < 1e-6);
                assert!(p.x.abs() < 0.25 && p.z.abs() < 0.24);
            }
            let mut b = scene();
            food_surface(&mut b, 0., 0., 0xbc6e32, i);
            assert_eq!(q, mesh(&b));
        }
    }
    #[test]
    fn tabletop_holder_trim_stays_around_original_cap() {
        let mut s = scene();
        table_holder(&mut s, 0., 0.);
        let q = mesh(&s);
        assert_eq!(q.len(), 3);
        for p in q.iter().take(2).flatten() {
            assert!(
                (p.y - (0.981 + EPS)).abs() < 1e-6
                    && p.x.abs() < 0.12
                    && p.z.abs() > 0.0175
                    && p.z.abs() < 0.075
            );
        }
        for p in q[2] {
            assert!(
                (p.z - (0.075 + EPS)).abs() < 1e-6
                    && p.y > 0.831
                    && p.y < 0.981
                    && p.x.abs() < 0.12
            );
        }
    }
    #[test]
    fn neutral_display_frame_and_reflection_remain_on_screen_face() {
        let mut s = scene();
        display(&mut s, 0., 0.);
        let q = mesh(&s);
        assert_eq!(q.len(), 5);
        for p in q.iter().flatten() {
            assert!(
                (p.z - (0.4985 + EPS)).abs() < 1e-6
                    && p.x.abs() <= 0.155001
                    && (p.y - 1.39).abs() <= 0.125001
            );
        }
        for p in q[4] {
            assert!(p.x.abs() < 0.142 && (p.y - 1.39).abs() < 0.112);
        }
    }
    #[test]
    fn paper_folds_stay_inside_existing_bag_and_off_label() {
        for (bottom, mid) in [(0.48, 0.66), (0.48, 0.61), (1.02, 1.134)] {
            let t = 2. * mid - bottom;
            let mut s = scene();
            paper_fold(&mut s, 0., mid, bottom, t, 0xe2bc80);
            let q = mesh(&s);
            assert_eq!(q.len(), 3);
            for p in q.iter().take(2).flatten() {
                assert!(p.x.abs() > 0.051 && p.x.abs() < 0.17 && p.y > bottom && p.y < t);
                assert!((p.z - (0.14 + EPS)).abs() < 1e-6);
            }
            for p in q[2] {
                assert!((p.y - (t + EPS)).abs() < 1e-6 && p.x.abs() < 0.17 && p.z.abs() < 0.14);
            }
        }
    }
}
