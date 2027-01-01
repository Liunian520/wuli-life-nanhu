//! WebGL and desktop GL keep the original bind mesh resident. The same Pose as the CPU
//! fallback supplies all joints. Only the small pose block changes per frame.
use super::*;
use macroquad::{camera::Camera, miniquad as mq, window::get_internal_gl};
use mq::{BufferSource, BufferType, BufferUsage, UniformDesc, UniformType};

const VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec3 surface;
attribute vec2 texcoord;
attribute vec4 skin;
attribute vec2 legs;
uniform mat4 Projection;
uniform vec4 Hip, Feet, Upper, Yaw, Motion;
uniform vec4 ArmL, ForeL, JointL, ArmR, ForeR, JointR;
uniform vec3 KneeL, AnkleL, KneeR, AnkleR;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
varying float v_solid;
vec3 turn(vec4 q, vec3 p) {
    return p + 2.0*cross(q.xyz, cross(q.xyz,p)+q.w*p);
}
void main() {
    vec3 p = position, n = surface;
    bool right = skin.x == 0. ? p.x > 0. : skin.x > 0.;
    if (skin.x != 0.) {
        vec4 a = right ? ArmR : ArmL, b = right ? ForeR : ForeL;
        vec4 joint = right ? JointR : JointL;
        float w = skin.z, angle = joint.w;
        vec4 q = a;
        if (w >= 1.) q = b;
        else if (w > 0.) {
            if (angle < 0.001) q = normalize(mix(a,b,w));
            else q = (a*sin(angle*(1.-w)) + b*sin(angle*w))/sin(angle);
        }
        p = joint.xyz + turn(q,p);
        n = turn(q,n);
    } else if (position.y > 21. && position.z > 1.) {
        p += n * (skin.z * Motion.x);
        p.z -= skin.w;
    } else {
        p.z *= 1. + Motion.y*skin.z;
        p.z += Motion.z*skin.w;
    }
    v_pos = Hip.xyz + turn(Upper,p-vec3(0.,9.,0.))*Hip.w;
    v_n = turn(Upper,n);
    if (legs.y > 0.) {
        vec3 shift = mix(right ? AnkleR : AnkleL, right ? KneeR : KneeL, legs.x);
        v_pos = mix(v_pos, Feet.xyz+turn(Yaw,p+shift)*Hip.w, legs.y);
        v_n = mix(v_n,turn(Yaw,n),legs.y);
    }
    v_uv = texcoord;
    v_col = vec4(214.,175.,86.,abs(skin.x)*64.)/255.;
    v_solid = skin.y;
    gl_Position = Projection*vec4(v_pos,1.);
}"#;

// Bake all time-independent weights once, including the subdivided face.
fn vertex(v: &BindVertex) -> [f32; 14] {
    let mut p = v.p;
    let mut patch = v.patch;
    let (mut a, mut b) = (0., 0.);
    let mut legs = [0., 0.];
    if v.arm {
        patch = patch.max(ease((6.42 - p.x.abs()) / 0.95) * ease((p.y - 9.4) / 1.1));
        a = ease((14.6 - p.y) / 2.4);
        p -= vec3(if p.x > 0. { 6.62 } else { -6.62 }, 13.36, 0.54);
    } else {
        if p.y > 21. && p.z > 1. {
            let offset = vec3((p.x - 0.035).abs() - 1.59, p.y - 24.16, p.z - 2.15);
            a = 0.09 * (1. - ease(offset.length_squared() / 0.60));
            let smile = p.y - 22.72 - 0.084 * p.x * p.x;
            b = 0.045 * (1. - ease(p.x * p.x / 1.60 + smile * smile / 0.06));
        } else if p.y > 7. {
            a = ease((p.y - 7.) / 4.) * ease((21. - p.y) / 5.);
            b = a * ease((p.z - 2.) / 2.);
        }
        if p.y < 9. {
            legs = [ease((p.y - 1.8) / 3.4), ease((9. - p.y) / 4.8)];
        }
    }
    [
        p.x,
        p.y,
        p.z,
        v.n.x,
        v.n.y,
        v.n.z,
        v.uv.x,
        v.uv.y,
        if v.arm {
            if v.p.x > 0. { 1. } else { -1. }
        } else {
            0.
        },
        patch,
        a,
        b,
        legs[0],
        legs[1],
    ]
}

struct Batch {
    vertex: mq::BufferId,
    index: mq::BufferId,
    count: i32,
}

#[repr(C)]
struct Uniforms {
    projection: [f32; 16],
    pose: [[f32; 4]; 5],
    arms: [[[f32; 4]; 3]; 2],
    legs: [[[f32; 3]; 2]; 2],
    inverse: [f32; 16],
    portrait: [f32; 4],
    expression: [f32; 4],
    light: [f32; 3],
    camera: [f32; 3],
    flash: f32,
    enrage: f32,
    thermal: f32,
    role: f32,
    time: f32,
}

pub(in crate::invasion) struct Skin {
    shader: mq::ShaderId,
    pipeline: mq::Pipeline,
    batches: [Vec<Batch>; 3],
}

