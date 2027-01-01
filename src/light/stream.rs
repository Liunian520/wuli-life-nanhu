//! GPU working set for static campus quads. Preserve mesh order and the
//! exact frustum tests, including large faces that span multiple map tiles.
use super::*;
use macroquad::{miniquad as mq, window::get_internal_gl};
use std::ops::Range;

const PAGE_VERTS: usize = 16_384;
// Budget includes the shared static texture coordinates. The benchmark can force
// evictions and a mixed cached/streamed frame without changing the scene.
const BUDGET: usize =
    if cfg!(feature = "frame-benchmark") && option_env!("NANHU_BENCH_SMALL_CACHE").is_some() {
        64 * 1024 * 1024
    } else {
        128 * 1024 * 1024
    };

// Most campus quads use the same four full-precision UVs. Bind that
// sequence once, instead of storing it in every page. Animated meshes (mirror
// glass, face decals, etc.) retain their original per-vertex coordinates.
const CORNERS: [[f32; 2]; 4] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
const UV_BYTES: usize = PAGE_VERTS * size_of::<[f32; 2]>();

#[repr(C)]
#[derive(Clone, Copy)]
struct MapVertex {
    position: [f32; 3],
    color: [u8; 4],
    normal: [f32; 4],
}

impl From<&Vertex> for MapVertex {
    fn from(v: &Vertex) -> Self {
        Self {
            position: v.position.to_array(),
            color: v.color,
            normal: v.normal.to_array(),
        }
    }
}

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

// A mirror samples only Leaves. In particular it must never bind its own
// render target as a texture. Match the fallback shader's uniform order.
#[repr(C)]
pub(super) struct Mirror {
    pub projection: [f32; 16],
    pub model: [f32; 16],
    pub view: [f32; 4],
    pub depth_row: [f32; 2],
    pub rear: f32,
    pub damage: [[f32; 3]; 2],
    pub campus: [[f32; 4]; 8],
    pub mood: f32,
    pub weather: f32,
    pub sun: [f32; 4],
}

pub(super) enum Shading<'a> {
    Main(&'a mut Lighting),
    Mirror(&'a Mirror),
}

#[derive(Default)]
struct View {
    visible: Vec<bool>,
    split: usize,
}

struct Page {
    parts: Range<usize>,
    bytes: usize,
    custom_uv: bool,
    buffers: Option<[mq::BufferId; 2]>,
    last_seen: u64,
}

impl Page {
    fn release(&mut self, ctx: &mut dyn mq::RenderingBackend) {
        if let Some([vertices, uv]) = self.buffers.take() {
            ctx.delete_buffer(vertices);
            if self.custom_uv {
                ctx.delete_buffer(uv);
            }
        }
    }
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
        // Window strips on Boxue use scaled UVs to repeat panes. Never
        // normalize these coordinates, even in reflections or distant views.
        let custom_uv = scene.parts[start..end].iter().any(|m| {
            m.vertices
                .iter()
                .enumerate()
                .any(|(i, v)| v.uv.to_array() != CORNERS[i % 4])
        });
        let stride = size_of::<MapVertex>() + if custom_uv { size_of::<[f32; 2]>() } else { 0 };
        pages.push(Page {
            parts: start..end,
            bytes: size * stride,
            custom_uv,
            buffers: None,
            last_seen: 0,
        });
        start = end;
    }
    pages
}

