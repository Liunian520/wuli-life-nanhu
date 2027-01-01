//! GPU working set for static campus quads. Preserve mesh order and the
//! exact frustum tests, including large faces that span multiple map tiles.
use super::*;
use macroquad::{miniquad as mq, window::get_internal_gl};
use std::ops::Range;

const PAGE_VERTS: usize = 16_384;
// The current map needs ~101 MiB at its widest. The benchmark can force
// evictions and a mixed cached/streamed frame without changing the scene.
const BUDGET: usize =
    if cfg!(feature = "frame-benchmark") && option_env!("NANHU_BENCH_SMALL_CACHE").is_some() {
        64 * 1024 * 1024
    } else {
        128 * 1024 * 1024
    };

// Packed float arrays match the GLSL layout in campus_params, including vec3.
#[repr(C)]
pub(super) struct Lighting {
    pub projection: [f32; 16],
    pub model: [f32; 16],
    pub view: [f32; 4],
    pub depth_row: [f32; 2],
    pub player: [f32; 4],
    pub feet: [[f32; 4]; 2],
    pub wakes: [[f32; 4]; 3],
    pub flow: [f32; 4],
    pub entry: [f32; 4],
    pub damage: [[f32; 3]; 2],
    pub campus: [[f32; 4]; 8],
    pub mood: f32,
    pub weather: f32,
    pub sun: [f32; 4],
    pub thermal: f32,
    pub car_contact: [f32; 4],
}

struct Page {
    parts: Range<usize>,
    bytes: usize,
    buffer: Option<mq::BufferId>,
    last_seen: u64,
}

fn pages(scene: &Scene) -> Vec<Page> {
    let mut pages = Vec::new();
    let mut start = 0;
    while start < scene.parts.len() {
        let mut end = start;
        let mut size = 0;
        for m in &scene.parts[start..] {
            if size + m.vertices.len() > PAGE_VERTS {
                break;
            }
            size += m.vertices.len();
            end += 1;
        }
        assert!(end > start);
        pages.push(Page {
            parts: start..end,
            bytes: size * size_of::<Vertex>(),
            buffer: None,
            last_seen: 0,
        });
        start = end;
    }
    pages
}

// Pin before eviction. Draw everything starting at the first over-budget
// page with the original renderer, preserving depth ties across the split.
fn pin_visible(pages: &mut [Page], visible: &[bool], clock: u64, mut budget: usize) -> usize {
    for page in pages {
        if !visible[page.parts.clone()].contains(&true) {
            continue;
        }
        if page.bytes > budget {
            return page.parts.start;
        }
        budget -= page.bytes;
        page.last_seen = clock;
    }
    visible.len()
}

// Scene::emit_quad builds contiguous untextured quad meshes. Each dynamic
// mesh is uploaded once for both the shadow and the main view, with the
// same immutable index buffer as the map. Bound high-water memory at 32 MiB.
const ACTOR_VERTS: usize = geometry::MESH_VERTICES;
struct Actors {
    buffers: Vec<mq::BufferId>,
    shader: mq::ShaderId,
    pipeline: mq::Pipeline,
}

impl Actors {
    fn new(ctx: &mut dyn mq::RenderingBackend) -> Option<Self> {
        let shader = ctx
            .new_shader(
                shadow_source(),
                mq::ShaderMeta {
                    uniforms: mq::UniformBlockLayout {
                        uniforms: vec![
                            UniformDesc::new("Origin", UniformType::Float3),
                            UniformDesc::new("Slope", UniformType::Float2),
                        ],
                    },
                    images: vec![],
                },
            )
            .ok()?;
        let pipeline = ctx.new_pipeline(
            &[mq::BufferLayout {
                stride: size_of::<Vertex>() as i32,
                ..Default::default()
            }],
            &[mq::VertexAttribute::new(
                "position",
                mq::VertexFormat::Float3,
            )],
            shader,
            PipelineParams::default(),
        );
        Some(Self {
            buffers: Vec::new(),
            shader,
            pipeline,
        })
    }

    fn fits(moving: &Scene) -> bool {
        moving.parts.len() <= 256
            && moving.parts.iter().all(|part| {
                part.texture.is_none()
                    && part.vertices.len() <= ACTOR_VERTS
                    && part.vertices.len().is_multiple_of(4)
                    && part.indices.len() == part.vertices.len() / 4 * 6
            })
    }

