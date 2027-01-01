//! Runtime binding for the single painted mesh in frog.blend (Naiwa Hub).
//! The exporter separates the fused arms and preserves the original corner UVs.
use super::{frog::FrogRig, *};

pub(in crate::invasion) mod web;
pub(super) struct Part {
    has_head: bool,
    pub vertices: Vec<BindVertex>,
    pub indices: Vec<u16>,
}

#[derive(Clone, Copy)]
pub(super) struct BindVertex {
    p: Vec3,
    n: Vec3,
    uv: Vec2,
    arm: bool,
    patch: f32,
}

fn base_parts() -> &'static [Part] {
    static DATA: std::sync::OnceLock<Vec<Part>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let (tag, mut bytes) = raid_asset!("naiwa.mesh").split_at(4);
        assert_eq!(tag, b"NHF1");
        let mut result = Vec::new();
        while !bytes.is_empty() {
            let vc = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
            let ic = u16::from_le_bytes([bytes[2], bytes[3]]) as usize;
            let (data, rest) = bytes[4..].split_at(vc * 14);
            let (ix, rest) = rest.split_at(ic * 2);
            let vertices: Vec<_> = data
                .as_chunks::<14>()
                .0
                .iter()
                .map(|v| {
                    let f = |i: usize| i16::from_le_bytes([v[i], v[i + 1]]) as f32 * 0.001;
                    let uv = |i: usize| u16::from_le_bytes([v[i], v[i + 1]]) as f32 / 65535.;
                    let n = |i: usize| v[i] as i8 as f32 / 127.;
                    BindVertex {
                        p: vec3(f(0), f(2), f(4)),
                        n: vec3(n(10), n(11), n(12)).normalize_or(Vec3::Y),
                        uv: vec2(uv(6), uv(8)),
                        arm: v[13] & 1 != 0,
                        patch: (v[13] >> 1) as f32 / 127.,
                    }
                })
                .collect();
            let indices = ix
                .as_chunks::<2>()
                .0
                .iter()
                .map(|v| u16::from_le_bytes([v[0], v[1]]))
                .collect();
            result.push(Part {
                has_head: vertices.iter().any(|v| v.p.y > 19.6 && !v.arm),
                vertices,
                indices,
            });
            bytes = rest;
        }
        result
    })
}

// Phong subdivision projects a shared midpoint onto both end tangents.
// Adjacent triangles (even across UV islands) use the same geometric rule.
fn midpoint(a: BindVertex, b: BindVertex) -> BindVertex {
    let mid = (a.p + b.p) * 0.5;
    let tangent = |v: BindVertex| mid - v.n * (mid - v.p).dot(v.n);
    BindVertex {
        p: mid.lerp((tangent(a) + tangent(b)) * 0.5, 0.58),
        n: (a.n + b.n).normalize_or(a.n),
        uv: (a.uv + b.uv) * 0.5,
        patch: (a.patch + b.patch) * 0.5,
        arm: false,
    }
}

fn refine(part: &Part, out: &mut Vec<Part>) {
    use std::collections::HashMap;
    // 960 faces emit at most 3840 triangles and 5760 distinct vertices.
    for group in part.indices.chunks(960 * 3) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut lookup = HashMap::new();
        let mut point = |i: u16, j: u16| {
            *lookup.entry((i.min(j), i.max(j))).or_insert_with(|| {
                let a = part.vertices[i as usize];
                let id = vertices.len() as u16;
                vertices.push(if i == j {
                    a
                } else {
                    midpoint(a, part.vertices[j as usize])
                });
                id
            })
        };
        for tri in group.as_chunks::<3>().0 {
            let mut ids = [tri[0], tri[1], tri[2]];
            let high = |i: u16| {
                let v = part.vertices[i as usize];
                !v.arm && v.p.y > 19.6
            };
            let count = ids.iter().filter(|&&i| high(i)).count();
            // With two vertices above the boundary, bisect just their shared
            // edge, avoiding cracks between the neck and the original torso.
            if count == 2 {
                while high(ids[2]) {
                    ids.rotate_left(1);
                }
            }
            let [i, j, k] = ids;
            let [a, b, c] = ids.map(|id| point(id, id));
            match count {
                3 => {
                    let (ab, bc, ca) = (point(i, j), point(j, k), point(k, i));
                    indices.extend([a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca]);
                }
                2 => {
                    let ab = point(i, j);
                    indices.extend([a, ab, c, ab, b, c]);
                }
                _ => indices.extend([a, b, c]),
            }
        }
        out.push(Part {
            has_head: true,
            vertices,
            indices,
        });
    }
}