// Pin before eviction. Draw everything starting at the first over-budget
// page with the original renderer, preserving depth ties across the split.
fn pin_visible(pages: &mut [Page], visible: &[bool], clock: u64, budget: &mut usize) -> usize {
    for page in pages {
        if page.last_seen == clock || !visible[page.parts.clone()].contains(&true) {
            continue;
        }
        if page.bytes > *budget {
            return page.parts.start;
        }
        *budget -= page.bytes;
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

struct Program {
    map: mq::Pipeline,
    dynamic: mq::Pipeline,
    shader: mq::ShaderId,
}

impl Program {
    fn new(ctx: &mut dyn mq::RenderingBackend, params: MaterialParams, frag: &str) -> Option<Self> {
        use mq::{UniformType::Mat4, VertexAttribute as A, VertexFormat::*};
        let mut uniforms = vec![
            UniformDesc::new("Projection", Mat4),
            UniformDesc::new("Model", Mat4),
        ];
        uniforms.extend(params.uniforms);
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: include_str!("../campus.vert"),
                    fragment: &fragment(frag),
                },
                mq::ShaderMeta {
                    uniforms: mq::UniformBlockLayout { uniforms },
                    images: params.textures,
                },
            )
            .ok()?;
        let map = ctx.new_pipeline(
            &[mq::BufferLayout::default(), mq::BufferLayout::default()],
            &[
                A::new("position", Float3),
                A::with_buffer("texcoord", Float2, 1),
                A::new("color0", Byte4),
                A::new("normal", Float4),
            ],
            shader,
            params.pipeline_params,
        );
        let dynamic = ctx.new_pipeline(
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
        Some(Self {
            map,
            dynamic,
            shader,
        })
    }
}

pub(super) struct Campus {
    actors: Option<Actors>,
    pages: Vec<Page>,
    bytes: usize,
    clock: u64,
    scratch: Vec<MapVertex>,
    custom_uvs: Vec<[f32; 2]>,
    corners: mq::BufferId,
    views: [View; 3],
    images: [mq::TextureId; 6],
    main: Program,
    mirror: Option<Program>,
    index: mq::BufferId,
}

impl Campus {
    pub(super) fn new(scene: &Scene, images: [mq::TextureId; 6]) -> Option<Self> {
        #[cfg(feature = "frame-benchmark")]
        if option_env!("NANHU_BENCH_REFERENCE").is_some() {
            return None;
        }
        // SAFETY: constructed once on the render thread, no other context borrow.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let main = Program::new(ctx, campus_params(), include_str!("../campus.frag"))?;
        let mirror = Program::new(ctx, mirror_params(), include_str!("../reflection.frag"));
        let indices: Vec<u16> = (0..PAGE_VERTS as u16)
            .step_by(4)
            .flat_map(|i| [i, i + 1, i + 2, i, i + 2, i + 3])
            .collect();
        let index = ctx.new_buffer(
            mq::BufferType::IndexBuffer,
            mq::BufferUsage::Immutable,
            mq::BufferSource::slice(&indices),
        );
        let corners = ctx.new_buffer(
            mq::BufferType::VertexBuffer,
            mq::BufferUsage::Immutable,
            mq::BufferSource::slice(&CORNERS.repeat(PAGE_VERTS / 4)),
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
            bytes: UV_BYTES,
            corners,
            clock: 0,
            scratch: Vec::with_capacity(PAGE_VERTS),
            custom_uvs: Vec::new(),
            views: Default::default(),
            images,
            main,
            mirror,
            index,
        })
    }

    // Plan all eyes together, main first. Overlap is charged only once.
    // A wide mirror cannot evict the main view's pages between passes.
    pub(super) fn prepare(&mut self, scene: &Scene, cameras: &geometry::ActorView) {
        self.clock += 1;
        let mut remaining = BUDGET - UV_BYTES;
        let views = [
            Some(&cameras.main),
            cameras.mirrors[0].as_ref(),
            cameras.mirrors[1].as_ref(),
        ];
        for (i, cam) in views.into_iter().enumerate() {
            let Some(frustum) = cam else { continue };
            if i != 0 && self.mirror.is_none() {
                continue;
            }
            let view = &mut self.views[i];
            view.visible.resize(scene.parts.len(), false);
            for (visible, bounds) in view.visible.iter_mut().zip(&scene.bounds) {
                *visible = frustum.intersects(*bounds);
            }
            view.split = pin_visible(&mut self.pages, &view.visible, self.clock, &mut remaining);
        }
        let need: usize = self
            .pages
            .iter()
            .filter(|p| p.last_seen == self.clock && p.buffers.is_none())
            .map(|p| p.bytes)
            .sum();
        if need == 0 {
            return;
        }
        // SAFETY: on the render thread, flush queued passes before eviction.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        if self.bytes + need > BUDGET {
            let mut old: Vec<_> = self
                .pages
                .iter_mut()
                .filter(|p| p.last_seen != self.clock && p.buffers.is_some())
                .collect();
            old.sort_unstable_by_key(|p| p.last_seen);
            for p in old {
                p.release(ctx);
                self.bytes -= p.bytes;
                if self.bytes + need <= BUDGET {
                    break;
                }
            }
        }
        for p in &mut self.pages {
            if p.last_seen != self.clock || p.buffers.is_some() {
                continue;
            }
            self.scratch.clear();
            for mesh in &scene.parts[p.parts.clone()] {
                self.scratch
                    .extend(mesh.vertices.iter().map(MapVertex::from));
            }
            let positions = ctx.new_buffer(
                mq::BufferType::VertexBuffer,
                mq::BufferUsage::Immutable,
                mq::BufferSource::slice(&self.scratch),
            );
            let uv = if p.custom_uv {
                self.custom_uvs.clear();
                for mesh in &scene.parts[p.parts.clone()] {
                    self.custom_uvs
                        .extend(mesh.vertices.iter().map(|v| v.uv.to_array()));
                }
                ctx.new_buffer(
                    mq::BufferType::VertexBuffer,
                    mq::BufferUsage::Immutable,
                    mq::BufferSource::slice(&self.custom_uvs),
                )
            } else {
                self.corners
            };
            p.buffers = Some([positions, uv]);
            self.bytes += p.bytes;
        }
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
        &self,
        scene: &Scene,
        cam: &Camera3D,
        mut shading: Shading<'_>,
        moving: Option<&Scene>,
    ) -> bool {
        let (view, program, images) = match &shading {
            Shading::Main(_) => (&self.views[0], &self.main, self.images.as_slice()),
            Shading::Mirror(m) => {
                let Some(program) = &self.mirror else {
                    scene.visible(cam);
                    return false;
                };
                (
                    &self.views[1 + usize::from(m.rear > 0.)],
                    program,
                    &self.images[1..2],
                )
            }
        };
        let split = view.split;
        let pass = cam
            .render_target
            .as_ref()
            .map(|rt| rt.render_pass.raw_miniquad_id());
        // SAFETY: flush queued sky/shadow passes before using miniquad.
        // No macroquad drawing or texture lookups until the borrowed pass ends.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        #[cfg(feature = "frame-benchmark")]
        if matches!(shading, Shading::Main(_)) && (self.clock == 1 || self.clock.is_multiple_of(72))
        {
            macroquad::logging::info!(
                "NANHU_MAP frame={} bytes={} pages={} fallback={}",
                self.clock,
                self.bytes,
                self.pages.iter().filter(|p| p.buffers.is_some()).count(),
                scene.parts.len() - split
            );
        }
        ctx.begin_pass(pass, mq::PassAction::Nothing);
        ctx.apply_pipeline(&program.map);
        match &shading {
            Shading::Main(l) => ctx.apply_uniforms(mq::UniformsSource::table(*l)),
            Shading::Mirror(m) => ctx.apply_uniforms(mq::UniformsSource::table(*m)),
        }
        for page in &self.pages {
            if page.parts.start >= split {
                break;
            }
            if page.last_seen != self.clock || !view.visible[page.parts.clone()].contains(&true) {
                continue;
            }
            ctx.apply_bindings_from_slice(&page.buffers.unwrap(), self.index, images);
            let mut offset = 0;
            let mut count = 0;
            for i in page.parts.clone() {
                let n = scene.parts[i].indices.len() as i32;
                if view.visible[i] {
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
            ctx.apply_pipeline(&program.dynamic);
            match &mut shading {
                Shading::Main(lighting) => {
                    lighting.damage = [[0.; 3]; 2];
                    lighting.campus = [[0.; 4]; 8];
                    ctx.apply_uniforms(mq::UniformsSource::table(*lighting));
                }
                Shading::Mirror(mirror) => ctx.apply_uniforms(mq::UniformsSource::table(*mirror)),
            }
            actors.draw(ctx, moving, self.index, images);
            actors_drawn = true;
        }
        ctx.end_render_pass();
        // Keep the fallback from retaining a second map-sized staging area.
        let mut queued = 0;
        for i in split..scene.parts.len() {
            if view.visible[i] {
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
        for page in &mut self.pages {
            page.release(ctx);
        }
        if let Some(actors) = self.actors.take() {
            for b in actors.buffers {
                ctx.delete_buffer(b);
            }
            ctx.delete_pipeline(actors.pipeline);
            ctx.delete_shader(actors.shader);
        }
        ctx.delete_buffer(self.index);
        ctx.delete_buffer(self.corners);
        for program in std::iter::once(&self.main).chain(&self.mirror) {
            ctx.delete_pipeline(program.map);
            ctx.delete_pipeline(program.dynamic);
            ctx.delete_shader(program.shader);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_uniforms_follow_the_fallback_and_never_sample_the_target() {
        let params = mirror_params();
        assert_eq!(params.textures, ["Leaves"]);
        let mut offset = 2 * size_of::<Mat4>();
        for u in params.uniforms {
            let expected = match u.name.as_str() {
                "View" => std::mem::offset_of!(Mirror, view),
                "DepthRow" => std::mem::offset_of!(Mirror, depth_row),
                "RearPass" => std::mem::offset_of!(Mirror, rear),
                "DamageA" => std::mem::offset_of!(Mirror, damage),
                "DamageB" => std::mem::offset_of!(Mirror, damage) + 12,
                "CampusDmg" => std::mem::offset_of!(Mirror, campus),
                "Mood" => std::mem::offset_of!(Mirror, mood),
                "Weather" => std::mem::offset_of!(Mirror, weather),
                "Sun" => std::mem::offset_of!(Mirror, sun),
                name => panic!("unmapped mirror uniform {name}"),
            };
            assert_eq!(offset, expected, "{}", u.name);
            offset += u.uniform_type.size() * u.array_count;
        }
        assert_eq!(offset, size_of::<Mirror>());
    }

    #[test]
    fn overlapping_mirrors_share_pages_and_preserve_main_priority() {
        let mut pages = (0..4)
            .map(|i| Page {
                parts: i * 2..i * 2 + 2,
                bytes: 16,
                custom_uv: false,
                buffers: None,
                last_seen: 0,
            })
            .collect::<Vec<_>>();
        let mut budget = 48;
        let primary = [true, false, false, false, false, false, true, false];
        let water = [false, true, true, false, false, false, false, true];
        let rear = [false, true, true, false, true, false, true, false];
        let a = pin_visible(&mut pages, &primary, 1, &mut budget);
        let b = pin_visible(&mut pages, &water, 1, &mut budget);
        let c = pin_visible(&mut pages, &rear, 1, &mut budget);
        assert_eq!((a, b, c, budget), (8, 8, 4, 0));
        // The final page is pinned by main. Rear must still draw it once
        // via its streamed suffix, not once per submission path.
        let cached = pages
            .iter()
            .take_while(|p| p.parts.start < c)
            .filter(|p| p.last_seen == 1)
            .flat_map(|p| p.parts.clone());
        assert!(
            cached
                .chain(c..rear.len())
                .filter(|&i| rear[i])
                .eq([1, 2, 4, 6])
        );
        let mut next = 16;
        assert_eq!(pin_visible(&mut pages, &rear, 2, &mut next), 2);
        assert_eq!(next, 0);
    }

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
            let vertices = || {
                scene.parts[page.parts.clone()]
                    .iter()
                    .flat_map(|m| &m.vertices)
            };
            let matches_shared = vertices()
                .zip(CORNERS.iter().cycle())
                .all(|(v, uv)| v.uv.to_array() == *uv);
            assert_eq!(page.custom_uv, !matches_shared);
            let stride = if matches_shared { 32 } else { 40 };
            assert_eq!(page.bytes, vertices().count() * stride);
            assert!(page.bytes > 0 && page.bytes <= PAGE_VERTS * size_of::<Vertex>());
        }
        assert_eq!(next, scene.parts.len());
        assert_eq!(size_of::<MapVertex>(), 32);
        assert_eq!(std::mem::offset_of!(MapVertex, normal), 16);
        let layout = pages(&scene);
        assert!(layout.iter().any(|p| p.custom_uv), "Boxue window UVs");
        assert!(layout.iter().any(|p| !p.custom_uv));
        assert!(layout.iter().map(|p| p.bytes).sum::<usize>() + UV_BYTES <= 128 * 1024 * 1024);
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
                custom_uv: false,
                buffers: None,
                last_seen: 0,
            })
            .collect::<Vec<_>>();
        let mut clock = 0;
        for mask in 0..256 {
            let visible: [bool; 8] = std::array::from_fn(|i| mask & (1 << i) != 0);
            for budget in [0, 15, 16, 47, 48, 80, 159, 160] {
                clock += 1;
                let mut remaining = budget;
                let split = pin_visible(&mut pages, &visible, clock, &mut remaining);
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
