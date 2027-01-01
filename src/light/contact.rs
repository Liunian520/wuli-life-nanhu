//! Bake ground contact into the spare blue channel of the height atlas.
//! Runs only on shadow rebuilds. No extra surface sampler or per-frame pass.
use super::*;
use macroquad::miniquad::{BlendFactor, BlendState, Equation};

pub(super) fn material() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 normal;
uniform vec2 Slope;
varying vec2 local;
varying vec4 patchData;
void main(){
    patchData=normal;
    local=(texcoord*2.-1.)*(normal.xy+normal.z);
    gl_Position=vec4((position.xz+position.y*Slope)/800.,0.,1.);
}"#,
            fragment: r#"#version 100
precision highp float;
varying vec2 local;
varying vec4 patchData;
void main(){
    // Rounded footprint in the obstacle's own axes. Fall off both outside
    // and deep inside a large foundation to keep interior floors clean.
    vec2 d=abs(local)-patchData.xy;
    float gap=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.);
    float ao=smoothstep(-1.3,-.25,gap)*(1.-smoothstep(0.,patchData.z,gap));
    gl_FragColor=vec4(0.,0.,ao*patchData.w,0.);
}"#,
        },
        MaterialParams {
            textures: Vec::new(),
            uniforms: vec![UniformDesc::new("Slope", UniformType::Float2)],
            pipeline_params: PipelineParams {
                depth_write: false,
                depth_test: Comparison::Always,
                // Add zero to packed RG roof heights, even with overlapping contacts.
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::One,
                )),
                ..Default::default()
            },
        },
    )
    .unwrap()
}

fn stamp(batch: &mut Scene, center: Vec3, axis: Vec2, radius: Vec2, width: f32, weight: f32) {
    let u = xyz(axis * (radius.x + width), 0.);
    let v = xyz(axis.perp() * (radius.y + width), 0.);
    // emit_quad supplies a unit square UV. The unused normal carries the
    // two half-extents, soft-edge width and opacity for the atlas shader.
    batch.emit_quad(
        [
            center - u - v,
            center + u - v,
            center + u + v,
            center - u + v,
        ],
        WHITE,
        weight,
        [radius.extend(width); 4],
    );
}

fn foundation(s: traversal::Solid, ground: f32) -> bool {
    // Only solid geometry meeting the ground. Route blockers, awnings,
    // upper-floor rooms, decorative trim and large flat plazas are excluded.
    s.top - ground > 0.35
        && s.base - ground < 0.16
        && s.top - s.base > 0.34
        && s.radius.min_element() > 0.045
        && s.radius.max_element() < 55.
}

pub(super) fn bake(scene: &Scene, mat: &Material, slope: Vec2) {
    let mut stamps = Scene::render_only();
    for &(p, radius) in &scene.trees {
        // A wider, weaker canopy term joins the trunk's tight contact.
        let y = traversal::surface_height(p, 99.);
        stamp(
            &mut stamps,
            xyz(p, y),
            Vec2::X,
            Vec2::ZERO,
            (radius * 0.81).clamp(1.4, 3.6),
            0.68,
        );
    }
    for &s in scene.solids.as_deref().unwrap_or_default() {
        // Avoid terrain queries for the upper storeys of the campus.
        if s.base > 12. || s.top < 0.35 {
            continue;
        }
        let y = traversal::surface_height(s.p, 99.);
        if foundation(s, y) {
            let weight = ((s.top - y) * 0.31).clamp(0.32, 0.85);
            stamp(&mut stamps, xyz(s.p, y), s.axis, s.radius, 1.18, weight);
        }
    }
    gl_use_material(mat);
    mat.set_uniform("Slope", slope);
    for m in &stamps.parts {
        draw_mesh(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raised_walkways_and_thin_tiles_cast_no_ground_contact() {
        let post = traversal::Solid::new(pt(4., 9.), 0.39, pt(0.48, 0.55), 2., 6.);
        assert!(foundation(post, 2.));
        assert!(!foundation(post, 0.));
        assert!(!foundation(traversal::Solid { top: 2.04, ..post }, 2.));
        assert!(!foundation(post, 7.));
    }

    #[test]
    fn rotated_stamp_respects_the_local_solid_axes_and_height() {
        let mut batch = Scene::render_only();
        let center = vec3(16., 3., -82.);
        let axis = Vec2::from_angle(0.6);
        stamp(&mut batch, center, axis, pt(2., 0.5), 1., 0.6);
        let verts = &batch.parts[0].vertices;
        assert_eq!(verts.len(), 4);
        for v in verts {
            let d = (v.position - center).xz();
            assert!((d.dot(axis).abs() - 3.).abs() < 0.0001);
            assert!((d.dot(axis.perp()).abs() - 1.5).abs() < 0.0001);
            assert_eq!(v.position.y, center.y);
            assert_eq!(v.normal, vec4(2., 0.5, 1., 0.6));
        }
    }
}