// Reuse the original body buffers at every distance. Cache only the batches
// that actually contain head geometry.
pub(super) fn parts(detail: bool) -> impl Iterator<Item = &'static Part> {
    static HEAD: std::sync::OnceLock<Vec<Part>> = std::sync::OnceLock::new();
    let has_head = |part: &&Part| part.has_head;
    let base = base_parts();
    let head: &[Part] = if detail {
        HEAD.get_or_init(|| {
            let mut refined = Vec::new();
            for part in base.iter().filter(has_head) {
                refine(part, &mut refined);
            }
            refined
        })
    } else {
        &[]
    };
    base.iter()
        .filter(move |part| !detail || !has_head(part))
        .chain(head)
}

pub(super) struct Arm {
    pub root: Vec3,
    pub elbow: Vec3,
    pub palm: Vec3,
    upper: Quat,
    lower: Quat,
    bind_elbow: Vec3,
}

impl Arm {
    pub fn new(rig: &FrogRig, side: f32) -> Self {
        let root = vec3(side * 4.42, 17.68, -0.52);
        let bind_elbow = vec3(side * 6.62, 13.36, 0.54);
        let bind_palm = vec3(side * 6.27, 9.56, 1.62);
        let target = if side < 0. { rig.hand_l } else { rig.hand_r };
        let a = root.distance(bind_elbow);
        let b = bind_elbow.distance(bind_palm);
        let axis = (target - root).normalize_or_zero();
        let distance = target.distance(root).clamp(1., a + b - 0.01);
        let palm = root + axis * distance;
        let along = (a * a - b * b + distance * distance) / (2. * distance);
        let pole = vec3(
            side,
            -0.10,
            if rig.belly_clutch {
                0.54
            } else {
                -0.15 - 0.2 * rig.song.weight
            },
        );
        let elbow = root
            + axis * along
            + (pole - axis * axis.dot(pole)).normalize_or_zero()
                * (a * a - along * along).max(0.).sqrt();
        let upper =
            Quat::from_rotation_arc((bind_elbow - root).normalize(), (elbow - root).normalize());
        let lower = Quat::from_rotation_arc(
            (bind_palm - bind_elbow).normalize(),
            (palm - elbow).normalize(),
        );
        Self {
            root,
            elbow,
            palm,
            upper,
            lower,
            bind_elbow,
        }
    }
    fn skin(&self, p: Vec3, n: Vec3) -> (Vec3, Vec3) {
        // Both bones meet at the elbow. Spherical blending preserves its volume.
        let q = if p.y >= 14.6 {
            self.upper
        } else if p.y <= 12.2 {
            self.lower
        } else {
            self.upper.slerp(self.lower, ease((14.6 - p.y) / 2.4))
        };
        (self.elbow + q * (p - self.bind_elbow), q * n)
    }
}

pub(super) struct Pose<'a> {
    rig: &'a FrogRig,
    arms: [Arm; 2],
    legs: [(Vec3, Vec3, Vec3); 2],
    upper: Quat,
    yaw: Quat,
    hip: Vec3,
    feet: Vec3,
    breath: f32,
}

