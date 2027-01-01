//! World-space shot wake and a camera-relative bolt animation. Both remain
//! attached to the same weapon transform that drives the character's hands.
use super::*;

#[derive(Default)]
pub(super) struct BoltPose {
    pub(super) shoulder: f32,
    hand: f32,
    pub(super) lift: f32,
    pub(super) slide: f32,
    ejection: Option<f32>,
}
impl BoltPose {
    pub(super) fn new(raid: &Raid, kind: FirearmKind) -> Self {
        if kind == FirearmKind::SniperRifle
            && let Some(m) = raid.reload_motion().filter(|m| m.id == 31 && m.empty)
        {
            return Self::empty_reload(m);
        }
        let Some(t) = raid.bolt_age().filter(|_| kind == FirearmKind::SniperRifle) else {
            return Self::default();
        };
        let ramp = |a, b| smoothstep_f32(a, b, t);
        Self {
            shoulder: ramp(0.175, 0.37) - ramp(0.70, 0.90),
            hand: ramp(0.18, 0.31) - ramp(0.735, 0.88),
            lift: ramp(0.28, 0.38) - ramp(0.67, 0.75),
            slide: ramp(0.365, 0.485) - ramp(0.535, 0.675),
            ejection: (0.43..0.84).contains(&t).then_some(t - 0.43),
        }
    }
    // Open once on the last shot and park the carriage at the back
    // until the fresh magazine is in place. The right hand supports
    // the rifle at its grip while the left hand changes the magazine.
    fn empty_reload(m: crate::invasion::reload::ReloadMotion) -> Self {
        let t = m.elapsed;
        let ramp = |a, b| smoothstep_f32(a, b, t);
        let push = m.chamber.unwrap_or(m.seat);
        let open = m.back - 0.15;
        Self {
            shoulder: ramp(0.10, open) - ramp(m.back + 0.08, m.eject + 0.09) + ramp(m.seat, push)
                - ramp(m.close, m.grip),
            hand: ramp(0.07, open) - ramp(m.back + 0.035, m.eject) + ramp(m.seat, push)
                - ramp(m.close + 0.035, m.grip),
            lift: ramp(open, open + 0.08) - ramp(m.close - 0.107, m.close),
            slide: ramp(open + 0.067, m.back) - ramp(push, m.close - 0.087),
            ejection: (m.casing && (m.back..m.back + 0.41).contains(&t)).then_some(t - m.back),
        }
    }
    pub(super) fn grasp(&self, hand: &mut hands::Hand, pose: &WeaponPose, palm: Vec3) {
        hand.hold_bolt(pose, palm, self.hand);
    }
    fn pivot(&self) -> Vec3 {
        vec3(0.003, 0.056, 0.077 + self.slide * 0.133)
    }
    fn handle(&self) -> Vec3 {
        self.pivot() + Quat::from_rotation_z(self.lift * 0.95 - 0.41) * vec3(0.079, 0., -0.002)
    }
    pub(super) fn palm(&self, pose: &WeaponPose) -> Vec3 {
        let home = pose.grip_r;
        let contact = pose.origin + pose.rot * (self.handle() * pose.scale);
        let reach = self.hand * (1. - self.hand) * 4.;
        home.lerp(contact, self.hand) + pose.rot * vec3(0.056, 0.017, 0.01) * reach
    }
}
pub(super) fn hardware(batch: &mut VfxBatch, raid: &Raid, kind: FirearmKind, pose: &WeaponPose) {
    if kind != FirearmKind::SniperRifle || !raid.field_weapons() {
        return;
    }
    let b = BoltPose::new(raid, kind);
    let world = |p: Vec3| pose.origin + pose.rot * (p * pose.scale);
    let size = pose.scale;
    const RAW_METAL: [f32; 4] = [-2.; 4];
    let port = vec3(0.045, 0.053, 0.072);
    if raid.gun_id(kind) != Some(31) {
        batch.push_box_uv(
            world(port),
            vec3(0.006, 0.05, 0.155) * size,
            pose.rot,
            QUAD_TL,
            c(0x181f24),
        );
        let pivot = b.pivot();
        let knob = b.handle();
        let metal = c(0x9dacb8);
        batch.push_cyl_uv(
            world(pivot - Vec3::Z * 0.12),
            world(pivot + Vec3::Z * 0.021),
            0.017 * size,
            0.017 * size,
            RAW_METAL,
            metal,
            10,
        );
        batch.push_cyl_uv(
            world(pivot),
            world(knob),
            0.011 * size,
            0.009 * size,
            RAW_METAL,
            metal,
            9,
        );
        let lever = (knob - pivot).normalize() * 0.016;
        batch.push_cyl_uv(
            world(knob - lever),
            world(knob + lever),
            0.023 * size,
            0.020 * size,
            QUAD_TL,
            WHITE,
            12,
        );
    }
    // Use a ballistic arc for the tumbling case. +X points out of the port.
    if let Some(t) = b.ejection {
        let p = world(port + vec3(0.035, 0.012, 0.)) + pose.rot * vec3(1.47, 1.32, -0.35) * t
            - Vec3::Y * (4.9 * t * t);
        let spin = pose.rot * Quat::from_rotation_z(13. * t) * Quat::from_rotation_y(33. * t);
        let axis = spin * Vec3::Z * size;
        let brass = c(0xffbc52);
        let gold = c(0xffdf8d);
        for (a, z, r1, r2, col) in [
            (-0.042, -0.026, 0.009, 0.010, gold),
            (-0.026, -0.018, 0.010, 0.014, brass),
            (-0.018, 0.030, 0.014, 0.015, brass),
            (0.030, 0.033, 0.012, 0.012, c(0x985112)),
            (0.033, 0.038, 0.016, 0.016, gold),
            (0.038, 0.039, 0.016, 0., brass),
            (-0.042, -0.043, 0.009, 0., c(0x392615)),
        ] {
            batch.push_cyl_uv(
                p + axis * a,
                p + axis * z,
                r1 * size,
                r2 * size,
                RAW_METAL,
                col,
                12,
            );
        }
    }
}

