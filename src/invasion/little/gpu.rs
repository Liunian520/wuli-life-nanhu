//! Per-instance pose uniforms drive the original four detail levels. The CPU
//! Hop remains the authority for collision, shadows and shader fallback.
use super::*;
use macroquad::{camera::Camera, miniquad as mq, window::get_internal_gl};
use mq::{BufferId, BufferSource, BufferType, BufferUsage, UniformDesc, UniformType};

const VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec3 surface;
attribute vec3 pigment;
attribute vec3 weights;
uniform mat4 Projection;
uniform vec4 RootStep;
uniform vec4 SizeFlash;
uniform vec4 Rotation;
uniform vec4 LeftArm;
uniform vec4 RightArm;
uniform vec3 Skin;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
varying float v_solid;
vec3 rotateQ(vec4 q,vec3 v) {
    return v + 2.0*cross(q.xyz, cross(q.xyz,v)+q.w*v);
}
void main(){
    vec3 p=position;
    vec3 n=surface;
    if(weights.x>0.0){
        vec4 arm=p.x>0.0?RightArm:LeftArm;
        vec3 pivot=vec3(sign(p.x)*0.54,1.0,0.0);
        n=mix(n,rotateQ(arm,n),weights.x);
        p=mix(p,pivot+rotateQ(arm,p-pivot),weights.x);
    }else{
        p.z+=sign(p.x)*RootStep.w*weights.y;
    }
    v_pos=RootStep.xyz+rotateQ(Rotation,SizeFlash.xyz*p);
    v_n=rotateQ(Rotation,normalize(n/SizeFlash.xyz));
    vec3 tint=weights.z==2.0?pigment*Skin:pigment;
    v_col=vec4(floor(mix(tint,vec3(1.,0.94,0.78),SizeFlash.w)*255.)/255.,1.);
    v_uv=vec2(weights.z,0.);
    v_solid=1.;
    gl_Position=Projection*vec4(v_pos,1.);
}"#;

type Packed = [[f32; 3]; 4];

// Material is already a vertex attribute. Preserve exporter order, splitting
// only at the 16-bit vertex boundary, not at every small source part.
fn pack(level: usize, mut emit: impl FnMut(&[Packed], &[u16])) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for part in parts(level) {
        if vertices.len() + part.vertices.len() > u16::MAX as usize {
            emit(&vertices, &indices);
            vertices.clear();
            indices.clear();
        }
        let offset = vertices.len() as u16;
        vertices.extend(part.vertices.iter().map(|v| {
            [
                v.p.to_array(),
                v.normal.to_array(),
                v.rgb.to_array(),
                [v.arm, v.foot, part.material as f32],
            ]
        }));
        indices.extend(part.indices.iter().map(|&i| i + offset));
    }
    if !indices.is_empty() {
        emit(&vertices, &indices);
    }
}

#[test]
fn packed_swarm_preserves_all_indexed_attributes_in_order() {
    for (level, expected) in [2, 1, 1, 1].into_iter().enumerate() {
        let mut original = parts(level).iter().flat_map(|part| {
            part.indices.iter().map(move |&i| {
                let v = &part.vertices[i as usize];
                [
                    v.p.to_array(),
                    v.normal.to_array(),
                    v.rgb.to_array(),
                    [v.arm, v.foot, part.material as f32],
                ]
            })
        });
        let mut batches = 0;
        pack(level, |v, ix| {
            assert!(v.len() <= u16::MAX as usize);
            for &i in ix {
                assert_eq!(Some(v[i as usize]), original.next());
            }
            batches += 1;
        });
        assert!(original.next().is_none());
        assert_eq!(batches, expected);
    }
}

struct Batch {
    verts: BufferId,
    indices: BufferId,
    count: i32,
}

pub(in crate::invasion) struct Swarm {
    pipeline: mq::Pipeline,
    shader: mq::ShaderId,
    lod: [Vec<Batch>; 4],
}

#[repr(C)]
struct Uniforms {
    projection: [f32; 16],
    root: [f32; 4],
    size: [f32; 4],
    rotation: [f32; 4],
    arms: [[f32; 4]; 2],
    skin: [f32; 3],
    light: [f32; 3],
    eye: [f32; 3],
    flash: f32,
    enrage: f32,
    thermal: f32,
    role: f32,
    time: f32,
}