impl<'a> Pose<'a> {
    pub fn new(rig: &'a FrogRig) -> Self {
        Self {
            rig,
            arms: [-1., 1.].map(|s| Arm::new(rig, s)),
            legs: [-1., 1.].map(|s| rig.leg_joints(s)),
            upper: rig.yaw_quat() * rig.upper_rot_local(),
            yaw: rig.yaw_quat(),
            hip: rig.upper_point(Vec3::Y * 9.),
            feet: rig.lower_point(Vec3::ZERO),
            breath: 1.
                + 0.013 * (rig.time * if rig.enraged { 4.2 } else { 2.7 }).sin()
                + 0.042 * rig.song.weight
                - 0.05 * rig.song.kick,
        }
    }
    pub fn vertex(&self, v: &BindVertex) -> Vertex {
        let rig = self.rig;
        let mut p = v.p;
        let mut n = v.n;
        let i = usize::from(p.x > 0.);
        let mut solid = v.patch;
        // The opaque pass reserves alpha 0 for body and 64 for arms. Raised
        // arms passing in front of the eyes must never receive facial details.
        let tint = Color::from_rgba(214, 175, 86, if v.arm { 64 } else { 0 });
        if v.arm {
            // The static sculpture has a trace of the pale belly on its inner arms.
            // Blend those contact areas into the newly closed underside as they lift.
            let inside = ease((6.42 - p.x.abs()) / 0.95) * ease((p.y - 9.4) / 1.1);
            if inside > 0. {
                solid = solid.max(inside);
            }
            (p, n) = self.arms[i].skin(p, n);
        } else if p.y > 21. && p.z > 1.0 {
            // The eyes sit on the curved surface, symmetrically about x=0.035.
            let offset = vec3((p.x - 0.035).abs() - 1.59, p.y - 24.16, p.z - 2.15);
            let eye = 1. - ease(offset.length_squared() / 0.60);
            let aperture = if rig.blink || rig.staggered { 0.08 } else { 1. };
            p += n * (0.09 * eye * aperture);
            let smile = p.y - 22.72 - 0.084 * p.x * p.x;
            let lip = 1. - ease(p.x * p.x / 1.60 + smile * smile / 0.06);
            p.z -= 0.045 * lip;
        } else if p.y > 7. {
            let w = ease((p.y - 7.) / 4.) * ease((21. - p.y) / 5.);
            p.z *= 1. + (self.breath - 1.) * w;
            if rig.belly_clutch {
                p.z += 0.15 * rig.laugh_shudder * w * ease((p.z - 2.) / 2.);
            }
        }
        let mut world = self.hip + self.upper * (p - Vec3::Y * 9.) * rig.total_scale;
        let mut normal = self.upper * n;
        if !v.arm && p.y < 9. {
            let (_, knee, ankle) = self.legs[i];
            let side = if i == 0 { -1. } else { 1. };
            let shift = (ankle - vec3(side * 3.70, 0.76, -0.62)).lerp(
                knee - vec3(side * 3.08, 4.9, -0.36),
                ease((p.y - 1.8) / 3.4),
            );
            let mix = ease((9. - p.y) / 4.8);
            world = world.lerp(self.feet + self.yaw * (p + shift) * rig.total_scale, mix);
            normal = normal.lerp(self.yaw * n, mix);
        }
        let mut vert = Vertex::new2(world, v.uv, tint);
        vert.normal = normal.extend(solid);
        vert
    }
}

// The aiming ray and swept projectiles sample the same moving targets.
// Centers use the pose's coordinate transforms, including leap and victory shrink.
pub(super) struct Targets {
    spheres: [Vec4; 26],
}

impl Targets {
    pub fn new(raid: &Raid) -> Self {
        let rig = raid.frog_rig();
        Self::posed(&rig, raid.weak_spot_world())
    }
    pub(super) fn posed(rig: &FrogRig, core: Option<Vec3>) -> Self {
        let ball = |center: Vec3, r: f32| center.extend(r * rig.total_scale);
        let upper = |p: Vec3, r: f32| ball(rig.upper_point(p), r);
        let mut spheres = [Vec4::ZERO; 26];
        spheres[..5].copy_from_slice(&[
            upper(vec3(0., 23.2, 0.20), 2.92),
            upper(vec3(0., 19.45, -0.52), 3.48),
            upper(vec3(0., 16.2, -0.33), 4.78),
            upper(vec3(0., 12.6, 0.), 5.36),
            upper(vec3(0., 10.1, 0.), 4.02),
        ]);
        for (side, group) in [-1., 1.]
            .into_iter()
            .zip(spheres[5..25].as_chunks_mut::<10>().0)
        {
            let arm = Arm::new(rig, side);
            let (hip, knee, ankle) = rig.leg_joints(side);
            let lower = |p, r| ball(rig.lower_point(p), r);
            group.copy_from_slice(&[
                upper(arm.root, 1.62),
                upper(arm.root.lerp(arm.elbow, 0.53), 1.52),
                upper(arm.elbow, 1.37),
                upper(arm.elbow.lerp(arm.palm, 0.50), 1.25),
                upper(arm.palm, 1.35),
                lower(hip.lerp(knee, 0.42), 2.0),
                lower(knee, 1.65),
                lower(knee.lerp(ankle, 0.48), 1.23),
                lower(ankle, 0.92),
                lower(ankle + vec3(side * 0.85, 0., 1.58), 1.22),
            ]);
        }
        if let Some(core) = core {
            spheres[25] = core.extend(1.62);
        }
        Self { spheres }
    }

