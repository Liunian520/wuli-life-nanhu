//! Camera-local working set, world-anchored trajectories. Two bounded
//! meshes share the static roof map with wet ground and lake shading.
use super::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};

const NEAR: usize = 840;
const FAR: usize = 1580;

const VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Projection;
uniform vec4 View;
uniform float Strength;
varying vec3 world;
varying vec3 stroke;
void main(){
    vec4 seed=color0/255.;
    float farLayer=seed.r;
    float radius=mix(7.,21.,farLayer);
    vec3 span=vec3(2.*radius,mix(11.,22.,farLayer),2.*radius);
    float speed=8.2+seed.g*4.8;
    vec3 velocity=vec3(.78+.31*seed.b,-speed,.36);
    // Wrapping is outside the visible sphere; camera rotation does not
    // drag the drops along the screen or reset their falling phase.
    vec3 delta=mod(position*span+velocity*View.w-View.xyz+span*.5,span)-span*.5;
    float d=length(delta);
    vec3 side=cross(velocity,delta);
    side*=inversesqrt(max(dot(side,side),.00001));
    float width=.0027+d*.00095;
    vec3 tail=velocity*(.009+.007*seed.b);
    world=View.xyz+delta+side*texcoord.x*width+tail*texcoord.y;
    float fade=smoothstep(.65,1.85,d)*(1.-smoothstep(.69*radius,radius,d));
    fade*=1.-smoothstep(.36,.49,abs(delta.y)/span.y);
    float density=(.212+seed.a*.25)*mix(1.,.68,farLayer);
    stroke=vec3(texcoord,fade*density*Strength);
    gl_Position=Projection*vec4(world,1.);
}
"#;

const FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
varying vec3 world;
varying vec3 stroke;
void main(){
    float cover=dot(texture2D(Texture,world.xz/1600.+.5).rg,vec2(100.,100./255.));
    if(world.y < cover || stroke.z<.004) discard;
    float core=1.-smoothstep(.05,1.,abs(stroke.x));
    float a=stroke.z*core*(1.-stroke.y*stroke.y)*(.8+.2*stroke.y);
    gl_FragColor=vec4(.81,.91,.99,a);
}
"#;

fn drops(seed: &mut Seed, far: bool, count: usize) -> (Vec<Vertex>, Vec<u16>) {
    let mut verts = Vec::with_capacity(count * 4);
    let mut indices = Vec::with_capacity(count * 6);
    for _ in 0..count {
        let p = vec3(seed.unit(), seed.unit(), seed.unit());
        let data = Color::new(
            if far { 1. } else { 0. },
            seed.unit(),
            seed.unit(),
            seed.unit(),
        );
        let i = verts.len() as u16;
        for uv in [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)] {
            verts.push(Vertex::new2(p, uv, data));
        }
        indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    (verts, indices)
}

pub(super) struct Rain {
    material: Material,
    near: Mesh,
    far: Mesh,
}

impl Rain {
    pub(super) fn new(roof: &Texture2D) -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERT,
                fragment: FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: false,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("View", UniformType::Float4),
                    UniformDesc::new("Strength", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        let mut seed = Seed(0x71ca1b3d);
        let mut layer = |far, count| {
            let (vertices, indices) = drops(&mut seed, far, count);
            Mesh {
                vertices,
                indices,
                texture: Some(roof.clone()),
            }
        };
        Self {
            material,
            near: layer(false, NEAR),
            far: layer(true, FAR),
        }
    }

    pub(super) fn draw(&self, cam: &Camera3D, g: &Game, thermal: f32) {
        let strength = (g.weather_level() - 1.) * (1. - thermal) * if g.calm { 0.48 } else { 1. };
        self.material
            .set_uniform("View", cam.position.extend(g.time));
        self.material.set_uniform("Strength", strength);
        gl_use_material(&self.material);
        if !g.lite && !g.calm {
            draw_mesh(&self.far);
        }
        draw_mesh(&self.near);
        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rain_streaks_share_one_position_and_fit_the_draw_budget() {
        let mut seed = Seed(84);
        let (v, i) = drops(&mut seed, true, FAR);
        assert!(v.len() + NEAR * 4 < 10000 && i.len() + NEAR * 6 < 15000);
        assert!(i.iter().all(|&j| (j as usize) < v.len()));
        let (quads, remainder) = v.as_chunks::<4>();
        assert!(remainder.is_empty());
        for quad in quads {
            assert!(
                quad.iter()
                    .all(|x| x.position == quad[0].position && x.color == quad[0].color)
            );
        }
    }
}