    fn draw(
        &self,
        ctx: &mut dyn mq::RenderingBackend,
        moving: &Scene,
        index: mq::BufferId,
        images: &[mq::TextureId],
    ) {
        for (&buffer, part) in self.buffers.iter().zip(&moving.parts) {
            ctx.apply_bindings_from_slice(&[buffer], index, images);
            ctx.draw(0, part.indices.len() as i32, 1);
        }
    }
}

pub(super) struct Campus {
    actors: Option<Actors>,
    pages: Vec<Page>,
    bytes: usize,
    clock: u64,
    scratch: Vec<Vertex>,
    visible: Vec<bool>,
    images: [mq::TextureId; 6],
    pipeline: mq::Pipeline,
    shader: mq::ShaderId,
    index: mq::BufferId,
}

impl Campus {
    pub(super) fn new(scene: &Scene, images: [mq::TextureId; 6]) -> Option<Self> {
        #[cfg(feature = "frame-benchmark")]
        if option_env!("NANHU_BENCH_REFERENCE").is_some() {
            return None;
        }
        use mq::{UniformType::Mat4, VertexAttribute as A, VertexFormat::*};
        let params = campus_params();
        let mut uniforms = vec![
            UniformDesc::new("Projection", Mat4),
            UniformDesc::new("Model", Mat4),
        ];
        uniforms.extend(params.uniforms);
        // SAFETY: constructed once on the render thread, no other context borrow.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: include_str!("../campus.vert"),
                    fragment: &fragment(include_str!("../campus.frag")),
                },
                mq::ShaderMeta {
                    uniforms: mq::UniformBlockLayout { uniforms },
                    images: params.textures,
                },
            )
            .ok()?;
        let pipeline = ctx.new_pipeline(
            &[mq::BufferLayout::default()],
            &[
                A::new("position", Float3),
                A::new("texcoord", Float2),
                A::new("color0", Byte4),
                A::new("normal", Float4),
            ],
            shader,
            params.pipeline_params,
        );
        let indices: Vec<u16> = (0..PAGE_VERTS as u16)
            .step_by(4)
            .flat_map(|i| [i, i + 1, i + 2, i, i + 2, i + 3])
            .collect();
        let index = ctx.new_buffer(
            mq::BufferType::IndexBuffer,
            mq::BufferUsage::Immutable,
            mq::BufferSource::slice(&indices),
        );
        let pages = pages(scene);
        #[cfg(feature = "frame-benchmark")]
        macroquad::logging::info!(
            "campus parts={} pages={} bytes={}",
            scene.parts.len(),
            pages.len(),
            pages.iter().map(|p| p.bytes).sum::<usize>()
        );
        Some(Self {
            actors: Actors::new(ctx),
            pages,
            bytes: 0,
            clock: 0,
            scratch: Vec::with_capacity(PAGE_VERTS),
            visible: vec![false; scene.parts.len()],
            images,
            pipeline,
            shader,
            index,
        })
    }

    fn prepare(&mut self, ctx: &mut dyn mq::RenderingBackend, scene: &Scene) -> usize {
        let split = pin_visible(&mut self.pages, &self.visible, self.clock, BUDGET);
        let need: usize = self
            .pages
            .iter()
            .filter(|p| p.last_seen == self.clock && p.buffer.is_none())
            .map(|p| p.bytes)
            .sum();
        if self.bytes + need > BUDGET {
            let mut old: Vec<_> = self
                .pages
                .iter_mut()
                .filter(|p| p.last_seen != self.clock && p.buffer.is_some())
                .collect();
            old.sort_unstable_by_key(|p| p.last_seen);
            for p in old {
                ctx.delete_buffer(p.buffer.take().unwrap());
                self.bytes -= p.bytes;
                if self.bytes + need <= BUDGET {
                    break;
                }
            }
        }
        for p in &mut self.pages {
            if p.last_seen != self.clock || p.buffer.is_some() {
                continue;
            }
            self.scratch.clear();
            for mesh in &scene.parts[p.parts.clone()] {
                self.scratch.extend_from_slice(&mesh.vertices);
            }
            p.buffer = Some(ctx.new_buffer(
                mq::BufferType::VertexBuffer,
                mq::BufferUsage::Immutable,
                mq::BufferSource::slice(&self.scratch),
            ));
            self.bytes += p.bytes;
        }
        split
    }

    pub(super) fn shadow(
        &mut self,
        moving: &Scene,
        target: &RenderTarget,
        origin: Vec3,
        slope: Vec2,
    ) -> bool {
        let Some(actors) = self.actors.as_mut().filter(|_| Actors::fits(moving)) else {
            return false;
        };
        let pass = target.render_pass.raw_miniquad_id();
        // SAFETY: render thread, after set_camera and clear_background.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        while actors.buffers.len() < moving.parts.len() {
            actors.buffers.push(ctx.new_buffer(
                mq::BufferType::VertexBuffer,
                mq::BufferUsage::Stream,
                mq::BufferSource::empty::<Vertex>(ACTOR_VERTS),
            ));
        }
        for (&buffer, part) in actors.buffers.iter().zip(&moving.parts) {
            ctx.buffer_update(buffer, mq::BufferSource::slice(&part.vertices));
        }
        ctx.begin_pass(Some(pass), mq::PassAction::Nothing);
        ctx.apply_pipeline(&actors.pipeline);
        ctx.apply_uniforms(mq::UniformsSource::table(&[
            origin.x, origin.y, origin.z, slope.x, slope.y,
        ]));
        actors.draw(ctx, moving, self.index, &[]);
        ctx.end_render_pass();
        true
    }

    pub(super) fn draw(
        &mut self,
        scene: &Scene,
        cam: &Camera3D,
        mut lighting: Lighting,
        moving: Option<&Scene>,
    ) -> bool {
        self.clock += 1;
        let view = geometry::Frustum::new(cam);
        for (visible, bounds) in self.visible.iter_mut().zip(&scene.bounds) {
            *visible = view.intersects(*bounds);
        }
        let pass = cam
            .render_target
            .as_ref()
            .map(|rt| rt.render_pass.raw_miniquad_id());
        // SAFETY: flush queued sky/shadow passes before using miniquad.
        // No macroquad drawing or texture lookups until the borrowed pass ends.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        let split = self.prepare(ctx, scene);
        #[cfg(feature = "frame-benchmark")]
        if self.clock == 1 || self.clock.is_multiple_of(72) {
            macroquad::logging::info!(
                "NANHU_MAP frame={} bytes={} pages={} fallback={}",
                self.clock,
                self.bytes,
                self.pages.iter().filter(|p| p.buffer.is_some()).count(),
                scene.parts.len() - split
            );
        }
        ctx.begin_pass(pass, mq::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_uniforms(mq::UniformsSource::table(&lighting));
        for page in &self.pages {
            if page.last_seen != self.clock {
                continue;
            }
            ctx.apply_bindings_from_slice(&[page.buffer.unwrap()], self.index, &self.images);
            let mut offset = 0;
            let mut count = 0;
            for i in page.parts.clone() {
                let n = scene.parts[i].indices.len() as i32;
                if self.visible[i] {
                    count += n;
                } else {
                    if count != 0 {
                        ctx.draw(offset, count, 1);
                    }
                    offset += count + n;
                    count = 0;
                }
            }
            if count != 0 {
                ctx.draw(offset, count, 1);
            }
        }
        // A streamed map tail has to come before actors, so in that case
        // let macroquad queue both. Otherwise reuse this frame's shadow upload.
        let mut actors_drawn = false;
        if split == scene.parts.len()
            && let Some(moving) = moving
            && let Some(actors) = self.actors.as_ref()
        {
            lighting.damage = [[0.; 3]; 2];
            lighting.campus = [[0.; 4]; 8];
            ctx.apply_uniforms(mq::UniformsSource::table(&lighting));
            actors.draw(ctx, moving, self.index, &self.images);
            actors_drawn = true;
        }
        ctx.end_render_pass();
        // Keep the fallback from retaining a second map-sized staging area.
        let mut queued = 0;
        for i in split..scene.parts.len() {
            if self.visible[i] {
                draw_mesh(&scene.parts[i]);
                queued += 1;
                if queued == 64 {
                    // SAFETY: render thread only, after the direct pass has ended.
                    unsafe { get_internal_gl() }.flush();
                    queued = 0;
                }
            }
        }
        actors_drawn
    }
}

