//! Project the gameplay volumes into the shared depth-tested smoke batch.
use super::*;

// This adapter writes depth even for blended geometry. Sort individual lobes
// back-to-front so a near transparent edge cannot punch holes in the plume.
#[derive(Default, Clone, Copy)]
struct Lobe {
    center: Vec3,
    depth: f32,
    size: f32,
    roll: f32,
    color: u32,
    opacity: f32,
}

pub(super) fn draw(
    batch: &mut VfxBatch,
    raid: &Raid,
    rig: &frog::FrogRig,
    cam: &Camera3D,
    lite: bool,
    thermal: f32,
) {
    let fwd = (cam.target - cam.position).normalize_or_zero();
    let right = fwd.cross(cam.up).normalize_or_zero();
    let up = right.cross(fwd);
    let mut lobes = [Lobe::default(); song::MAX_CLOUDS * 5 + 6];
    let mut count = 0;
    let mut add = |center: Vec3, size: f32, roll: f32, color: u32, opacity: f32| {
        let depth = (center - cam.position).dot(fwd);
        if depth > 0. && opacity > 0.01 {
            lobes[count] = Lobe {
                center,
                depth,
                size,
                roll,
                color,
                opacity,
            };
            count += 1;
        }
    };
    for p in &raid.song.clouds {
        let u = p.progress();
        let r = p.radius;
        let fade = (1. - ease((u - 0.56) / 0.44))
            * (0.84 - 0.3 * thermal)
            * (0.26 + 0.74 * ease(cam.position.distance_squared(p.pos) / (r * r * 2.)));
        let spin = p.seed + u * 1.8;
        add(p.pos, 2.28 * r, spin.sin() * 0.29, 0xa5a541, fade);
        for j in 0..if lite { 2 } else { 4 } {
            let a = spin + j as f32 * 2.4;
            let offset = vec3(a.sin(), (a * 1.7).cos() * 0.87, a.cos()) * r * 0.57;
            let tint = if offset.y > 0. { 0xc4c469 } else { 0xa3a14a };
            add(
                p.pos + offset,
                r * (1.62 + 0.23 * a.cos()),
                0.32 * a.sin(),
                tint,
                fade * 0.89,
            );
        }
    }
    // Bridge the animated rump and the first free cloud while the jet is on.
    if rig.song.kick > 0. {
        let start = rig.upper_point(vec3(0., 9.22, -4.13));
        for i in 0..6 {
            let d = i as f32 * 0.42;
            add(
                start + rig.yaw_quat() * vec3(0., -0.08 * d, -d),
                (1.22 + 0.51 * d) * rig.song.kick,
                0.,
                0xb3b154,
                0.93 * rig.song.kick,
            );
        }
    }
    lobes[..count].sort_unstable_by(|a, b| b.depth.total_cmp(&a.depth));
    const GAS: Rect = Rect::new(3., 0., 1., 1.);
    for p in &lobes[..count] {
        batch.billboard(
            p.center,
            right,
            up,
            Vec2::splat(p.size),
            p.roll,
            GAS,
            col_a(p.color, p.opacity),
        );
    }
}
