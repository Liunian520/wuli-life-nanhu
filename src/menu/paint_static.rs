//! CPU-only, single-entry caches for immutable ordinary menu geometry.
//! Each Menu owns these arrays and meshes; no texture or cross-session state.
use super::*;
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub(super) struct Frame {
    w: f32,
    h: f32,
    origin: Vec2,
    scale: f32,
}

impl Frame {
    pub(super) fn new(w: f32, h: f32, origin: Vec2, scale: f32) -> Self {
        Self {
            w,
            h,
            origin,
            scale,
        }
    }

    fn point(self, x: f32, y: f32) -> Vec2 {
        self.origin + pt(x, y) * self.scale
    }

    fn key(self) -> [u32; 5] {
        [self.w, self.h, self.origin.x, self.origin.y, self.scale].map(f32::to_bits)
    }
}

struct OneCache<K, V> {
    entry: Option<(K, V)>,
}

impl<K, V> Default for OneCache<K, V> {
    fn default() -> Self {
        Self { entry: None }
    }
}

impl<K: PartialEq, V> OneCache<K, V> {
    fn get(&mut self, key: K, build: impl FnOnce() -> V) -> &V {
        if self.entry.as_ref().is_none_or(|(cached, _)| cached != &key) {
            self.entry = Some((key, build()));
        }
        &self.entry.as_ref().unwrap().1
    }
}

fn wash(a: f32) -> Color {
    Color::new(0.012, 0.09, 0.145, a)
}

fn shade_edge(w: f32, h: f32, left: Color, right: Color, bottom: bool) -> Mesh {
    let points = [Vec2::ZERO, pt(w, 0.), pt(w, h), pt(0., h)];
    let vertices = points
        .into_iter()
        .map(|p| {
            Vertex::new2(
                p.extend(0.),
                Vec2::ZERO,
                if (if bottom { p.y } else { p.x }) == 0. {
                    left
                } else {
                    right
                },
            )
        })
        .collect();
    Mesh {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    }
}

fn gradients(l: Frame, panel: bool) -> Vec<Mesh> {
    let width = (l.origin.x + l.scale * if panel { 940. } else { 720. }).max(l.w * 0.55);
    let mut layers = Vec::with_capacity(if panel { 3 } else { 2 });
    layers.push(shade_edge(
        width,
        l.h,
        wash(if panel { 1. } else { 0.96 }),
        wash(0.),
        false,
    ));
    if panel {
        layers.push(shade_edge(width * 0.91, l.h, wash(0.89), wash(0.), false));
    }
    layers.push(shade_edge(l.w, l.h, wash(0.), wash(0.14), true));
    layers
}

fn prompt_shadow(l: Frame) -> Mesh {
    let a = l.point(-200., 597.);
    let b = l.point(535., 597.);
    let end = l.h.max(a.y + 2.);
    let corners = [(a, 0.), (b, 0.), (pt(b.x, end), 0.), (pt(a.x, end), 0.93)];
    Mesh {
        vertices: corners
            .into_iter()
            .map(|(p, alpha)| Vertex::new2(p.extend(0.), Vec2::ZERO, wash(alpha)))
            .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    }
}

fn sunbeam(w: f32, h: f32) -> Mesh {
    let center = pt(w * 0.86, -h * 0.09);
    let mut vertices = Vec::with_capacity(38);
    vertices.push(Vertex::new2(
        center.extend(0.),
        Vec2::ZERO,
        Color::new(1., 0.89, 0.59, 0.4),
    ));
    let mut indices = Vec::with_capacity(108);
    for i in 0..=36u16 {
        let p = center + dir(i as f32 * TAU / 36.) * h * 0.73;
        vertices.push(Vertex::new2(
            p.extend(0.),
            Vec2::ZERO,
            Color::new(1., 0.89, 0.59, 0.),
        ));
        if i > 0 {
            indices.extend([0, i, i + 1]);
        }
    }
    Mesh {
        vertices,
        indices,
        texture: None,
    }
}

#[derive(Clone, Copy)]
struct DustSeed {
    seed: f32,
    depth: f32,
    rate: f32,
    x: f32,
    y: f32,
    radius: f32,
}

impl DustSeed {
    fn new(i: usize) -> Self {
        let seed = i as f32 * 15.37;
        let depth = 0.55 + 0.45 * seed.cos();
        Self {
            seed,
            depth,
            rate: 0.26 + depth * 0.48,
            x: seed * 0.18,
            y: seed * 0.159,
            radius: 0.6 + depth * 1.6,
        }
    }

    fn sample(self, time: f32, l: Frame) -> (f32, f32, f32, f32) {
        let t = time * self.rate + self.seed;
        let x = (0.31 + (self.x + time * 0.007).rem_euclid(0.7)) * l.w + 17. * t.sin() * l.scale;
        let y = ((self.y - time * 0.012).rem_euclid(1.1) - 0.05) * l.h + 9. * (0.81 * t).cos();
        let glow = (0.35 + 0.34 * t.cos()) * self.depth;
        let r = l.scale * self.radius;
        (x, y, glow, r)
    }
}

