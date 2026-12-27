use super::*;
mod stream;
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::texture::{RenderTargetParams, render_target_ex};
use std::cell::{Cell, RefCell};

fn shadow_source() -> ShaderSource<'static> {
    ShaderSource::Glsl {
        vertex: "#version 100\nprecision highp float; attribute vec3 position;uniform vec3 Origin;void main(){gl_Position=vec4((position.xz+position.y*vec2(1.08,-0.64)-Origin.xy)/Origin.z,0.,1.);}",
        fragment: "#version 100\nprecision mediump float;void main(){gl_FragColor=vec4(1.);}",
    }
}

// The combined world-to-clip matrix loses much of the tiny z/w
// separation when the camera is hundreds of metres from the origin.
// Reconstruct the perspective depth row from clip.w after projection.
fn depth_row(cam: &Camera3D) -> Vec2 {
    if matches!(cam.projection, macroquad::camera::Projection::Orthographics) {
        return Vec2::ZERO;
    }
    let (near, far) = (cam.z_near, cam.z_far);
    vec2((far + near) / (far - near), -2. * near * far / (far - near))
}

fn campus_params() -> MaterialParams {
    MaterialParams {
        pipeline_params: PipelineParams {
            depth_write: true,
            depth_test: Comparison::LessOrEqual,
            ..Default::default()
        },
        uniforms: vec![
            UniformDesc::new("View", UniformType::Float4),
            UniformDesc::new("DepthRow", UniformType::Float2),
            UniformDesc::new("Player", UniformType::Float4),
            UniformDesc::new("FootL", UniformType::Float4),
            UniformDesc::new("FootR", UniformType::Float4),
            UniformDesc::new("WakeA", UniformType::Float4),
            UniformDesc::new("WakeB", UniformType::Float4),
            UniformDesc::new("WakeC", UniformType::Float4),
            UniformDesc::new("Flow", UniformType::Float4),
            UniformDesc::new("Entry", UniformType::Float4),
            UniformDesc::new("DamageA", UniformType::Float3),
            UniformDesc::new("DamageB", UniformType::Float3),
            UniformDesc::new("CampusDmg", UniformType::Float4).array(8),
            UniformDesc::new("Mood", UniformType::Float1),
            UniformDesc::new("Thermal", UniformType::Float1),
        ],
        textures: vec![
            "Grain".into(),
            "Leaves".into(),
            "Shadow".into(),
            "Dynamic".into(),
            "Reflection".into(),
            "Rear".into(),
        ],
    }
}
pub struct Light {
    material: Material,
    campus: RefCell<Option<stream::Campus>>,
    _shadow: RenderTarget,
    silhouettes: RenderTarget,
    projection: Material,
    reflection: RenderTarget,
    rear: RenderTarget,
    mirror: Material,
    _textures: [Texture2D; 2],
    actor_scene: RefCell<Scene>,
    mini_shadows: RefCell<Scene>,
    prev_thermal: Cell<f32>,
}
pub struct Seed(pub u32);
impl Seed {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2. - 1.
    }
}
// Separable smoothstep-LUT octave accumulation at full 512x512 resolution (~5x faster
// than per-pixel closure evaluation while matching the original output within ±1 LSB).
// Both procedural maps are power-of-two. Build the pyramid once, before
// the shadow bake. The grain is seamless, the leaf cutout has clamped edges.
fn filtered_map(pixels: &[u8], repeat: bool) -> Texture2D {
    use macroquad::miniquad::{MipmapFilterMode, TextureWrap};
    let texture = Texture2D::from_rgba8(512, 512, pixels);
    let id = texture.raw_miniquad_id();
    // SAFETY: loading on the render thread with no outstanding GL borrows.
    let ctx = unsafe { macroquad::window::get_internal_gl() }.quad_context;
    if repeat {
        ctx.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    }
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_min_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    texture
}