    pub fn first_hit(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        first_sphere_hit(&self.spheres, from, to)
    }
}

pub(super) fn first_sphere_hit(spheres: &[Vec4], from: Vec3, to: Vec3) -> Option<Vec3> {
    let delta = to - from;
    let length = delta.length();
    let dir = delta.normalize_or_zero();
    let mut best = f32::INFINITY;
    for sphere in spheres {
        if sphere.w <= 0. {
            continue;
        }
        let v = sphere.truncate() - from;
        let along = v.dot(dir);
        let d2 = v.length_squared() - sphere.w * sphere.w;
        if d2 <= 0. {
            return Some(from);
        }
        if along < 0. || along > length + sphere.w {
            continue;
        }
        let discr = along * along - d2;
        if discr >= 0. {
            best = best.min(along - discr.sqrt());
        }
    }
    (best <= length).then(|| from + dir * best.max(0.))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portrait_subdivision_preserves_body_and_shared_uv_edges() {
        let counts = |detail| {
            let mut total = 0;
            let mut head = 0;
            for part in parts(detail) {
                assert!(part.indices.len() <= 12000 && part.vertices.len() <= 6000);
                for tri in part.indices.as_chunks::<3>().0 {
                    let is_head = tri.iter().all(|&i| part.vertices[i as usize].p.y > 19.6);
                    total += 1;
                    head += usize::from(is_head);
                }
            }
            (total, head)
        };
        let (base, head) = counts(false);
        let (detail, fine_head) = counts(true);
        assert!(fine_head >= head * 4 && detail > base + head * 3);
        assert!(
            parts(true)
                .filter(|p| !p.has_head)
                .all(|p| base_parts().iter().any(|q| std::ptr::eq(p, q)))
        );
        let face = base_parts().iter().find(|p| p.has_head).unwrap();
        let edge = &face.indices[..2];
        let a = face.vertices[edge[0] as usize];
        let b = face.vertices[edge[1] as usize];
        let mut seam = b;
        seam.uv = Vec2::ZERO;
        assert_eq!(midpoint(a, b).p, midpoint(seam, a).p);
    }

    #[test]
    fn bent_head_raised_hands_and_clear_air_follow_the_pose() {
        let mut raid = Raid::default();
        raid.setup_sonic_laugh_showcase();
        let rig = raid.frog_rig();
        let targets = Targets::new(&raid);
        let head = rig.upper_point(vec3(0., 23.2, 0.2));
        assert!(head.xz().distance(rig.pos) > 8.);
        let dir = rig.upper_normal(Vec3::X);
        assert!(
            targets
                .first_hit(head - dir * 8., head + dir * 8.)
                .is_some()
        );
        raid.setup_battle_showcase(false);
        let rig = raid.frog_rig();
        let targets = Targets::new(&raid);
        let palm = rig.upper_point(Arm::new(&rig, 1.).palm);
        assert!(
            targets
                .first_hit(palm - Vec3::Z * 5., palm + Vec3::Z * 5.)
                .is_some()
        );
        let below = rig.lower_point(Vec3::ZERO) - Vec3::Y * 3.;
        assert!(
            targets
                .first_hit(below - Vec3::X * 12., below + Vec3::X * 12.)
                .is_none()
        );
        let gap = rig.lower_point(Vec3::Y * 3.);
        let z = rig.yaw_quat() * Vec3::Z;
        assert!(targets.first_hit(gap - z * 12., gap + z * 12.).is_none());
    }
}