fn power_arc() -> [Vec2; 25] {
    std::array::from_fn(|i| dir(0.54 + (TAU - 1.08) * i as f32 / 24.))
}

type GradientKey = ([u32; 5], bool);

pub(super) struct MenuGeometry {
    gradients: RefCell<OneCache<GradientKey, Vec<Mesh>>>,
    shadow: RefCell<OneCache<[u32; 5], Mesh>>,
    sun: RefCell<OneCache<[u32; 2], Mesh>>,
    dust: [DustSeed; 40],
    power: [Vec2; 25],
}

impl Default for MenuGeometry {
    fn default() -> Self {
        Self {
            gradients: RefCell::default(),
            shadow: RefCell::default(),
            sun: RefCell::default(),
            dust: std::array::from_fn(DustSeed::new),
            power: power_arc(),
        }
    }
}

impl MenuGeometry {
    pub(super) fn draw_background(&self, l: Frame, panel: bool) {
        // Macroquad copies these CPU vertices/indices into its current batch.
        // No cached mesh owns a texture or GPU context resource.
        let mut layers = self.gradients.borrow_mut();
        for mesh in layers.get((l.key(), panel), || gradients(l, panel)) {
            draw_mesh(mesh);
        }
        let mut shadow = self.shadow.borrow_mut();
        draw_mesh(shadow.get(l.key(), || prompt_shadow(l)));
    }

    pub(super) fn draw_summer(&self, l: Frame, time: f32) {
        let mut sun = self.sun.borrow_mut();
        draw_mesh(sun.get([l.w.to_bits(), l.h.to_bits()], || sunbeam(l.w, l.h)));
        for &particle in &self.dust {
            let (x, y, glow, r) = particle.sample(time, l);
            draw_circle(x, y, 2.3 * r, Color::new(1., 0.9, 0.52, glow * 0.16));
            draw_circle(x, y, r, Color::new(1., 0.96, 0.73, glow));
        }
    }