fn grain() -> Texture2D {
    let mut rng = Seed(518);
    let mut pixels = vec![255u8; 512 * 512 * 4];
    let grid: Vec<f32> = (0..512 * 512).map(|_| rng.unit()).collect();
    let mut accum = vec![0.0_f32; 512 * 512];
    let mut row0 = vec![0.0_f32; 512];
    let mut row1 = vec![0.0_f32; 512];
    let mut ease = vec![0.0_f32; 64];

    for (k, weight) in [
        (64usize, 0.4_f32),
        (32, 0.25),
        (16, 0.17),
        (8, 0.1),
        (4, 0.05),
        (2, 0.03),
    ] {
        let inv_k = 1.0 / k as f32;
        for (n, dst) in ease[..k].iter_mut().enumerate() {
            let f = n as f32 * inv_k;
            *dst = f * f * (3.0 - 2.0 * f);
        }
        let cells = 512 / k;
        for by in 0..cells {
            let y0 = by * k;
            let y1 = (y0 + k) & 511;
            let g0 = &grid[y0 * 512..y0 * 512 + 512];
            let g1 = &grid[y1 * 512..y1 * 512 + 512];
            for bx in 0..cells {
                let x0 = bx * k;
                let x1 = (x0 + k) & 511;
                let v00 = g0[x0];
                let dv0 = g0[x1] - v00;
                let v10 = g1[x0];
                let dv1 = g1[x1] - v10;
                for ox in 0..k {
                    let ex = ease[ox];
                    row0[x0 + ox] = v00 + dv0 * ex;
                    row1[x0 + ox] = v10 + dv1 * ex;
                }
            }
            for oy in 0..k {
                let ey = ease[oy];
                let dst = &mut accum[(y0 + oy) * 512..(y0 + oy) * 512 + 512];
                for x in 0..512 {
                    let r0 = row0[x];
                    dst[x] += weight * (r0 + (row1[x] - r0) * ey);
                }
            }
        }
    }
    for (i, &acc) in accum.iter().enumerate() {
        let p = i * 4;
        pixels[p] = (rng.unit() * 255.) as u8;
        pixels[p + 1] = (acc * 255.) as u8;
    }
    filtered_map(&pixels, true)
}
// Rasterise a branching twig into an alpha cutout, shared by all tree crowns.
// Uses tight rotated-ellipse AABBs, incremental dot/perp stepping, inner-circle
// fast-accept, and Chebyshev 5-angle identity (zero atan2/cos in inner loops).
fn leaves() -> Texture2D {
    let mut rng = Seed(421);
    let mut pixels = vec![0u8; 512 * 512 * 4];
    for _ in 0..58 {
        let a = rng.unit() * TAU;
        let center = pt(256., 256.) + dir(a) * rng.unit().sqrt() * 186.;
        let light = rng.unit() * 0.42 + 0.28;
        for _ in 0..75 {
            let p = center + dir(rng.unit() * TAU) * rng.unit() * 61.;
            let px = p.x as i32;
            let py = p.y as i32;
            let b = dir(rng.signed() * PI);
            let l = 4. + rng.unit() * 8.;
            let v = ((light + rng.unit() * 0.34) * 255.) as u8;
            let w_semi = l * 0.47;
            let inv_l2 = 1.0 / (l * l);
            let inv_w2 = 1.0 / (w_semi * w_semi);
            // Analytical scanline span of the rotated ellipse: zero per-pixel float math.
            let cx = b.x * b.x * inv_l2 + b.y * b.y * inv_w2;
            let inv_cx = 1.0 / cx;
            let slope = -b.x * b.y * (inv_l2 - inv_w2) * inv_cx;
            let k_y = inv_l2 * inv_w2 * inv_cx;
            let ey = (1.0 / k_y).sqrt().ceil() as i32;
            let y0 = (-ey).max(-py);
            let y1 = ey.min(511 - py);
            for y in y0..=y1 {
                let dy = y as f32;
                let rem = 1.0 - dy * dy * k_y;
                if rem <= 0.0 {
                    continue;
                }
                let center_x = dy * slope;
                let hw = (rem * inv_cx).sqrt();
                let x0 = ((center_x - hw).ceil() as i32).max(-px);
                let x1 = ((center_x + hw).floor() as i32).min(511 - px);
                if x0 > x1 {
                    continue;
                }
                let row = ((py + y) * 512) as usize;
                for x in x0..=x1 {
                    let i = (row + (px + x) as usize) * 4;
                    pixels[i] = v;
                    pixels[i + 3] = 255;
                }
            }
        }
    }
    // The unused green and blue channels store blossom coverage and
    // highlights. Plum branches share the normal leaf sampler and shadow pass.
    for _ in 0..42 {
        let a = rng.unit() * TAU;
        let center = Vec2::splat(256.) + dir(a) * rng.unit().sqrt() * 193.;
        for _ in 0..25 {
            let p = center + dir(rng.unit() * TAU) * rng.unit().sqrt() * 43.;
            let px = p.x as i32;
            let py = p.y as i32;
            let r = 4. + rng.unit() * 5.;
            let inv_r = 1.0 / r;
            let r2 = r * r;
            let r_core2 = (r * 0.68) * (r * 0.68);
            let r_in2 = (r * 0.29) * (r * 0.29);
            let l = (135. + rng.unit() * 120.) as u8;
            let rot = rng.unit() * TAU;
            let (s_rot, c_rot) = rot.sin_cos();
            let bound = r.ceil() as i32;
            let y0 = (-bound).max(-py);
            let y1 = bound.min(511 - py);
            let x0 = (-bound).max(-px);
            let x1 = bound.min(511 - px);
            for y in y0..=y1 {
                let dy = y as f32;
                let dy2 = dy * dy;
                let row = ((py + y) * 512) as usize;
                for x in x0..=x1 {
                    let dx = x as f32;
                    let d2 = dx * dx + dy2;
                    if d2 > r2 {
                        continue;
                    }
                    if d2 > r_core2 {
                        let dist = d2.sqrt();
                        let v = dist * inv_r;
                        let c = dx / dist;
                        let s = dy / dist;
                        let c2 = c * c - s * s;
                        let s2 = 2.0 * s * c;
                        let c4 = c2 * c2 - s2 * s2;
                        let s4 = 2.0 * s2 * c2;
                        let c5 = c4 * c - s4 * s;
                        let s5 = s4 * c + c4 * s;
                        let cos5 = c5 * c_rot - s5 * s_rot;
                        if v > 0.84 + 0.16 * cos5 {
                            continue;
                        }
                    }
                    let i = (row + (px + x) as usize) * 4;
                    pixels[i + 1] = 255;
                    pixels[i + 2] = if d2 < r_in2 { 54 } else { l };
                }
            }
        }
    }
    filtered_map(&pixels, false)
}
impl Light {
    pub fn bake(scene: &Scene) -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("campus.vert"),
                fragment: include_str!("campus.frag"),
            },
            campus_params(),
        )
        .unwrap();
        let textures = [grain(), leaves()];
        material.set_texture("Grain", textures[0].clone());
        material.set_texture("Leaves", textures[1].clone());
        let target = render_target_ex(
            2048,
            2048,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        set_camera(&Camera3D {
            render_target: Some(target.clone()),
            ..Default::default()
        });
        clear_background(BLACK);
        gl_use_material(&material);
        material.set_uniform("View", vec4(0., 0., 0., -1.));
        material.set_uniform("DamageA", Vec3::ZERO);
        material.set_uniform("DamageB", Vec3::ZERO);
        material.set_uniform_array("CampusDmg", &[Vec4::ZERO; 8]);
        material.set_uniform("Mood", 0.0_f32);
        material.set_uniform("Thermal", 0.0_f32);
        // Macroquad retains its largest queued batch, including staging
        // buffers. Reuse a small batch throughout the one-time shadow bake.
        // Each flush resumes the same target without clearing its depth.
        for batch in scene.parts.chunks(64) {
            for mesh in batch {
                draw_mesh(mesh);
            }
            // SAFETY: render thread only, after the last draw borrow ended.
            unsafe { macroquad::window::get_internal_gl() }.flush();
        }
        set_default_camera();
        gl_use_default_material();
        // Compare packed heights first. The shader interpolates visibility.
        target.texture.set_filter(FilterMode::Nearest);
        material.set_texture("Shadow", target.texture.clone());
        let silhouettes = render_target(1024, 1024);
        material.set_texture("Dynamic", silhouettes.texture.clone());
        let reflection = render_target_ex(
            640,
            360,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        let mirror = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("campus.vert"),
                fragment: include_str!("reflection.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("View", UniformType::Float4),
                    UniformDesc::new("DepthRow", UniformType::Float2),
                    UniformDesc::new("RearPass", UniformType::Float1),
                    UniformDesc::new("DamageA", UniformType::Float3),
                    UniformDesc::new("DamageB", UniformType::Float3),
                    UniformDesc::new("CampusDmg", UniformType::Float4).array(8),
                    UniformDesc::new("Mood", UniformType::Float1),
                ],
                textures: vec!["Leaves".into()],
            },
        )
        .unwrap();
        mirror.set_texture("Leaves", textures[1].clone());
        mirror.set_uniform_array("CampusDmg", &[Vec4::ZERO; 8]);
        material.set_texture("Reflection", reflection.texture.clone());
        let rear = render_target_ex(
            384,
            144,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        material.set_texture("Rear", rear.texture.clone());
        let projection = load_material(
            shadow_source(),
            MaterialParams {
                uniforms: vec![UniformDesc::new("Origin", UniformType::Float3)],
                ..Default::default()
            },
        )
        .unwrap();
        let campus = RefCell::new(stream::Campus::new(
            scene,
            [
                textures[0].raw_miniquad_id(),
                textures[1].raw_miniquad_id(),
                target.texture.raw_miniquad_id(),
                silhouettes.texture.raw_miniquad_id(),
                reflection.texture.raw_miniquad_id(),
                rear.texture.raw_miniquad_id(),
            ],
        ));
        Self {
            campus,
            material,
            silhouettes,
            reflection,
            rear,
            mirror,
            projection,
            _shadow: target,
            _textures: textures,
            actor_scene: RefCell::new(Scene::render_only()),
            mini_shadows: RefCell::new(Scene::render_only()),
            prev_thermal: Cell::new(0.0),
        }
    }
    pub fn render(&self, cam: &Camera3D, g: &Game, scene: &Scene) {
        let mut moving = self.actor_scene.borrow_mut();
        let origin = cam.target.xz();
        let thermal = if g.firearms_mode() {
            g.raid.ir_blend()
        } else {
            0.0
        };
        let full_thermal = thermal > 0.98;
        // Bird's-eye mode has no actors. Omit the empty off-screen pass and
        // tell the scene shader not to sample the previous ground-level frame.
        let dynamic_shadows = !g.bird && !g.lite;
        // Only submit a second view near the water, and skip in pure FLIR thermal mode.
        let wakes = if g.bird || g.lite || full_thermal {
            None
        } else {
            g.wildlife.water_view(origin, g.time)
        };
        let rear_view =
            !g.lite && !full_thermal && g.eye_view() && g.view_vehicle() == Some(VehicleKind::Bike);
        moving.reset_render(g.time);
        if wakes.is_none() && !rear_view {
            moving.actor_view = Some(geometry::ActorView {
                main: geometry::Frustum::new(cam),
                shadow: dynamic_shadows.then_some(origin),
            });
        }
        actors_into(&mut moving, g, cam);
        let mut streamed = false;
        if dynamic_shadows {
            set_camera(&Camera2D {
                render_target: Some(self.silhouettes.clone()),
                ..Default::default()
            });
            clear_background(BLACK);
            gl_use_material(&self.projection);
            // Keep the shadow texel grid stationary during camera movement.
            // Player.xy remains continuous for wakes and contact shading.
            let radius = if g.wildlife.watching { 3. } else { 26. };
            let texel = 2. * radius / 1024.;
            let projection_origin =
                ((origin / texel + Vec2::splat(0.5)).floor() * texel).extend(radius);
            self.projection.set_uniform("Origin", projection_origin);
            streamed =
                self.campus.borrow_mut().as_mut().is_some_and(|campus| {
                    campus.shadow(&moving, &self.silhouettes, projection_origin)
                });
            if !streamed {
                moving.draw();
            }
            // The textured minions are drawn later, outside the actor pass.
            // Add inexpensive airborne proxies only to the shadow map.
            if g.mode == PlayMode::Invasion {
                let mut proxies = self.mini_shadows.borrow_mut();
                proxies.reset_render(g.time);
                for mf in g.raid.mini_frogs() {
                    if mf.pos.distance_squared(origin) < 34. * 34. {
                        mf.shadow(&mut proxies);
                    }
                }
                proxies.draw();
            }
        }
        if wakes.is_some() {
            let flip = |v: Vec3| vec3(v.x, 0.048 - v.y, v.z);
            let reflected = Camera3D {
                position: flip(cam.position),
                target: flip(cam.target),
                up: Vec3::Y,
                fovy: cam.fovy,
                aspect: Some(screen_width() / screen_height()),
                z_near: cam.z_near,
                z_far: 150.,
                render_target: Some(self.reflection.clone()),
                ..Default::default()
            };
            set_camera(&reflected);
            clear_background(c(0xb3c2ce));
            gl_use_material(&self.mirror);
            self.mirror.set_uniform("DepthRow", depth_row(&reflected));
            self.mirror.set_uniform("RearPass", 0.0_f32);
            self.mirror
                .set_uniform("View", reflected.position.extend(g.time));
            self.mirror.set_uniform("DamageA", Vec3::ZERO);
            self.mirror.set_uniform("DamageB", Vec3::ZERO);
            self.mirror.set_uniform("Mood", g.atmosphere as f32);
            scene.visible(&reflected);
            moving.draw();
        }
        // Both convex mirrors share a wide rear view, cropped per side.
        if rear_view {
            let position = xyz(
                g.p - dir(g.face) * 0.9,
                g.h + 1.27 + g.suspension.road_lift + g.suspension.lift,
            );
            let behind = Camera3D {
                position,
                target: position + xyz(-dir(g.face), -0.085),
                up: Vec3::Y,
                fovy: 0.83,
                aspect: Some(384. / 144.),
                z_near: 0.12,
                z_far: 115.,
                render_target: Some(self.rear.clone()),
                ..Default::default()
            };
            set_camera(&behind);
            clear_background(c(0xb5d8f3));
            gl_use_material(&self.mirror);
            self.mirror.set_uniform("DepthRow", depth_row(&behind));
            self.mirror.set_uniform("RearPass", 1.0_f32);
            self.mirror.set_uniform("View", position.extend(g.time));
            self.mirror.set_uniform("DamageA", Vec3::ZERO);
            self.mirror.set_uniform("DamageB", Vec3::ZERO);
            self.mirror.set_uniform("Mood", g.atmosphere as f32);
            scene.visible(&behind);
            moving.draw();
        }
        set_camera(cam);
        gl_use_material(&self.material);
        for (name, pos) in ["WakeA", "WakeB", "WakeC"]
            .into_iter()
            .zip(wakes.unwrap_or_default())
        {
            self.material.set_uniform(name, pos);
        }
        let flow = vec4(
            g.velocity.x,
            g.velocity.y,
            g.motion.water,
            if g.driving {
                1.05
            } else if g.bike {
                0.39
            } else {
                0.23
            },
        );
        self.material.set_uniform("Flow", flow);
        self.material.set_uniform("Entry", g.motion.fx.ring());
        self.material
            .set_uniform("View", cam.position.extend(g.time));
        // Only the static campus may be deformed. Uniform changes start a new draw batch.
        let damage = g.raid.damage_state();
        let campus_dmg = g.raid.campus_damage_zones();
        let boxue_hit = g.firearms_mode() && damage != [Vec3::ZERO; 2];
        let landmark_hit = g.firearms_mode() && campus_dmg.iter().any(|v| v.w > 0.);
        if boxue_hit {
            self.material.set_uniform("DamageA", damage[0]);
            self.material.set_uniform("DamageB", damage[1]);
        }
        if landmark_hit {
            self.material.set_uniform_array("CampusDmg", &campus_dmg);
        }
        if (thermal - self.prev_thermal.get()).abs() > 1e-4 {
            self.material.set_uniform("Thermal", thermal);
            self.prev_thermal.set(thermal);
        }
        self.material.set_uniform("Mood", g.atmosphere as f32);
        let [left, right] = models::gait::Gait::contacts(g);
        self.material.set_uniform("FootL", left);
        self.material.set_uniform("FootR", right);
        let player = vec4(
            origin.x,
            origin.y,
            if dynamic_shadows { 1. } else { 0. },
            if g.lite && g.eye_view() && g.view_vehicle() == Some(VehicleKind::Bike) {
                -2.
            } else if g.wildlife.watching || g.bird {
                -1.
            } else if g.driving {
                1.18
            } else {
                0.29
            },
        );
        self.material.set_uniform("DepthRow", depth_row(cam));
        self.material.set_uniform("Player", player);
        let actors_drawn = if let Some(campus) = self.campus.borrow_mut().as_mut() {
            use macroquad::camera::Camera;
            let lighting = stream::Lighting {
                projection: cam.matrix().to_cols_array(),
                model: Mat4::IDENTITY.to_cols_array(),
                view: cam.position.extend(g.time).to_array(),
                depth_row: depth_row(cam).to_array(),
                player: player.to_array(),
                feet: [left.to_array(), right.to_array()],
                wakes: wakes.unwrap_or_default().map(|v| v.to_array()),
                flow: flow.to_array(),
                entry: g.motion.fx.ring().to_array(),
                damage: if boxue_hit {
                    damage.map(|v| v.to_array())
                } else {
                    [[0.; 3]; 2]
                },
                campus: if landmark_hit {
                    campus_dmg.map(|v| v.to_array())
                } else {
                    [[0.; 4]; 8]
                },
                mood: g.atmosphere as f32,
                thermal: self.prev_thermal.get(),
            };
            campus.draw(scene, cam, lighting, streamed.then_some(&moving))
        } else {
            scene.visible(cam);
            false
        };
        if boxue_hit {
            self.material.set_uniform("DamageA", Vec3::ZERO);
            self.material.set_uniform("DamageB", Vec3::ZERO);
        }
        if landmark_hit {
            self.material
                .set_uniform_array("CampusDmg", &[Vec4::ZERO; 8]);
        }
        if !actors_drawn {
            moving.draw();
        }
        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perspective_depth_is_independent_of_map_translation() {
        for near in [0.04, 0.155, 0.45, 80.] {
            let cam = Camera3D {
                position: vec3(423., 1., 711.),
                z_near: near,
                z_far: 1080.,
                ..Default::default()
            };
            let row = depth_row(&cam);
            let depth = |w: f32| (w * row.x + row.y) / w;
            assert!((depth(near) + 1.).abs() < 1e-5);
            assert!((depth(cam.z_far) - 1.).abs() < 1e-5);
            assert!(depth(near) < depth(104.) && depth(104.) < depth(cam.z_far));
        }
        let ortho = Camera3D {
            projection: macroquad::camera::Projection::Orthographics,
            ..Default::default()
        };
        assert_eq!(depth_row(&ortho), Vec2::ZERO);
    }
}
