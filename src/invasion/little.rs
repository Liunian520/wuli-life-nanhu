//! Little Naiwa (Naiwa Hub dot-naiwa-1164). The GLB is two units tall,
//! faces +Z and has separate solid eyes and mouth, all with vertex pigment.
use super::*;
mod gpu;
pub(super) use gpu::Swarm;

pub(super) struct Part {
    pub vertices: Vec<BindVertex>,
    pub indices: Vec<u16>,
    pub material: u8,
}

pub(super) struct BindVertex {
    p: Vec3,
    normal: Vec3,
    rgb: Vec3,
    arm: f32,
    foot: f32,
}

pub(super) fn parts(lod: usize) -> &'static [Part] {
    static CACHE: [std::sync::OnceLock<Vec<Part>>; 4] = [const { std::sync::OnceLock::new() }; 4];
    CACHE[lod].get_or_init(|| {
        let mut data = crate::packed::mesh(raid_asset!("little.mesh"), b"NLF1");
        let read = |d: &[u8]| u16::from_le_bytes([d[0], d[1]]) as usize;
        let mut parts = Vec::new();
        for level in 0..=lod {
            let batches = read(data);
            data = &data[2..];
            for _ in 0..batches {
                let material = data[0];
                data = &data[1..];
                let batch = crate::packed::next(&mut data);
                if level != lod {
                    continue;
                }
                let decoded = batch.decode::<12, 2>();
                let (vs, ix) = decoded.split_at(batch.vertices * 12);
                let vertices = vs
                    .as_chunks::<12>()
                    .0
                    .iter()
                    .map(|v| {
                        let f = |i: usize| i16::from_le_bytes([v[i], v[i + 1]]) as f32 / 15000.;
                        let p = vec3(f(0), f(2), f(4));
                        let normal = vec3(v[6] as i8 as f32, v[7] as i8 as f32, v[8] as i8 as f32)
                            .normalize_or(Vec3::Y);
                        let rgb = vec3(v[9] as f32, v[10] as f32, v[11] as f32) / 255.;
                        let arm = ease((p.x.abs() - 0.54) / 0.22) * ease((p.y - 0.79) / 0.16);
                        let foot = ease((0.35 - p.y) / 0.21);
                        BindVertex {
                            p,
                            normal,
                            rgb,
                            arm,
                            foot,
                        }
                    })
                    .collect();
                let indices = ix
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|v| read(v) as u16)
                    .collect();
                parts.push(Part {
                    vertices,
                    indices,
                    material,
                });
            }
        }
        parts
    })
}

pub(super) fn level(projected_height: f32, lite: bool) -> usize {
    // Budget by screen coverage, independent of the gameplay scale.
    if projected_height >= 200. && !lite {
        0
    } else if projected_height >= 95. {
        1
    } else if projected_height >= 36. {
        2
    } else {
        3
    }
}

pub(super) struct Hop {
    origin: Vec3,
    rot: Quat,
    size: Vec3,
    arms: [Quat; 2],
    step: f32,
    skin: Vec3,
    pub(super) fury: bool,
    flash: f32,
}