    pub(super) fn power_arc(&self) -> &[Vec2; 25] {
        &self.power
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames() -> [Frame; 6] {
        [
            Frame::new(0., 0., Vec2::ZERO, 0.),
            Frame::new(1., 1., pt(0.2, 0.), 0.001),
            Frame::new(320., 568., pt(24., 116.), 0.47),
            Frame::new(844., 390., pt(64., 0.), 390. / 720.),
            Frame::new(1280., 720., pt(97.3, 0.), 1.),
            Frame::new(1920., 1080., pt(145.9, 0.), 1.5),
        ]
    }

    fn same_mesh(a: &Mesh, b: &Mesh) {
        assert_eq!(a.indices, b.indices);
        assert!(a.texture.is_none() && b.texture.is_none());
        assert_eq!(a.vertices.len(), b.vertices.len());
        for (a, b) in a.vertices.iter().zip(&b.vertices) {
            assert_eq!(a.position, b.position);
            assert_eq!(a.uv, b.uv);
            assert_eq!(a.color, b.color);
            assert_eq!(a.normal, b.normal);
        }
    }

    // Independent pre-cache reference for the original mesh construction.
    fn old_edge(w: f32, h: f32, left: Color, right: Color, bottom: bool) -> Mesh {
        let points = [Vec2::ZERO, pt(w, 0.), pt(w, h), pt(0., h)];
        let vertices = points
            .into_iter()
            .map(|p| {
                Vertex::new2(
                    p.extend(0.),
                    Vec2::ZERO,
                    if (if bottom { p.y } else { p.x }) == 0. {
                        left
                    } else {
                        right
                    },
                )
            })
            .collect();
        Mesh {
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        }
    }

    #[test]
    fn gradient_cache_matches_previous_layers_and_panel_order() {
        for l in frames() {
            for panel in [false, true] {
                let width =
                    (l.origin.x + l.scale * if panel { 940. } else { 720. }).max(l.w * 0.55);
                let mut prev = vec![old_edge(
                    width,
                    l.h,
                    wash(if panel { 1. } else { 0.96 }),
                    wash(0.),
                    false,
                )];
                if panel {
                    prev.push(old_edge(width * 0.91, l.h, wash(0.89), wash(0.), false));
                }
                prev.push(old_edge(l.w, l.h, wash(0.), wash(0.14), true));
                let next = gradients(l, panel);
                assert_eq!(prev.len(), next.len());
                for (a, b) in prev.iter().zip(&next) {
                    same_mesh(a, b);
                }
            }
        }
    }

    #[test]
    fn prompt_shadow_matches_previous_sloping_quad() {
        for l in frames() {
            let a = l.origin + pt(-200., 597.) * l.scale;
            let b = l.origin + pt(535., 597.) * l.scale;
            let end = l.h.max(a.y + 2.);
            let corners = [(a, 0.), (b, 0.), (pt(b.x, end), 0.), (pt(a.x, end), 0.93)];
            let prev = Mesh {
                vertices: corners
                    .into_iter()
                    .map(|(p, alpha)| {
                        Vertex::new2(
                            p.extend(0.),
                            Vec2::ZERO,
                            Color::new(0.012, 0.09, 0.145, alpha),
                        )
                    })
                    .collect(),
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: None,
            };
            same_mesh(&prev, &prompt_shadow(l));
        }
    }

    #[test]
    fn sunbeam_geometry_matches_previous_fan() {
        for l in frames() {
            let center = pt(l.w * 0.86, -l.h * 0.09);
            let mut vertices = vec![Vertex::new2(
                center.extend(0.),
                Vec2::ZERO,
                Color::new(1., 0.89, 0.59, 0.4),
            )];
            let mut indices = Vec::new();
            for i in 0..=36u16 {
                let p = center + dir(i as f32 * TAU / 36.) * l.h * 0.73;
                vertices.push(Vertex::new2(
                    p.extend(0.),
                    Vec2::ZERO,
                    Color::new(1., 0.89, 0.59, 0.),
                ));
                if i > 0 {
                    indices.extend([0, i, i + 1]);
                }
            }
            let prev = Mesh {
                vertices,
                indices,
                texture: None,
            };
            same_mesh(&prev, &sunbeam(l.w, l.h));
        }
    }

    #[test]
    fn dust_keeps_exact_motion_glow_and_radius_at_all_sizes() {
        let geometry = MenuGeometry::default();
        assert_eq!(geometry.dust.len(), 40);
        for l in frames() {
            for time in [0., 0.125, 12.75, 719.25, 3599.9] {
                for (i, dust) in geometry.dust.iter().enumerate() {
                    let seed = i as f32 * 15.37;
                    let depth = 0.55 + 0.45 * seed.cos();
                    let t = time * (0.26 + depth * 0.48) + seed;
                    let x = (0.31 + (seed * 0.18 + time * 0.007).rem_euclid(0.7)) * l.w
                        + 17. * t.sin() * l.scale;
                    let y = ((seed * 0.159 - time * 0.012).rem_euclid(1.1) - 0.05) * l.h
                        + 9. * (0.81 * t).cos();
                    let glow = (0.35 + 0.34 * t.cos()) * depth;
                    let r = l.scale * (0.6 + depth * 1.6);
                    assert_eq!(dust.sample(time, l), (x, y, glow, r));
                }
            }
        }
    }

    #[test]
    fn power_arc_template_matches_all_previous_endpoints() {
        let geometry = MenuGeometry::default();
        let angle = |n: usize| 0.54 + (TAU - 1.08) * n as f32 / 24.;
        for i in 0..24 {
            assert_eq!(geometry.power_arc()[i], dir(angle(i)));
            assert_eq!(geometry.power_arc()[i + 1], dir(angle(i + 1)));
        }
    }

    #[test]
    fn menu_geometry_never_holds_more_than_one_mesh_set_per_path() {
        let geometry = MenuGeometry::default();
        for i in 0..160 {
            let l = Frame::new(320. + i as f32, 568., pt(24., 116.), 0.47);
            let panel = i & 1 == 0;
            let mut layers = geometry.gradients.borrow_mut();
            let set = layers.get((l.key(), panel), || gradients(l, panel));
            assert!(set.len() <= 3);
            assert!(set.iter().all(|mesh| mesh.vertices.len() == 4
                && mesh.indices.len() == 6
                && mesh.texture.is_none()));
            let mut shadow = geometry.shadow.borrow_mut();
            let mesh = shadow.get(l.key(), || prompt_shadow(l));
            assert_eq!((mesh.vertices.len(), mesh.indices.len()), (4, 6));
            assert!(mesh.texture.is_none());
            let mut sun = geometry.sun.borrow_mut();
            let mesh = sun.get([l.w.to_bits(), l.h.to_bits()], || sunbeam(l.w, l.h));
            assert_eq!((mesh.vertices.len(), mesh.indices.len()), (38, 108));
            assert!(mesh.texture.is_none());
            assert_eq!(geometry.dust.len(), 40);
            assert_eq!(geometry.power_arc().len(), 25);
        }
    }
    #[test]
    fn same_frame_reuses_cache_and_many_resizes_keep_one_entry() {
        let mut cache = OneCache::default();
        let mut builds = 0;
        for i in 0..1024 {
            let l = Frame::new(320. + i as f32, 568., pt(24., 116.), 0.47);
            let key = (l.key(), i & 1 == 0);
            for _ in 0..3 {
                assert_eq!(
                    *cache.get(key, || {
                        builds += 1;
                        i
                    }),
                    i
                );
            }
            assert_eq!(cache.entry.as_ref().unwrap().0, key);
        }
        // Same viewport but different title/panel state is also a cache miss.
        assert_eq!(
            *cache.get((frames()[5].key(), false), || {
                builds += 1;
                1024
            }),
            1024
        );
        assert_eq!(
            *cache.get((frames()[5].key(), true), || {
                builds += 1;
                1025
            }),
            1025
        );
        assert_eq!(builds, 1026);
    }
}