// Draw a tapered streak, with narrow, broken pressure arcs in its wake. The
// projected width stays small at the muzzle and readable at the far end.
pub(super) fn wake(beams: &mut VfxBatch, mut shot: extraction::Wake, cam: &Camera3D, lite: bool) {
    // The zeroed muzzle lines up with the vertical crosshair at full zoom.
    // Let the visible slipstream peel off the bore on the ejection side.
    // The moving tip and the contact point stay on the simulated projectile.
    let fwd = (shot.end - shot.start).normalize_or_zero();
    let side = fwd.cross(Vec3::Y).normalize_or_zero();
    shot.start +=
        (side * 0.054 - side.cross(fwd) * 0.037) * (shot.start.distance(shot.end) * 0.33).min(1.);
    let span = shot.end - shot.start;
    let length = span.length();
    if length < 0.08 {
        return;
    }
    let axis = span / length;
    let forward = (cam.target - cam.position).normalize_or_zero();
    let right = axis.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let up = right.cross(axis).normalize_or_zero();
    let tangent = (cam.fovy * 0.5).tan();
    let width =
        |point: Vec3| ((point - cam.position).dot(forward) * tangent * 0.024).clamp(0.004, 0.16);
    let interval = shot.flight.max(0.0001);
    let start = (1. - (extraction::WAKE_TIME - shot.fade) / interval).max(0.);
    if start >= 1. || (shot.end - cam.position).dot(forward) < 0.025 {
        return;
    }
    let steps = if lite { 16 } else { 34 };
    let at = |u: f32| {
        let p = shot.start + span * u;
        let age = shot.fade + interval * (1. - u);
        let radius = (0.002 + age * 0.115) * (0.3 + 0.7 * (u * 14.).min(1.));
        let twist = length * u * 0.86 + age * 6.3;
        let curl = right * (twist.sin() * 0.71) + up * ((twist * 0.69).cos() * 0.45 + age * 1.6);
        (p, age, p + curl * radius)
    };
    // Taper each quad in world space by the depth at *each* end.
    // Two vertices coincide in adjacent quads, avoiding seams at close range.
    let mut stripe = |a: Vec3, b: Vec3, scale: f32, col: Color| {
        let normal = (b - a)
            .cross(cam.position - a)
            .try_normalize()
            .unwrap_or(right)
            * scale;
        let u = normal * width(a);
        let v = normal * width(b);
        beams.quad_uv(
            [a - u, b - v, b + v, a + u],
            [vec2(-2., 0.), vec2(-2., 0.), vec2(-2., 1.), vec2(-2., 1.)],
            col,
            Vec4::ZERO,
        );
    };
    let mut last = at(start);
    for i in 1..=steps {
        let u = start + (1. - start) * (i as f32 / steps as f32).powf(1.7);
        let now = at(u);
        let sharp = (1. - now.1 / 0.33).clamp(0., 1.);
        let vapor = (1. - now.1 / extraction::WAKE_TIME).clamp(0., 1.);
        stripe(
            last.2,
            now.2,
            0.66 + now.1.min(0.77) * 2.8,
            col_a(0xc0e4f8, vapor * 0.68),
        );
        if sharp > 0. {
            stripe(last.0, now.0, 0.57, col_a(0xfff2bb, sharp.sqrt()));
        }
        last = now;
    }
    // Broken arcs expand after the projectile passes each point. They live
    // at fixed distances down the path; the camera can move away from them.
    for (j, d) in [1.25, 3.65, 8.4, 16.2, 27., 46., 74.]
        .into_iter()
        .enumerate()
    {
        if d > length || (lite && j % 2 != 0) {
            continue;
        }
        let age = shot.fade + interval * (1. - d / length);
        if age > 0.72 {
            continue;
        }
        let mid = shot.start + axis * d;
        let rad = (0.005 + 0.164 * age) * (1. + d * 0.067);
        let opacity = (1. - age / 0.72).powf(1.28);
        let count = if lite { 12 } else { 24 };
        for n in 0..count {
            let angle = n as f32 * TAU / count as f32;
            let brightness = (angle * 2.0 + j as f32 * 4.7).cos() * 0.45 + 0.55;
            if brightness < 0.24 {
                continue;
            }
            let vector = |a: f32| right * a.cos() + up * a.sin();
            let a = vector(angle);
            let b = vector(angle + TAU / count as f32);
            let thick = (rad * 0.05).max(width(mid) * 0.46);
            let quad = [
                mid + a * rad,
                mid + b * rad,
                mid + b * (rad + thick),
                mid + a * (rad + thick),
            ];
            beams.quad_uv(
                quad,
                [vec2(-2., 0.), vec2(-2., 0.), vec2(-2., 1.), vec2(-2., 1.)],
                col_a(0xc5e6ff, opacity * brightness * 0.86),
                Vec4::ZERO,
            );
        }
    }
}

#[test]
fn empty_reload_bolt_stays_open_and_only_ejects_a_live_shot_case() {
    use crate::invasion::reload::ReloadMotion;
    for casing in [false, true] {
        let m = ReloadMotion::new(31, true);
        let at = |elapsed| {
            BoltPose::empty_reload(ReloadMotion {
                elapsed,
                casing,
                ..m
            })
        };
        assert_eq!(at(0.).lift, 0.);
        assert_eq!(at(0.).slide, 0.);
        assert_eq!(at(m.back).ejection.is_some(), casing);
        for t in [m.back, m.eject, m.out, m.enter, m.seat, m.chamber.unwrap()] {
            assert_eq!(at(t).lift, 1.);
            assert_eq!(at(t).slide, 1.);
        }
        assert_eq!(at(m.out).hand, 0.);
        assert_eq!(at(m.chamber.unwrap()).hand, 1.);
        assert!(at(m.seat).ejection.is_none());
        for t in [m.close, m.duration] {
            assert_eq!(at(t).lift, 0.);
            assert_eq!(at(t).slide, 0.);
        }
        assert_eq!(at(m.grip).hand, 0.);
        assert_eq!(at(m.duration).shoulder, 0.);
    }
}
