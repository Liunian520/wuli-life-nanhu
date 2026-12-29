//! Off-screen equipment camera. The twelve thumbnails share a depth buffer
//! and atlas. Nothing is rebuilt when the cursor moves across a static page.
use super::*;
use crate::invasion::vfx;
use macroquad::models::{Mesh, draw_mesh};
use macroquad::texture::{RenderTargetParams, render_target_ex};
use std::cell::{Cell, OnceCell};

#[derive(Clone, Copy, PartialEq)]
enum Photo {
    Worn(Look, Option<u16>),
    Detail(Look, bool, f32),
    Inventory(usize, usize, u8),
    Shelf(usize, u8, u8, usize),
    Object(bool, u8, u8, f32),
}

#[derive(Default)]
pub(super) struct Studio {
    target: OnceCell<RenderTarget>,
    key: Cell<Option<Photo>>,
}
fn light(mesh: &mut Mesh, rot: Quat) {
    for v in &mut mesh.vertices {
        let n = rot * v.normal.truncate();
        let key = n.dot(vec3(-0.40, 0.67, 0.62));
        let rim = (1. - n.z.abs()).clamp(0., 1.).powi(3);
        let lum = 0.78 + 0.39 * key.max(0.) + 0.13 * key.min(0.);
        for (k, col) in v.color[..3].iter_mut().enumerate() {
            *col = (*col as f32 * lum + rim * [7., 12., 16.][k]) as u8;
        }
        v.uv = Vec2::ZERO;
    }
}
fn centered(mut meshes: Vec<Mesh>, rot: Quat, box2: Rect) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for v in meshes.iter_mut().flat_map(|m| &mut m.vertices) {
        v.position = rot * v.position;
        lo = lo.min(v.position);
        hi = hi.max(v.position);
    }
    let size = (hi - lo).max(Vec3::splat(0.0001));
    let scale = (box2.w / size.x).min(box2.h / size.y);
    for m in &mut meshes {
        light(m, rot);
        for v in &mut m.vertices {
            v.position = (v.position - (lo + hi) * 0.5) * scale + box2.center().extend(0.);
        }
        draw_mesh(m);
    }
}

