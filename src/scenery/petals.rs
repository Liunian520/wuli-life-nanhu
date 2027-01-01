//! Ordinary decorative petals only. Keep the existing virtual wind field and
//! seed order, but present it as subtle outdoor decoration rather than confetti.
use super::*;
use crate::{Game, PlayMode};
use std::sync::OnceLock;

const COUNT: usize = 48;
const LITE_COUNT: usize = 18;
const SPAN: f32 = 76.;
const HALF: f32 = SPAN * 0.5;
const HEIGHT: f32 = 18.;

#[derive(Clone, Copy, Debug)]
struct Profile {
    x0: f32,
    y0: f32,
    z0: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    size: f32,
    spin: f32,
    opacity: f32,
}
fn profile(i: usize) -> Profile {
    let seed = 10_000 + i as u32 * 43;
    Profile {
        x0: hash_unit(seed) * SPAN,
        vx: 0.85 + hash_unit(seed + 1) * 0.65,
        y0: hash_unit(seed + 2) * HEIGHT,
        vy: 0.62 + hash_unit(seed + 3) * 0.35,
        z0: hash_unit(seed + 4) * SPAN,
        vz: 0.45 + hash_unit(seed + 5) * 0.45,
        size: 0.07 + hash_unit(seed + 6) * 0.08,
        spin: 0.6 + hash_unit(seed + 7) * 0.9,
        opacity: 0.48 + hash_unit(seed + 8) * 0.34,
    }
}
fn profiles() -> &'static [Profile; COUNT] {
    static PROFILES: OnceLock<[Profile; COUNT]> = OnceLock::new();
    PROFILES.get_or_init(|| std::array::from_fn(profile))
}

pub(super) fn ordinary(g: &Game) -> bool {
    matches!(g.mode, PlayMode::Sightseeing | PlayMode::Daily) && !g.trial && !g.event_active()
}

pub(super) fn indoor(g: &Game, camera: Vec3) -> bool {
    // The existing virtual library predicate is already used by ordinary
    // footsteps and ambient audio. Also inspect the actual camera so a fixed
    // interior survey or third-person camera does not render floating petals.
    // A bird's-eye camera is not classified as an indoor observer. No new
    // campus footprint, access, route or height data is added here.
    ordinary(g)
        && !g.bird
        && (library::inside(g.p - library::CENTER)
            || library::inside(camera.xz() - library::CENTER))
}