impl Hop {
    pub fn new(mf: &MiniFrog) -> Self {
        let (s, c) = mf.hop_phase.sin_cos();
        let lift = s.abs();
        let spread = mf.stretch().sqrt().recip() * mf.scale();
        Self {
            origin: mf.origin(),
            rot: Quat::from_rotation_y(-mf.yaw) * Quat::from_rotation_x(0.075 * lift),
            size: vec3(spread, mf.height() * 0.5, spread),
            arms: [-1., 1.].map(|side| {
                Quat::from_rotation_z(side * (0.43 * lift - 0.09))
                    * Quat::from_rotation_y(-side * (0.14 + 0.21 * s * c))
            }),
            step: s * 0.105,
            fury: false,
            skin: if mf.elite {
                vec3(1.0, 0.84, 0.65)
            } else {
                Vec3::ONE
            },
            flash: (mf.hit_flash * 4.5 + 0.13 * (1. - mf.hp / mf.max_hp.max(1.))).clamp(0., 0.72),
        }
    }
    // Rotate about the belly for the aerial somersault and the landing flop.
    // Mesh, GPU uniforms and hit volumes must all use this same transform.
    pub(super) fn tumble(&mut self, angle: f32) {
        let pivot = Vec3::Y * self.size.y;
        self.rot *= Quat::from_rotation_x(angle);
        self.origin += pivot - self.rot * pivot;
        self.origin.y -= self.size.y * 0.29 * angle.sin().powi(2);
    }
    fn point(&self, p: Vec3) -> Vec3 {
        self.origin + self.rot * (self.size * p)
    }
    fn arm_point(&self, p: Vec3) -> Vec3 {
        let pivot = vec3(p.x.signum() * 0.54, 1.0, 0.);
        pivot + self.arms[usize::from(p.x > 0.)] * (p - pivot)
    }
    pub fn vertex(&self, v: &BindVertex, material: u8) -> Vertex {
        let mut p = v.p;
        let mut n = v.normal;
        if v.arm > 0. {
            n = n.lerp(self.arms[usize::from(p.x > 0.)] * n, v.arm);
            p = p.lerp(self.arm_point(p), v.arm);
        } else if v.foot > 0. {
            p.z += p.x.signum() * self.step * v.foot;
        }
        let color = if material == 1 && self.fury {
            vec3(1., 0.035, 0.015)
        } else if material == 2 {
            v.rgb * self.skin
        } else {
            v.rgb
        };
        let color = color.lerp(vec3(1., 0.94, 0.78), self.flash);
        let mut vert = Vertex::new2(
            self.point(p),
            vec2(material as f32, 0.),
            Color::new(color.x, color.y, color.z, 1.),
        );
        vert.normal = (self.rot * (n / self.size).normalize_or_zero()).extend(1.);
        vert
    }
    fn spheres(&self) -> [Vec4; 7] {
        let mut balls = [Vec4::ZERO; 7];
        balls[0] = vec4(0., 0.75, 0., 0.65);
        balls[1] = vec4(0., 1.18, 0., 0.56);
        balls[2] = vec4(0., 1.51, 0., 0.50);
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            balls[3 + i] = self
                .arm_point(vec3(side * 0.755, 1.064, 0.038))
                .extend(0.234);
            balls[5 + i] = vec4(side * 0.31, 0.218, side * self.step, 0.236);
        }
        balls
    }
    pub fn first_hit(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        // Test in the compressed/extended local frame, not an oversized upright cylinder.
        let local = |v| (self.rot.conjugate() * (v - self.origin)) / self.size;
        naiwa::first_sphere_hit(&self.spheres(), local(from), local(to)).map(|p| self.point(p))
    }
}

impl Raid {
    pub(crate) fn mini_shadow(&self, f: &MiniFrog, scene: &mut Scene) {
        let pose = self.mini_pose(f);
        for ball in pose.spheres() {
            scene.ball(pose.point(ball.truncate()), pose.size * ball.w, 0xffffff);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_and_simplified_levels_preserve_both_eyes_and_mouth() {
        let mut count = usize::MAX;
        for lod in 0..4 {
            let mesh = parts(lod);
            let tris = mesh
                .iter()
                .map(|part| part.indices.len() / 3)
                .sum::<usize>();
            if lod == 0 {
                assert_eq!(tris, 137658);
            }
            assert!(tris < count);
            count = tris;
            assert!(mesh.iter().any(|part| part.material == 0));
            for side in [-1., 1.] {
                assert!(
                    mesh.iter()
                        .any(|part| part.material == 1 && part.vertices[0].p.x * side > 0.)
                );
            }
            for part in mesh {
                assert!(part.vertices.len() <= 6000 && part.indices.len() <= 12000);
                assert!(
                    part.indices
                        .iter()
                        .all(|&idx| (idx as usize) < part.vertices.len())
                );
            }
        }
        assert_eq!(level(450., false), 0);
        assert_eq!(level(280., false), 0);
        assert_eq!(level(280., true), 1);
        assert_eq!(level(450., true), 1);
        assert_eq!(level(25., false), 3);
    }

    #[test]
    fn airborne_targets_follow_face_swing_and_elite_size() {
        let mut raid = Raid::default();
        raid.setup_battle_showcase(false);
        for mf in raid.mini_frogs() {
            let pose = Hop::new(mf);
            assert_eq!(pose.point(Vec3::ZERO), mf.origin());
            let crown = pose.point(Vec3::Y * 2.);
            assert!((crown.y - mf.vertical_span().1).abs() < 0.02);
            let z = pose.rot * Vec3::Z * 5.;
            for p in [
                vec3(0., 1.56, 0.),
                pose.arm_point(vec3(0.82, 1.05, 0.)),
                vec3(-0.31, 0.12, 0.),
            ] {
                let center = pose.point(p);
                assert!(pose.first_hit(center - z, center + z).is_some());
            }
            for p in [vec3(0., -0.16, 0.), vec3(0.85, 1.72, 0.)] {
                let center = pose.point(p);
                assert!(pose.first_hit(center - z, center + z).is_none());
            }
        }
    }
}
