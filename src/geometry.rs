use super::*;
use light::Seed;

mod panels;

pub(crate) const MESH_VERTICES: usize = 3200;
pub(crate) const CIRCLE_SAMPLES: usize = 33;

// Shared by rigid sections and animated silhouettes. Include the original
// TAU endpoint (not a copy of sample zero) to preserve seam rounding.
pub(crate) fn circle(sides: i32) -> impl Iterator<Item = (f32, f32)> + Clone {
    use std::sync::OnceLock;
    type Samples = OnceLock<Vec<(f32, f32)>>;
    static TABLE: [Samples; CIRCLE_SAMPLES] = [const { OnceLock::new() }; CIRCLE_SAMPLES];
    let count = if sides > 0 { sides as usize + 1 } else { 0 };
    let sample = move |i: usize| (i as f32 * TAU / sides as f32).sin_cos();
    let cached = TABLE
        .get(sides as usize)
        .map(|cell| cell.get_or_init(|| (0..count).map(sample).collect()));
    (0..count).map(move |i| cached.map_or_else(|| sample(i), |row| row[i]))
}

pub fn surface(n: u32) -> f32 {
    match n {
        0xfff4cb => 15.,
        0xb46f45 => 22.,
        0xe6d7be | 0xe9deca | 0xd5d7cc | 0xffeac2 | 0xf2debd => 1.,
        0x94c876 | 0x69b876 => 2.,
        0x8cb451 => 25.,
        0x788698 => 3.,
        0xa06b64 => 3.25, // tinted asphalt
        0x44b7c4 => 4.,
        0x45748a | 0x83b9c2 | 0x36637a | 0x58849a | 0x244860 | 0x9bbdcd => 5.,
        0xebe9df | 0xc7c0b1 | 0xe1d9cc | 0xd29465 | 0xffdb9c | 0xb37956 | 0xbe6848 | 0xc77856
        | 0xce8063 | 0xcc8661 | 0xe3c19a | 0xd9c3aa | 0xcfb69b | 0xe3d1a8 | 0xf2d4b5 | 0xd7b997 => {
            7.
        }
        0x795443 | 0xe19052 | 0xbf6841 => 8.,
        0x4b652f => 13.,
        0xc6bfac | 0xb9b3aa | 0xaba69e | 0xb39580 => 14.,
        // Existing dedicated silver finishes: sculpture base, gate rails,
        // dining handrails and cycle hardware. Painted steel stays dielectric.
        0xc4c9c7 | 0x9ca6a7 | 0xbec6c8 | 0xb9bec2 | 0xc5d0d3 | 0xb7c6c9 => 30.,
        _ => 0.,
    }
}
impl Scene {
    pub(crate) fn render_only() -> Self {
        Self {
            render_only: true,
            ..Default::default()
        }
    }
    /// Clear transient actor geometry while returning `Mesh` allocations to
    /// `part_pool` so per-frame `actors_into` avoids heap churn.
    pub(crate) fn reset_render(&mut self, actor_time: f32) {
        self.actor_time = actor_time;
        self.actor_view = None;
        self.solids = None;
        for mut m in self.parts.drain(..) {
            m.vertices.clear();
            m.indices.clear();
            m.texture = None;
            self.part_pool.push(m);
        }
        self.bounds.clear();
        self.walls.clear();
        self.trees.clear();
        self.roads.clear();
        self.boards.clear();
        self.origin = Vec3::ZERO;
        self.yaw = 0.;
    }
    #[inline]
    pub fn quad(&mut self, v: [Vec3; 4], col: Color, kind: f32) {
        let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        self.emit_quad(v, col, kind, [n; 4]);
    }
    #[inline]
    pub(crate) fn emit_quad(&mut self, v: [Vec3; 4], col: Color, kind: f32, normals: [Vec3; 4]) {
        self.emit_colored_quad(v, [col.into(); 4], kind, normals);
    }
    #[inline]
    pub(crate) fn emit_colored_quad(
        &mut self,
        v: [Vec3; 4],
        colors: [[u8; 4]; 4],
        kind: f32,
        normals: [Vec3; 4],
    ) {
        if self
            .parts
            .last()
            .is_none_or(|m| m.vertices.len() >= MESH_VERTICES)
        {
            // After one full mesh the scene is large. Allocate subsequent
            // parts at the split size instead of growing past it to 4096.
            let capacity = if self.render_only || !self.parts.is_empty() {
                MESH_VERTICES
            } else {
                256
            };
            let mut m = self.part_pool.pop().unwrap_or_else(|| Mesh {
                vertices: Vec::with_capacity(capacity),
                indices: Vec::with_capacity(capacity / 4 * 6),
                texture: None,
            });
            m.vertices.clear();
            m.indices.clear();
            m.texture = None;
            self.parts.push(m);
        }
        let m = self.parts.last_mut().unwrap();
        let i = m.vertices.len() as u16;
        let (s, t) = match self.rotation {
            Some((yaw, s, t)) if yaw.to_bits() == self.yaw.to_bits() => (s, t),
            _ => {
                let (s, t) = self.yaw.sin_cos();
                self.rotation = Some((self.yaw, s, t));
                (s, t)
            }
        };
        let rotate = |p: Vec3| vec3(p.x * t - p.z * s, p.y, p.x * s + p.z * t);
        let uvs = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        m.vertices.reserve(4);
        for k in 0..4 {
            m.vertices.push(Vertex {
                position: self.origin + rotate(v[k]),
                uv: uvs[k],
                color: colors[k],
                normal: rotate(normals[k]).extend(kind),
            });
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn rod(&mut self, p: Vec3, q: Vec3, r: f32, top: f32, n: u32, sides: i32) {
        if r >= 0.053
            && (p.y - q.y).abs() > 0.65
            && p.xz().distance(q.xz()) < 0.5
            && p.y.min(q.y) < 2.
        {
            self.collider((p + q) * 0.5, vec3(r * 1.8, (p.y - q.y).abs(), r * 1.8));
        }
        let d = (q - p).normalize_or_zero();
        let a = d.any_orthonormal_vector();
        let b = d.cross(a);
        let mut rim = circle(sides).map(|(sin, cos)| a * sin + b * cos);
        let Some(mut u) = rim.next() else { return };
        let kind = surface(n);
        for v in rim {
            let k = if kind == 30. {
                0.91
            } else {
                0.77 + 0.23 * ((u + v) * 0.5).dot(vec3(-0.6, 0.65, 0.45))
            };
            self.quad(
                [p + u * r, p + v * r, q + v * top, q + u * top],
                shade(n, k),
                kind,
            );
            u = v;
        }
    }
    // Layered crowns with alternating light and shade. Use fewer branch
    // segments off the central walk so the whole map fits WebAssembly.
    pub fn tree(&mut self, x: f32, z: f32, i: i32) {
        self.scaled_tree(x, z, i, 1.);
    }
    // Square stone kerb around the soil. Follow the street angle and
    // keep the low lip clear of wheel and foot collisions.
    pub fn tree_well(&mut self, p: Vec2, y: f32, yaw: f32) {
        let solids = self.solids.take();
        let frame = (self.origin, self.yaw);
        self.origin = xyz(p, y);
        self.yaw = yaw;
        self.floor(0., 0., 1.13, 1.13, 0.012, 0x70543e);
        for side in [-0.61, 0.61] {
            self.cube(side, -0.01, 0., 0.104, 0.17, 1.32, 0xbeb6a5);
            self.cube(0., -0.01, side, 1.12, 0.17, 0.104, 0xbeb6a5);
        }
        (self.origin, self.yaw) = frame;
        self.solids = solids;
    }
    pub fn scaled_tree(&mut self, x: f32, z: f32, i: i32, scale: f32) {
        self.grow_tree(pt(x, z), i, scale, false);
    }
    pub fn grow_tree(&mut self, p: Vec2, i: i32, scale: f32, washed: bool) {
        let (x, z) = (p.x, p.y);
        let mut rng = Seed(x.to_bits().rotate_left(11) ^ z.to_bits() ^ i as u32);
        let tall = i % 6 == 0;
        let h = (if tall { 11. } else { 7.8 } + rng.unit() * 4.) * scale;
        let w = (if tall { 2.6 } else { 3.45 } + rng.unit() * 0.93) * scale.sqrt();
        self.trees.push((pt(x, z), w));
        let o = vec3(x, 0., z);
        let trunk = o + vec3(rng.signed() * 0.34, h * 0.54, rng.signed() * 0.34);
        let detail = x.abs() < 90. && (-310. ..220.).contains(&z);
        self.wall(x, z, 0.46, 0.46);
        if washed {
            // Split the bark at the paint line. A second upright cylinder
            // around a leaning sapling would show through on the other side.
            let t = (1.13 / trunk.y).min(0.72);
            let joint = o.lerp(trunk, t);
            let radius = 0.235 - 0.155 * t;
            self.collider((o + trunk) * 0.5, vec3(0.423, trunk.y, 0.423));
            let solids = self.solids.take();
            self.rod(o, joint, 0.235, radius, 0xd9d6ca, 7);
            self.rod(joint, trunk, radius, 0.08, 0x795443, 7);
            self.solids = solids;
        } else {
            self.rod(o, trunk, 0.235, 0.08, 0x795443, if detail { 7 } else { 4 });
            if detail {
                self.rod(o, o + Vec3::Y * 1.22, 0.24, 0.208, 0xc3bfb1, 7);
            }
        }
        let hue = [
            0x516438, 0x48562b, 0x84843d, 0xb19745, 0x435c37, 0x74843d, 0x546337, 0x4c5932,
        ][i as usize % 8];
        // Add inclined upper leaf clusters where the aerial views of the
        // plaza and lake would otherwise see the vertical sprays edge-on.
        let canopy = (-217. ..235.).contains(&x) && (-525. ..-65.).contains(&z);
        let count = if detail { 9 } else { 5 };
        for j in 0..count {
            let t = j as f32 / (count - 1) as f32;
            let a = dir(j as f32 * 2.4 + rng.signed() * 0.58 + i as f32);
            let end = o + xyz(
                a * w * (0.58 - t * 0.55),
                h * (0.56 + 0.36 * t) + rng.signed() * 0.54,
            );
            if detail || j < 3 {
                let root = o.lerp(trunk, 0.52 + t * 0.37);
                self.rod(
                    root,
                    end,
                    0.105 - 0.048 * t,
                    0.018,
                    0x795443,
                    if detail { 5 } else { 3 },
                );
                if detail {
                    let twig = root.lerp(end, 0.62);
                    self.rod(
                        twig,
                        twig + xyz(a.perp() * 1.1, 1.4),
                        0.057,
                        0.012,
                        0x795443,
                        3,
                    );
                }
            }
            if canopy || j % 2 == 0 {
                let u = xyz(a, 0.37) * w * 0.83;
                let v = xyz(a.perp(), 0.11) * w * 0.73;
                let center = end + Vec3::Y * h * 0.039;
                self.quad(
                    [
                        center - u - v,
                        center + u - v,
                        center + u + v,
                        center - u + v,
                    ],
                    shade(hue, 0.79 + 0.31 * t),
                    6.,
                );
            }
            for k in 0..if detail {
                4
            } else if canopy {
                3
            } else {
                2
            } {
                let mid = end + vec3(rng.signed(), rng.signed(), rng.signed()) * 0.49;
                let angle = i as f32 + j as f32 * 1.21 + k as f32 * 1.63;
                let u = xyz(dir(angle), rng.signed() * 0.31) * w * (0.56 + 0.27 * rng.unit());
                let v = if k == 3 {
                    xyz(a.perp(), 0.25) * 2.15
                } else {
                    vec3(rng.signed(), h * 0.22, rng.signed())
                };
                self.quad(
                    [mid - u - v, mid + u - v, mid + u + v, mid - u + v],
                    shade(hue, 0.67 + 0.43 * t + rng.unit() * 0.26),
                    6.,
                );
            }
        }
    }
}

// Group static quads by campus block so off-screen buildings need not be streamed
// back to WebGL every frame. Keep bounds for faces spanning multiple blocks.
impl Scene {
    pub fn cluster(&mut self) {
        self.contacts_grid = self.solids.as_deref().map(traversal::ContactGrid::new);
        // Resolve the original modelling order before sorting by tile. The
        // final meshes below regenerate indices, bounds and page membership.
        let mut surfaces = std::mem::take(&mut self.parts)
            .into_iter()
            .map(|m| m.vertices)
            .collect::<Vec<_>>();
        panels::trim(&mut surfaces);
        // Count first so the persistent mesh storage fits its contents. The
        // temporary face IDs let us drain input meshes as we fill the bins.
        #[derive(Default)]
        struct Bin {
            remaining: usize,
            meshes: Vec<(Mesh, Vec3, Vec3)>,
        }
        let mut order = std::collections::BTreeMap::new();
        let mut bins = Vec::<Bin>::new();
        let mut ids = Vec::with_capacity(surfaces.iter().map(|m| m.len() / 4).sum());
        let mut last = None;
        for part in &surfaces {
            for face in part.as_chunks::<4>().0 {
                let p = (face[0].position + face[2].position) * 0.5;
                let key = ((p.x / 32.).floor() as i32, (p.z / 32.).floor() as i32);
                let id = match last {
                    Some((prev, id)) if prev == key => id,
                    _ => *order.entry(key).or_insert_with(|| {
                        bins.push(Bin::default());
                        bins.len() - 1
                    }),
                };
                last = Some((key, id));
                bins[id].remaining += 1;
                ids.push(id);
            }
        }
        let mut ids = ids.into_iter();
        for part in surfaces {
            for face in part.as_chunks::<4>().0 {
                let bin = &mut bins[ids.next().unwrap()];
                let bucket = &mut bin.meshes;
                if bucket
                    .last()
                    .is_none_or(|(m, ..)| m.vertices.len() >= MESH_VERTICES)
                {
                    let faces = bin.remaining.min(MESH_VERTICES / 4);
                    bin.remaining -= faces;
                    bucket.push((
                        Mesh {
                            vertices: Vec::with_capacity(faces * 4),
                            indices: Vec::with_capacity(faces * 6),
                            texture: None,
                        },
                        Vec3::splat(f32::MAX),
                        Vec3::splat(f32::MIN),
                    ));
                }
                let (m, min, max) = bucket.last_mut().unwrap();
                // Accumulate bounds while the vertices are still in cache.
                for v in face {
                    *min = min.min(v.position);
                    *max = max.max(v.position);
                }
                let i = m.vertices.len() as u16;
                m.vertices.extend_from_slice(face);
                m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            }
        }
        drop(ids);
        self.bounds.clear();
        for id in order.into_values() {
            for (mesh, min, max) in bins[id].meshes.drain(..) {
                self.parts.push(mesh);
                self.bounds.push(((max + min) * 0.5, (max - min) * 0.5));
            }
        }
    }
    pub fn visible(&self, cam: &Camera3D) {
        let view = Frustum::new(cam);
        for (m, bounds) in self.parts.iter().zip(&self.bounds) {
            if view.intersects(*bounds) {
                draw_mesh(m);
            }
        }
    }
}

/// Unnormalized planes keep the same edge tests as the static map mesh pass.
pub(crate) struct Frustum([(Vec4, Vec3); 6]);
impl Frustum {
    pub(crate) fn new(cam: &Camera3D) -> Self {
        use macroquad::camera::Camera;
        let m = cam.matrix().transpose();
        Self(
            [
                m.w_axis + m.x_axis,
                m.w_axis - m.x_axis,
                m.w_axis + m.y_axis,
                m.w_axis - m.y_axis,
                m.w_axis + m.z_axis,
                m.w_axis - m.z_axis,
            ]
            .map(|p| (p, p.truncate().abs())),
        )
    }
    pub(crate) fn intersects(&self, (center, extent): (Vec3, Vec3)) -> bool {
        self.0
            .iter()
            .all(|(p, n)| p.dot(center.extend(1.)) + n.dot(extent) >= 0.)
    }
}

pub(crate) struct ActorView {
    pub main: Frustum,
    pub mirrors: [Option<Frustum>; 2],
    pub shadow: Option<(Vec2, Vec2)>,
}

impl Scene {
    // Characters which cast into the player shadow square still need their
    // geometry even behind the camera. Keep mirror-only silhouettes too.
    pub(crate) fn needs_walker(&self, feet: Vec3) -> bool {
        let Some(view) = &self.actor_view else {
            return true;
        };
        let center = feet + Vec3::Y;
        let bounds = (center, Vec3::splat(3.));
        view.main.intersects(bounds)
            || view.shadow.is_some_and(|(origin, slope)| {
                let projected = center.xz() + center.y * slope;
                (projected - origin).abs().max_element() <= 33.
            })
            || view.mirrors.iter().flatten().any(|m| m.intersects(bounds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coplanar_batches_leave_matching_finishes_and_custom_uvs_intact() {
        let mut s = Scene::default();
        s.floor(12., 12., 8., 8., 3., 0xebe9df);
        s.floor(10., 12., 2., 4., 3., 0xebe9df);
        s.floor(14., 12., 2., 4., 3., 0x244860);
        s.parts[0].vertices[9].uv.x = 4.;
        s.cluster();
        assert_eq!(s.parts[0].vertices.len(), 12);
        assert_eq!(s.parts[0].vertices[9].uv.x, 4.);
    }

    #[test]
    fn coplanar_roof_and_plinth_cover_the_wing_only_once() {
        let mut s = Scene::stage();
        s.origin = vec3(433.5, 1.26, -64.7);
        s.yaw = 0.25;
        landmarks::wing(&mut s, 0., 0., 54.5, 16.9, 4);
        s.cluster();
        for y in [1.26, 15.66] {
            let count = s
                .parts
                .iter()
                .flat_map(|m| m.vertices.as_chunks::<4>().0)
                .filter(|q| {
                    q.iter().all(|v| (v.position.y - y).abs() < 0.0001)
                        && (q[2].position - q[0].position).length() > 55.
                })
                .count();
            assert_eq!(count, 1, "overlapping covers at {y}");
        }
    }

    #[test]
    fn coplanar_window_cut_preserves_reveals_and_the_surrounding_wall() {
        let mut s = Scene {
            origin: vec3(471., 0., 351.),
            yaw: -0.72,
            ..Default::default()
        };
        let mut pane = |x: f32, z: f32, col| {
            let p = vec3(x, 2., z);
            let a = Vec3::X * if x == 0. { 4. } else { 1. };
            let b = Vec3::Y * if x == 0. { 2. } else { 1. };
            s.quad(
                [p - a - b, p + a - b, p + a + b, p - a + b],
                c(col),
                geometry::surface(col),
            );
        };
        pane(0., 0., 0xebe9df);
        pane(-1., 0., 0x244860);
        pane(1.5, 0.001, 0x244860);
        s.cluster();
        let mut areas = [0.; 2];
        for q in s.parts.iter().flat_map(|m| m.vertices.as_chunks::<4>().0) {
            let [a, b, c, _] = q.map(|v| v.position);
            let cross = (b - a).cross(c - a);
            assert!(cross.dot(q[0].normal.truncate()) > 0.);
            areas[usize::from(q[0].normal.w == 5.)] += cross.length();
        }
        assert!(
            (areas[0] - 28.).abs() < 0.002 && (areas[1] - 8.).abs() < 0.002,
            "{areas:?}"
        );
    }

    #[test]
    fn coplanar_trim_replaces_only_the_covered_part_of_a_rotated_wall() {
        // The Hui court wing has the same end plane for the glass and the
        // three opaque bands. Exercise the join across a 32 m tile boundary.
        let mut s = Scene::stage();
        s.origin = vec3(-416., 0., 160.);
        s.yaw = -0.19;
        s.cube(0., 3.8, 0., 12., 7.6, 9., 0x244860);
        for y in [0.4, 3.9, 7.6] {
            s.cube(0., y, 0., 12., 0.56, 9.45, 0xece5d6);
        }
        let before = s.solids.as_ref().unwrap().len();
        campus::world_stage_cluster(&mut s);
        assert_eq!(s.solids.as_ref().unwrap().len(), before);
        let mut glass = 0.;
        for m in &s.parts {
            for q in m.vertices.as_chunks::<4>().0 {
                if q[0].normal.w == 5. && q[0].normal.x.abs() > 0.9 {
                    let [a, b, c, _] = q.map(|v| v.position);
                    glass += (b - a).cross(c - a).length();
                }
            }
        }
        let expected = 2. * 9. * (7.6 - 0.56 - 0.56 - 0.28);
        assert!(
            (glass - expected).abs() < 0.003,
            "{glass} instead of {expected}"
        );
    }

    #[test]
    fn sphere_caps_have_the_visible_triangles_normal() {
        let mut s = Scene::render_only();
        s.ball(vec3(1., 2., 3.), vec3(0.08, 0.15, 0.1), 0xabcdef);
        let faces = s.parts[0].vertices.as_chunks::<4>().0;
        assert_eq!(faces.len(), 28);
        for face in faces {
            let [a, b, c, d] = face.map(|v| v.position);
            let expected = if a == b {
                (c - a).cross(d - a)
            } else {
                (b - a).cross(c - a)
            }
            .normalize();
            for v in face {
                assert!(expected.dot(v.normal.truncate()) > 0.9999);
            }
        }
    }

    #[test]
    fn oval_preserves_contact_patch_corners_and_triangle_order() {
        let mut s = Scene::render_only();
        s.oval(0., 0.013, -0.55, 0.093, 0.176, 0x515d62);
        let center = vec3(0., 0.013, -0.55);
        let rim = |i: usize| {
            let a = i as f32 * TAU / 32.;
            center + vec3(0.093 * a.cos(), 0., 0.176 * a.sin())
        };
        let mesh = &s.parts[0];
        assert_eq!((mesh.vertices.len(), mesh.indices.len()), (64, 96));
        for (i, face) in mesh.vertices.as_chunks::<4>().0.iter().enumerate() {
            let j = 2 * i;
            assert_eq!(
                face.map(|v| v.position),
                [center, rim(j), rim(j + 1), rim(j + 2)]
            );
        }
    }

    #[test]
    fn circle_preserves_seams_and_uncached_resolutions() {
        for sides in [3, 7, 12, 20, 24, 28, 32, 40] {
            let original = (0..=sides).map(|i| {
                let a = i as f32 * TAU / sides as f32;
                (a.sin(), a.cos())
            });
            assert!(circle(sides).eq(original));
        }
        assert_eq!(circle(0).count(), 0);
    }

    #[test]
    fn clustering_preserves_tile_order_face_order_and_split_bounds() {
        let mut s = Scene::default();
        let limit = MESH_VERTICES / 4;
        for i in 0..=limit {
            s.floor(4., 1., 2., 2., i as f32, 0x123456);
            if i == 2 {
                // Spans multiple cells but is sorted by its centre.
                s.floor(-1., 1., 80., 2., 9., 0x123456);
            }
        }
        for _ in 0..2 {
            s.cluster();
            assert_eq!(s.parts.len(), 3);
            assert_eq!(s.bounds.len(), 3);
            assert_eq!(s.bounds[0], (vec3(-1., 9., 1.), vec3(40., 0., 1.)));
            assert_eq!(s.bounds[2], (vec3(4., limit as f32, 1.), vec3(1., 0., 1.)));
            for (m, count) in s.parts.iter().zip([1, limit, 1]) {
                assert_eq!(m.vertices.len(), count * 4);
                assert_eq!(m.indices.len(), count * 6);
                assert_eq!(m.vertices.capacity(), m.vertices.len());
                assert_eq!(m.indices.capacity(), m.indices.len());
            }
            for (i, face) in s.parts[1].vertices.as_chunks::<4>().0.iter().enumerate() {
                assert_eq!(face[0].position.y, i as f32);
            }
        }
    }

    #[test]
    fn walkers_outside_the_view_still_cast_nearby_shadows() {
        // Synthetic half space x >= 0 avoids requiring a window in unit tests.
        let mut scene = Scene::render_only();
        scene.actor_view = Some(ActorView {
            main: Frustum([(Vec4::X, Vec3::X); 6]),
            mirrors: [None, None],
            shadow: Some((Vec2::ZERO, -light::sun(0).xz())),
        });
        assert!(scene.needs_walker(Vec3::X * 90.));
        assert!(scene.needs_walker(-Vec3::X * 25.));
        assert!(!scene.needs_walker(-Vec3::X * 90.));
        scene.actor_view.as_mut().unwrap().shadow = None;
        assert!(scene.needs_walker(-Vec3::X * 3.));
        assert!(!scene.needs_walker(-Vec3::X * 25.));
        for i in 0..2 {
            scene.actor_view.as_mut().unwrap().mirrors[i] = Some(Frustum([(-Vec4::X, Vec3::X); 6]));
            assert!(scene.needs_walker(-Vec3::X * 90.));
            scene.actor_view.as_mut().unwrap().mirrors[i] = None;
        }
        scene.reset_render(0.);
        assert!(scene.needs_walker(-Vec3::X * 90.));
    }
}