impl Swarm {
    pub(in crate::invasion) fn new() -> Option<Self> {
        use UniformType::{Float1, Float4, Mat4};
        use mq::{VertexAttribute as A, VertexFormat::Float3};
        let uniforms = vec![
            UniformDesc::new("Projection", Mat4),
            UniformDesc::new("RootStep", Float4),
            UniformDesc::new("SizeFlash", Float4),
            UniformDesc::new("Rotation", Float4),
            UniformDesc::new("LeftArm", Float4),
            UniformDesc::new("RightArm", Float4),
            UniformDesc::new("Skin", UniformType::Float3),
            UniformDesc::new("LightDir", UniformType::Float3),
            UniformDesc::new("CamPos", UniformType::Float3),
            UniformDesc::new("HitFlash", Float1),
            UniformDesc::new("Enrage", Float1),
            UniformDesc::new("Thermal", Float1),
            UniformDesc::new("ThermalRole", Float1),
            UniformDesc::new("Time", Float1),
        ];
        // SAFETY: called on the graphics thread only during asset preparation.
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
                A::new("position", Float3),
                A::new("surface", Float3),
                A::new("pigment", Float3),
                A::new("weights", Float3),
            ],
            shader,
            mq::PipelineParams {
                depth_test: mq::Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );
        let lod = std::array::from_fn(|level| {
            let mut batches = Vec::new();
            pack(level, |vertices, indices| {
                batches.push(Batch {
                    verts: ctx.new_buffer(
                        BufferType::VertexBuffer,
                        BufferUsage::Immutable,
                        BufferSource::slice(vertices),
                    ),
                    indices: ctx.new_buffer(
                        BufferType::IndexBuffer,
                        BufferUsage::Immutable,
                        BufferSource::slice(indices),
                    ),
                    count: indices.len() as i32,
                });
            });
            batches
        });
        Some(Self {
            shader,
            pipeline,
            lod,
        })
    }

    pub(in crate::invasion) fn draw<'a>(
        &self,
        cam: &Camera3D,
        raid: &Raid,
        tex: &Texture2D,
        sunlight: Vec3,
        visible: impl Iterator<Item = (&'a MiniFrog, usize)>,
    ) {
        let view = geometry::Frustum::new(cam);
        let mut visible = visible
            .filter(|(f, _)| view.intersects((f.center(), Vec3::splat(f.height()))))
            .peekable();
        if visible.peek().is_none() {
            return;
        }
        let images = [tex.raw_miniquad_id()];
        let pass = cam
            .render_target
            .as_ref()
            .map(|rt| rt.render_pass.raw_miniquad_id());
        let projection = cam.matrix().to_cols_array();
        // SAFETY: finish the boss batch first, then use miniquad exclusively
        // until end_render_pass. No frame-local borrow escapes this function.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_pass(pass, mq::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        for (f, level) in visible {
            let pose = Hop::new(f);
            let params = Uniforms {
                projection,
                root: pose.origin.extend(pose.step).to_array(),
                size: pose.size.extend(pose.flash).to_array(),
                rotation: pose.rot.to_array(),
                arms: pose.arms.map(|q| q.to_array()),
                skin: pose.skin.to_array(),
                light: sunlight.to_array(),
                eye: cam.position.to_array(),
                flash: 0.,
                enrage: 0.,
                thermal: raid.ir_blend().clamp(0., 1.),
                role: 2.,
                time: raid.time,
            };
            ctx.apply_uniforms(mq::UniformsSource::table(&params));
            for mesh in &self.lod[level] {
                ctx.apply_bindings_from_slice(&[mesh.verts], mesh.indices, &images);
                ctx.draw(0, mesh.count, 1);
            }
        }
        ctx.end_render_pass();
    }
}

impl Drop for Swarm {
    fn drop(&mut self) {
        // SAFETY: the asset owner is scoped to the render future.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        for mesh in self.lod.iter().flatten() {
            ctx.delete_buffer(mesh.verts);
            ctx.delete_buffer(mesh.indices);
        }
        ctx.delete_pipeline(self.pipeline);
        ctx.delete_shader(self.shader);
    }
}