impl Drop for Campus {
    fn drop(&mut self) {
        // SAFETY: Light is owned by the main render future, not a static.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        for page in &self.pages {
            if let Some(b) = page.buffer {
                ctx.delete_buffer(b)
            }
        }
        if let Some(actors) = self.actors.take() {
            for b in actors.buffers {
                ctx.delete_buffer(b);
            }
            ctx.delete_pipeline(actors.pipeline);
            ctx.delete_shader(actors.shader);
        }
        ctx.delete_buffer(self.index);
        ctx.delete_pipeline(self.pipeline);
        ctx.delete_shader(self.shader);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_uniforms_match_the_campus_shader() {
        let params = campus_params();
        assert_eq!(
            params.textures,
            ["Grain", "Leaves", "Shadow", "Dynamic", "Reflection", "Rear"]
        );
        let mut offset = 2 * size_of::<Mat4>();
        for u in params.uniforms {
            let expected = match u.name.as_str() {
                "View" => std::mem::offset_of!(Lighting, view),
                "DepthRow" => std::mem::offset_of!(Lighting, depth_row),
                "Player" => std::mem::offset_of!(Lighting, player),
                "FootL" => std::mem::offset_of!(Lighting, feet),
                "FootR" => std::mem::offset_of!(Lighting, feet) + 16,
                "WakeA" => std::mem::offset_of!(Lighting, wakes),
                "WakeB" => std::mem::offset_of!(Lighting, wakes) + 16,
                "WakeC" => std::mem::offset_of!(Lighting, wakes) + 32,
                "Flow" => std::mem::offset_of!(Lighting, flow),
                "Entry" => std::mem::offset_of!(Lighting, entry),
                "DamageA" => std::mem::offset_of!(Lighting, damage),
                "DamageB" => std::mem::offset_of!(Lighting, damage) + 12,
                "CampusDmg" => std::mem::offset_of!(Lighting, campus),
                "Mood" => std::mem::offset_of!(Lighting, mood),
                "Weather" => std::mem::offset_of!(Lighting, weather),
                "Sun" => std::mem::offset_of!(Lighting, sun),
                "Thermal" => std::mem::offset_of!(Lighting, thermal),
                "CarContact" => std::mem::offset_of!(Lighting, car_contact),
                other => panic!("unmapped uniform {other}"),
            };
            assert_eq!(offset, expected, "{}", u.name);
            offset += u.uniform_type.size() * u.array_count;
        }
        assert_eq!(size_of::<Lighting>(), offset);
        assert_eq!(size_of::<Vertex>(), 40);
    }