fn count(lite: bool, calm: bool) -> usize {
    if calm {
        0
    } else if lite {
        LITE_COUNT
    } else {
        COUNT
    }
}
fn wrap(value: f32, eye: f32) -> f32 {
    eye + (value - eye + HALF).rem_euclid(SPAN) - HALF
}
fn trajectory(q: Profile, i: usize, camera: Vec3, time: f32) -> (Vec3, f32) {
    let i = i as f32;
    let ox = q.x0 + time * q.vx + (time * 0.7 + i).sin() * 1.6;
    let oy = q.y0 - time * q.vy;
    let oz = q.z0 + time * q.vz + (time * 0.55 + i * 1.3).cos() * 1.4;
    let wx = wrap(ox, camera.x);
    let wz = wrap(oz, camera.z);
    let min_y = ground(pt(wx, wz)).max(WATER_Y) + 0.6;
    let height = (oy - min_y).rem_euclid(HEIGHT);
    (vec3(wx, min_y + height, wz), height)
}
fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn near_fade(distance: f32) -> f32 {
    smooth(0.7, 1.8, distance)
}
fn wrap_fade(dx: f32, dz: f32, height: f32) -> f32 {
    (1. - smooth(HALF - 6., HALF, dx.abs()))
        * (1. - smooth(HALF - 6., HALF, dz.abs()))
        * smooth(0., 1.2, height)
        * (1. - smooth(HEIGHT - 1.2, HEIGHT, height))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit(
    camera: Vec3,
    planes: &[Vec4; 6],
    right: Vec3,
    up: Vec3,
    time: f32,
    lite: bool,
    calm: bool,
    b: &mut SceneryBatch,
) {
    let n = count(lite, calm);
    if n == 0 {
        return;
    }
    for (i, q) in profiles()[..n].iter().copied().enumerate() {
        let (p, h) = trajectory(q, i, camera, time);
        let delta = p - camera;
        let alpha = q.opacity * near_fade(delta.length()) * wrap_fade(delta.x, delta.z, h);
        if alpha <= 0.003
            || !planes
                .iter()
                .all(|pl| pl.dot(p.extend(1.)) >= -(q.size + 0.12))
        {
            continue;
        }
        let spin = time * q.spin + i as f32 * 2.1;
        b.billboard(
            p,
            right,
            up,
            Vec2::splat(q.size),
            spin,
            UV_PETAL,
            Color::new(1., 0.96, 0.98, alpha),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indoor_virtual_state_and_fixed_camera_are_ordinary_only() {
        let centre = library::CENTER;
        let mut g = Game {
            mode: PlayMode::Sightseeing,
            p: centre + Vec2::splat(1000.),
            ..Default::default()
        };
        assert!(indoor(&g, xyz(centre, 1.6)));
        g.p = centre;
        assert!(indoor(&g, xyz(centre + Vec2::splat(1000.), 1.6)));
        g.bird = true;
        assert!(!indoor(&g, xyz(centre, 30.)));
        g.bird = false;
        g.mode = PlayMode::Daily;
        assert!(indoor(&g, xyz(centre, 1.6)));
        g.trial = true;
        assert!(!ordinary(&g));
    }
    #[test]
    fn small_generic_petal_sizes_and_existing_lite_calm_budgets() {
        assert_eq!(
            (
                count(false, false),
                count(true, false),
                count(false, true),
                count(true, true)
            ),
            (48, 18, 0, 0)
        );
        assert!(profiles().iter().all(|q| (0.07..0.151).contains(&q.size)));
    }
    #[test]
    fn near_camera_alpha_is_continuous_and_zero_at_clipping_distance() {
        assert_eq!(near_fade(0.), 0.);
        assert_eq!(near_fade(0.7), 0.);
        assert_eq!(near_fade(1.8), 1.);
        let samples = (0..=20)
            .map(|i| near_fade(i as f32 * 0.1))
            .collect::<Vec<_>>();
        assert!(samples.windows(2).all(|w| w[1] >= w[0]));
    }
    #[test]
    fn camera_wrap_and_vertical_wrap_are_invisible_on_both_sides() {
        assert_eq!(wrap_fade(HALF, 0., 9.), 0.);
        assert_eq!(wrap_fade(-HALF, 0., 9.), 0.);
        assert_eq!(wrap_fade(0., HALF, 9.), 0.);
        assert_eq!(wrap_fade(0., -HALF, 9.), 0.);
        assert_eq!(wrap_fade(0., 0., 0.), 0.);
        assert_eq!(wrap_fade(0., 0., HEIGHT), 0.);
        assert_eq!(wrap_fade(0., 0., 9.), 1.);
        // A camera crossing the periodic seam sees negligible alpha before
        // and after relocation, rather than a bright pop.
        assert!(wrap_fade(HALF - 0.01, 0., 9.) < 0.001);
        assert!(wrap_fade(-HALF + 0.01, 0., 9.) < 0.001);
        assert!(wrap_fade(0., 0., 0.01) < 0.001 && wrap_fade(0., 0., HEIGHT - 0.01) < 0.001);
    }
    #[test]
    fn cached_profiles_keep_the_original_world_position_and_motion() {
        let a = profiles();
        assert!(std::ptr::eq(a, profiles()));
        for (i, q) in a.iter().copied().enumerate() {
            let seed = 10_000 + i as u32 * 43;
            for time in [0., 4.2, 100.] {
                let cam = vec3(-4., 2., 6.);
                let ox = hash_unit(seed) * SPAN
                    + time * (0.85 + hash_unit(seed + 1) * 0.65)
                    + (time * 0.7 + i as f32).sin() * 1.6;
                let oy = hash_unit(seed + 2) * HEIGHT - time * (0.62 + hash_unit(seed + 3) * 0.35);
                let oz = hash_unit(seed + 4) * SPAN
                    + time * (0.45 + hash_unit(seed + 5) * 0.45)
                    + (time * 0.55 + i as f32 * 1.3).cos() * 1.4;
                let wx = wrap(ox, cam.x);
                let wz = wrap(oz, cam.z);
                let y = ground(pt(wx, wz)).max(WATER_Y) + 0.6;
                let (p, h) = trajectory(q, i, cam, time);
                assert_eq!(p, vec3(wx, y + (oy - y).rem_euclid(HEIGHT), wz));
                assert!((0.0..HEIGHT).contains(&h));
            }
        }
    }
}