impl Skin {
    pub(in crate::invasion) fn new() -> Option<Self> {
        use UniformType::{Float1, Float3, Float4, Mat4};
        use mq::{VertexAttribute as A, VertexFormat as V};
        let mut uniforms = vec![UniformDesc::new("Projection", Mat4)];
        for name in [
            "Hip", "Feet", "Upper", "Yaw", "Motion", "ArmL", "ForeL", "JointL", "ArmR", "ForeR",
            "JointR",
        ] {
            uniforms.push(UniformDesc::new(name, Float4));
        }
        for name in ["KneeL", "AnkleL", "KneeR", "AnkleR"] {
            uniforms.push(UniformDesc::new(name, Float3));
        }
        uniforms.extend([
            UniformDesc::new("WorldToNaiwa", Mat4),
            UniformDesc::new("Portrait", Float4),
            UniformDesc::new("Expression", Float4),
            UniformDesc::new("LightDir", Float3),
            UniformDesc::new("CamPos", Float3),
            UniformDesc::new("HitFlash", Float1),
            UniformDesc::new("Enrage", Float1),
            UniformDesc::new("Thermal", Float1),
            UniformDesc::new("ThermalRole", Float1),
            UniformDesc::new("Time", Float1),
        ]);
        // SAFETY: one render thread, during resource warm-up.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: VERT,
                    fragment: vfx::FROG_SKIN_FRAG,
                },
                mq::ShaderMeta {
                    uniforms: mq::UniformBlockLayout { uniforms },
                    images: vec!["Texture".into()],
                },
            )
            .ok()?;
        let pipeline = ctx.new_pipeline(
            &[mq::BufferLayout::default()],
            &[
                A::new("position", V::Float3),
                A::new("surface", V::Float3),
                A::new("texcoord", V::Float2),
                A::new("skin", V::Float4),
                A::new("legs", V::Float2),
            ],
            shader,
            mq::PipelineParams {
                depth_test: mq::Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );
        // Body buffers are shared by both face detail levels.
        let batches = std::array::from_fn(|i| {
            let mut out = vec![];
            let mut verts = Vec::new();
            let mut indices = Vec::new();
            let mut flush = |v: &mut Vec<[f32; 14]>, ix: &mut Vec<u16>| {
                if ix.is_empty() {
                    return;
                }
                out.push(Batch {
                    vertex: ctx.new_buffer(
                        BufferType::VertexBuffer,
                        BufferUsage::Immutable,
                        BufferSource::slice(v),
                    ),
                    index: ctx.new_buffer(
                        BufferType::IndexBuffer,
                        BufferUsage::Immutable,
                        BufferSource::slice(ix),
                    ),
                    count: ix.len() as i32,
                });
                v.clear();
                ix.clear();
            };
            for part in parts(i == 2).filter(|p| p.has_head == (i != 0)) {
                if verts.len() + part.vertices.len() > u16::MAX as usize {
                    flush(&mut verts, &mut indices);
                }
                let offset = verts.len() as u16;
                verts.extend(part.vertices.iter().map(vertex));
                indices.extend(part.indices.iter().map(|index| offset + index));
            }
            flush(&mut verts, &mut indices);
            out
        });
        Some(Self {
            shader,
            pipeline,
            batches,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::invasion) fn draw(
        &self,
        cam: &Camera3D,
        rig: &FrogRig,
        tex: &Texture2D,
        inverse: Mat4,
        portrait: Vec4,
        thermal: f32,
        sunlight: Vec3,
    ) {
        let pose = Pose::new(rig);
        let arms = pose.arms.map(|arm| {
            let q = if arm.upper.dot(arm.lower) < 0. {
                -arm.lower
            } else {
                arm.lower
            };
            let theta = arm.upper.dot(q).clamp(0., 1.).acos();
            [
                arm.upper.to_array(),
                q.to_array(),
                arm.elbow.extend(theta).to_array(),
            ]
        });
        let legs = std::array::from_fn(|i| {
            let (_, knee, ankle) = pose.legs[i];
            let side = if i == 0 { -1. } else { 1. };
            [
                (knee - vec3(side * 3.08, 4.9, -0.36)).to_array(),
                (ankle - vec3(side * 3.70, 0.76, -0.62)).to_array(),
            ]
        });
        let params = Uniforms {
            projection: cam.matrix().to_cols_array(),
            pose: [
                pose.hip.extend(rig.total_scale).to_array(),
                pose.feet.extend(0.).to_array(),
                pose.upper.to_array(),
                pose.yaw.to_array(),
                [
                    if rig.blink || rig.staggered { 0.08 } else { 1. },
                    pose.breath - 1.,
                    if rig.belly_clutch {
                        0.15 * rig.laugh_shudder
                    } else {
                        0.
                    },
                    0.,
                ],
            ],
            arms,
            legs,
            inverse: inverse.to_cols_array(),
            portrait: portrait.to_array(),
            expression: rig.song.expression.to_array(),
            light: sunlight.to_array(),
            camera: cam.position.to_array(),
            flash: rig.hit_flash,
            enrage: if rig.enraged { 1. } else { 0. },
            thermal,
            role: 0.,
            time: rig.time,
        };
        let pass = cam
            .render_target
            .as_ref()
            .map(|rt| rt.render_pass.raw_miniquad_id());
        let images = [tex.raw_miniquad_id()];
        // SAFETY: flush the scene, finish this pass before returning to Macroquad.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_pass(pass, mq::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_uniforms(mq::UniformsSource::table(&params));
        let level = if portrait.w > 0.5 { 2 } else { 1 };
        for batch in self.batches[0].iter().chain(&self.batches[level]) {
            ctx.apply_bindings_from_slice(&[batch.vertex], batch.index, &images);
            ctx.draw(0, batch.count, 1);
        }
        ctx.end_render_pass();
    }
}

impl Drop for Skin {
    fn drop(&mut self) {
        // SAFETY: VfxAssets is owned by the render future.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        for batch in self.batches.iter().flatten() {
            ctx.delete_buffer(batch.vertex);
            ctx.delete_buffer(batch.index);
        }
        ctx.delete_pipeline(self.pipeline);
        ctx.delete_shader(self.shader);
    }
}