    #[test]
    fn clustered_pages_and_dynamic_meshes_share_quad_indices() {
        let scene = world();
        let mut moving = Scene::render_only();
        for _ in 0..1601 {
            moving.face([Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y], WHITE);
        }
        assert!(Actors::fits(&moving));
        assert_eq!(scene.parts.len(), scene.bounds.len());
        let mut next = 0;
        for page in pages(&scene) {
            assert_eq!(page.parts.start, next);
            next = page.parts.end;
            assert!(page.bytes > 0 && page.bytes <= PAGE_VERTS * size_of::<Vertex>());
        }
        assert_eq!(next, scene.parts.len());
        for part in scene.parts.iter().chain(&moving.parts) {
            assert!(part.vertices.len().is_multiple_of(4));
            assert_eq!(part.vertices.len() / 4 * 6, part.indices.len());
            for (i, indices) in part.indices.as_chunks::<6>().0.iter().enumerate() {
                let n = (4 * i) as u16;
                assert_eq!(*indices, [n, n + 1, n + 2, n, n + 2, n + 3]);
            }
        }
        moving.parts[0].indices.pop();
        assert!(!Actors::fits(&moving));
    }

    #[test]
    fn eviction_boundary_covers_each_visible_part_once_in_order() {
        let mut pages = (0..4)
            .map(|i| Page {
                parts: i * 2..i * 2 + 2,
                bytes: (i + 1) * 16,
                buffer: None,
                last_seen: 0,
            })
            .collect::<Vec<_>>();
        let mut clock = 0;
        for mask in 0..256 {
            let visible: [bool; 8] = std::array::from_fn(|i| mask & (1 << i) != 0);
            for budget in [0, 15, 16, 47, 48, 80, 159, 160] {
                clock += 1;
                let split = pin_visible(&mut pages, &visible, clock, budget);
                let pinned = || pages.iter().filter(|p| p.last_seen == clock);
                let bytes = pinned().map(|p| p.bytes).sum::<usize>();
                assert!(bytes <= budget);
                if split < visible.len() {
                    assert!(bytes + pages[split / 2].bytes > budget);
                }
                let submitted = pinned()
                    .flat_map(|p| p.parts.clone())
                    .chain(split..visible.len())
                    .filter(|&i| visible[i]);
                assert!(submitted.eq((0..visible.len()).filter(|&i| visible[i])));
            }
        }
    }
}