impl Studio {
    fn image(&self, key: Photo) -> &Texture2D {
        let target = self.target.get_or_init(|| {
            let (w, h) = match key {
                Photo::Shelf(..) => (1080, 640),
                Photo::Worn(..) | Photo::Detail(..) => (1088, 616),
                Photo::Inventory(..) => (320, 750),
                Photo::Object(..) => (1000, 340),
            };
            render_target_ex(
                w,
                h,
                RenderTargetParams {
                    sample_count: 1,
                    depth: true,
                },
            )
        });
        if self.key.get() != Some(key) {
            let mut cam = Camera3D {
                position: Vec3::Z * 1000.,
                target: Vec3::ZERO,
                up: Vec3::Y,
                z_near: 0.01,
                z_far: 2000.,
                projection: Projection::Orthographics,
                fovy: target.texture.height(),
                render_target: Some(target.clone()),
                ..Default::default()
            };
            if let Photo::Worn(look, frame) = key {
                let t = frame.map_or(0., |n| n as f32 / 60.);
                let zoom = if frame.is_some() {
                    let end = crate::invasion::Raid::inspection_time(look.blade);
                    smoothstep(0., 0.24, t) * smoothstep(0., 0.26, end - t)
                } else {
                    0.
                };
                let pitch = if matches!(look.blade, 7 | 14) {
                    0.32
                } else {
                    0.225
                };
                cam.position = Vec3::ZERO;
                cam.target = vec3(0., -pitch * (1. - zoom), -1.);
                cam.projection = Projection::Perspective;
                let wide = if matches!(look.blade, 7 | 14) {
                    0.84
                } else {
                    0.926
                };
                cam.fovy = wide + (1.22 - wide) * zoom;
                cam.z_far = 4.;
            }
            push_camera_state();
            set_camera(&cam);
            clear_background(Color::new(0., 0., 0., 0.));
            match key {
                Photo::Worn(look, frame) => {
                    let mut meshes = vfx::fitting_mesh(
                        look.blade,
                        look.glove,
                        look.skin,
                        frame.map(|t| t as f32 / 60.),
                    );
                    for m in &mut meshes {
                        light(m, Quat::IDENTITY);
                        draw_mesh(m);
                    }
                }
                Photo::Inventory(section, page, skin) => {
                    for i in 0..SIZE {
                        let id = page * SIZE + i;
                        let mesh = if section == 7 && id < KNIVES.len() {
                            vfx::painted_blade(id as u8, skin)
                        } else if let Some(&gun) = STOCK[section].get(id) {
                            vfx::case_mesh(gun, false)
                        } else {
                            break;
                        };
                        let rot = Quat::from_rotation_z(0.12)
                            * Quat::from_rotation_x(0.16)
                            * Quat::from_rotation_y(-0.26);
                        centered(
                            mesh,
                            rot,
                            Rect::new(-146., 242. - 150. * i as f32, 292., 116.),
                        );
                    }
                }
                Photo::Detail(look, glove, angle) => {
                    let (mesh, rot) = if glove {
                        (
                            vfx::glove_sample(look.glove),
                            Quat::from_rotation_z(-0.24)
                                * Quat::from_rotation_x(0.43)
                                * Quat::from_rotation_y(angle),
                        )
                    } else {
                        (
                            vfx::painted_blade(look.blade, look.skin),
                            Quat::from_rotation_z(0.19)
                                * Quat::from_rotation_x(0.15)
                                * Quat::from_rotation_y(angle),
                        )
                    };
                    centered(mesh, rot, Rect::new(-460., -262., 920., 442.));
                }
                Photo::Object(knife, id, skin, angle) => {
                    let rot = Quat::from_rotation_z(0.09)
                        * Quat::from_rotation_x(0.17)
                        * Quat::from_rotation_y(angle + if knife { 0.25 } else { -0.39 });
                    let meshes = if knife {
                        vfx::painted_blade(id, skin)
                    } else {
                        vfx::case_mesh(id as usize, false)
                    };
                    centered(meshes, rot, Rect::new(-450., -139., 900., 278.));
                }
                Photo::Shelf(group, blade, skin, page) => {
                    for i in 0..12 {
                        let id = (page * 12 + i) as u8;
                        if id as usize >= count(group) {
                            break;
                        }
                        let (mesh, rot) = if group == 0 {
                            (
                                vfx::glove_sample(id),
                                Quat::from_rotation_z(-0.46) * Quat::from_rotation_x(0.29),
                            )
                        } else {
                            let (knife, tone) = if group == 1 { (blade, id) } else { (id, skin) };
                            (
                                vfx::painted_blade(knife, tone),
                                Quat::from_rotation_z(0.21) * Quat::from_rotation_x(0.12),
                            )
                        };
                        let offset = pt((i % 3) as f32 * 360. - 540., 160. - (i / 3) as f32 * 160.);
                        centered(
                            mesh,
                            rot,
                            Rect::new(offset.x + 18., offset.y + 7., 324., 146.),
                        );
                    }
                }
            }
            pop_camera_state();
            self.key.set(Some(key));
        }
        &target.texture
    }
    pub(super) fn detail(&self, l: &Layout, r: Rect, look: Look, glove: bool, angle: f32) {
        blit(self.image(Photo::Detail(look, glove, angle)), l, r, None);
    }
    pub(super) fn inventory(&self, l: &Layout, section: usize, id: usize, skin: u8) {
        let row = id % SIZE;
        let r = line_item(row);
        let src = Rect::new(0., (SIZE - 1 - row) as f32 * 150., 320., 150.);
        blit(
            self.image(Photo::Inventory(section, id / SIZE, skin)),
            l,
            Rect::new(r.x + 11., r.y + 6., 115., 54.),
            Some(src),
        );
    }
    pub(super) fn worn(&self, l: &Layout, r: Rect, look: Look, frame: Option<u16>) {
        blit(self.image(Photo::Worn(look, frame)), l, r, None);
    }
    pub(super) fn object(&self, l: &Layout, knife: bool, id: usize, skin: u8, angle: f32) {
        blit(
            self.image(Photo::Object(knife, id as u8, skin, angle)),
            l,
            Rect::new(515., 215., 494., 168.),
            None,
        );
    }
    pub(super) fn sample(&self, l: &Layout, r: Rect, group: usize, look: Look, id: usize) {
        let (blade, skin) = match group {
            1 => (look.blade, 0),
            2 => (0, look.skin),
            _ => (0, 0),
        };
        let src = Rect::new(
            (id % 3) as f32 * 360.,
            (3 - id % 12 / 3) as f32 * 160.,
            360.,
            160.,
        );
        blit(
            self.image(Photo::Shelf(group, blade, skin, id / 12)),
            l,
            r,
            Some(src),
        );
    }
}

fn smoothstep(a: f32, b: f32, t: f32) -> f32 {
    let t = ((t - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn blit(tex: &Texture2D, l: &Layout, r: Rect, source: Option<Rect>) {
    let pos = l.point(r.x, r.y);
    draw_texture_ex(
        tex,
        pos.x,
        pos.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(r.w, r.h) * l.scale),
            source,
            flip_y: true,
            ..Default::default()
        },
    );
}
