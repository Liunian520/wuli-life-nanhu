//! Licensed field models. See web/CREDITS.txt. The offline exporter splits
//! by rigid part and by the smaller of the WebGL and native batch limits.
use super::*;
use std::collections::HashMap;
use std::sync::OnceLock;

// Splits at UV seams and batch boundaries repeat positions and directions.
// Index each attribute independently, but only within one rigid part.
struct Point {
    pos: u16,
    normal: u16,
    tangent: u16,
    sign: u8,
    uv: Vec2,
}
struct Chunk {
    points: Vec<Point>,
    indices: Vec<u16>,
}
#[derive(Default)]
struct Part {
    id: u8,
    pos: Vec<Vec3>,
    normal: Vec<Vec3>,
    tangent: Vec<Vec3>,
    chunks: Vec<Chunk>,
}

#[derive(Default)]
struct Transformed {
    pos: Vec<Vec3>,
    normal: Vec<Vec3>,
    tangent: Vec<[u8; 3]>,
}

struct Model {
    geometry: fn() -> &'static [u8],
    atlas: fn() -> &'static [u8],
    parts: OnceLock<Vec<Part>>,
}

// Keep the asset calls literal for the public Web manifest. Resolve them
// only when the corresponding pack is available.
static MODELS: [Model; 4] = [
    Model {
        geometry: || raid_asset!("field/23.mesh.z"),
        atlas: || raid_asset!("field/23.atlas"),
        parts: OnceLock::new(),
    },
    Model {
        geometry: || raid_asset!("field/24.mesh.z"),
        atlas: || raid_asset!("field/24.atlas"),
        parts: OnceLock::new(),
    },
    Model {
        geometry: || raid_asset!("field/12.mesh.z"),
        atlas: || raid_asset!("field/12.atlas"),
        parts: OnceLock::new(),
    },
    Model {
        geometry: || raid_asset!("field/31.mesh.z"),
        atlas: || raid_asset!("field/31.atlas"),
        parts: OnceLock::new(),
    },
];
fn index(id: usize) -> Option<usize> {
    Some(match id {
        23 => 0,
        24 => 1,
        12 => 2,
        31 => 3,
        _ => return None,
    })
}
thread_local! {
    static MAPS: [std::cell::OnceCell<Texture2D>;4] = const { [const {std::cell::OnceCell::new()};4] };
    static SCRATCH: std::cell::RefCell<Transformed> = std::cell::RefCell::default();
}
fn parts(i: usize) -> &'static [Part] {
    let model = &MODELS[i];
    model.parts.get_or_init(|| decode((model.geometry)()))
}

fn pixels(i: usize) -> image::RgbaImage {
    // Decode one 512-row lossless WebP strip at a time directly into its final
    // RGBA slice. The GPU still receives one full, unmodified texture.
    let bytes = (MODELS[i].atlas)();
    assert_eq!(&bytes[..4], b"NW01");
    let width = u16::from_le_bytes([bytes[4], bytes[5]]) as u32;
    let height = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
    assert!(matches!((width, height), (1536, 3072) | (2048, 2048)));
    let mut pixels = image::RgbaImage::new(width, height);
    let mut data = &bytes[8..];
    for strip in pixels.as_mut().chunks_exact_mut(width as usize * 512 * 4) {
        let size = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let (webp, tail) = data[4..].split_at(size);
        let mut decoder = crate::packed::decoder(webp);
        assert_eq!(decoder.dimensions(), (width, 512));
        decoder.read_image(strip).expect("field texture pixels");
        data = tail;
    }
    assert!(data.is_empty());
    pixels
}

fn upload(img: image::RgbaImage) -> Texture2D {
    let tex = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw());
    tex.set_filter(FilterMode::Linear);
    tex
}

fn atlas(i: usize) -> Texture2D {
    MAPS.with(|maps| maps[i].get_or_init(|| upload(pixels(i))).clone())
}

// Only the equipped field weapon can block the first playable frame. Leave
// other weapons lazy, including the entire pack for non-sortie modes.
pub(crate) fn prepare_equipped(raid: &Raid) -> impl FnOnce() {
    let selected = raid
        .equipped_firearm
        .and_then(|kind| raid.gun_id(kind))
        .and_then(index)
        .filter(|&i| !raid.planning() && MAPS.with(|maps| maps[i].get().is_none()));
    #[cfg(not(target_arch = "wasm32"))]
    let worker = selected.and_then(|i| {
        std::thread::Builder::new()
            .name("field-model".into())
            .spawn(move || {
                parts(i);
                pixels(i)
            })
            .ok()
    });
    move || {
        let Some(i) = selected else { return };
        // Upload only on the render thread. WebGL and thread-limited hosts
        // use the same decoder during loading, after the field pack is ready.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(worker) = worker
            && let Ok(img) = worker.join()
        {
            MAPS.with(|maps| {
                maps[i].get_or_init(|| upload(img));
            });
            return;
        }
        parts(i);
        atlas(i);
    }
}

// The exporter stores each byte lane contiguously within one draw batch.
// Transpose back while decoding, without another full-size staging buffer.
fn records<const N: usize>(data: &[u8], count: usize) -> impl Iterator<Item = [u8; N]> + '_ {
    (0..count).map(move |i| std::array::from_fn(|j| data[j * count + i]))
}

// Use the exact exported bytes as keys, never quantize a second time.
fn intern<const N: usize>(
    ids: &mut HashMap<[u8; N], u16>,
    values: &mut Vec<Vec3>,
    key: [u8; N],
    value: impl FnOnce() -> Vec3,
) -> u16 {
    *ids.entry(key).or_insert_with(|| {
        let id = u16::try_from(values.len()).expect("field part index");
        values.push(value());
        id
    })
}

fn decode(compressed: &[u8]) -> Vec<Part> {
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(compressed, 2 * 1024 * 1024)
        .expect("verified field mesh");
    let mut bytes = raw.as_slice();
    let mut parts = Vec::<Part>::new();
    let mut positions = HashMap::<[u8; 6], u16>::new();
    let mut normals = HashMap::<[u8; 3], u16>::new();
    let mut tangents = HashMap::<[u8; 3], u16>::new();
    while !bytes.is_empty() {
        let id = bytes[0];
        let count = u16::from_le_bytes([bytes[1], bytes[2]]) as usize;
        let size = u16::from_le_bytes([bytes[3], bytes[4]]) as usize;
        assert!(count <= MAX_BATCH_VERTS && size <= MAX_BATCH_INDICES);
        // Future exports may exceed 64k points across multiple chunks.
        // Start another table at a chunk boundary without splitting triangles.
        if parts.last().is_none_or(|p| {
            p.id != id
                || p.pos.len().max(p.normal.len()).max(p.tangent.len()) + count
                    > u16::MAX as usize + 1
        }) {
            positions.clear();
            normals.clear();
            tangents.clear();
            parts.push(Part {
                id,
                ..Part::default()
            });
        }
        let part = parts.last_mut().unwrap();
        let (data, rest) = bytes[5..].split_at(17 * count);
        let points = records::<17>(data, count)
            .map(|v| {
                let short = |i: usize| i16::from_le_bytes([v[i], v[i + 1]]) as f32;
                let axis = |i: usize| {
                    vec3(
                        v[i] as i8 as f32,
                        v[i + 1] as i8 as f32,
                        v[i + 2] as i8 as f32,
                    ) / 127.
                };
                let coord = |i: usize| u16::from_le_bytes([v[i], v[i + 1]]) as f32 / 65535.;
                Point {
                    pos: intern(
                        &mut positions,
                        &mut part.pos,
                        v[0..6].try_into().unwrap(),
                        || vec3(short(0), short(2), short(4)) / 16000.,
                    ),
                    normal: intern(
                        &mut normals,
                        &mut part.normal,
                        v[6..9].try_into().unwrap(),
                        || axis(6),
                    ),
                    tangent: intern(
                        &mut tangents,
                        &mut part.tangent,
                        v[9..12].try_into().unwrap(),
                        || axis(9),
                    ),
                    sign: if v[12] == 1 { 255 } else { 0 },
                    uv: vec2(3. + coord(13), coord(15)),
                }
            })
            .collect();
        let (data, remainder) = rest.split_at(size * 2);
        let indices = records::<2>(data, size).map(u16::from_le_bytes).collect();
        part.chunks.push(Chunk { points, indices });
        bytes = remainder;
    }
    for part in &mut parts {
        part.pos.shrink_to_fit();
        part.normal.shrink_to_fit();
        part.tangent.shrink_to_fit();
    }
    parts
}

impl Transformed {
    fn draw(&mut self, batch: &mut VfxBatch, part: &Part, rotate: Quat, base: Vec3, scale: f32) {
        // Recompute for every pose, including magazine and bolt animation.
        // Only storage is reused between frames, never a stale transform.
        self.pos.clear();
        self.pos
            .extend(part.pos.iter().map(|&p| base + rotate * (p * scale)));
        self.normal.clear();
        self.normal.extend(part.normal.iter().map(|&n| rotate * n));
        self.tangent.clear();
        self.tangent.extend(part.tangent.iter().map(|&v| {
            let t = rotate * v * 127. + Vec3::splat(127.5);
            [t.x as u8, t.y as u8, t.z as u8]
        }));
        for chunk in &part.chunks {
            batch.reserve(chunk.points.len(), chunk.indices.len());
            let first = batch.vertices.len() as u16;
            batch.vertices.extend(chunk.points.iter().map(|p| {
                let [r, g, b] = self.tangent[p.tangent as usize];
                Vertex {
                    position: self.pos[p.pos as usize],
                    uv: p.uv,
                    color: [r, g, b, p.sign],
                    normal: self.normal[p.normal as usize].extend(0.),
                }
            }));
            batch
                .indices
                .extend(chunk.indices.iter().map(|&x| x + first));
        }
    }
}

pub(in crate::invasion::vfx) fn tip(id: usize) -> Vec3 {
    if id == 12 {
        vec3(0., 0.055, -0.641)
    } else {
        muzzle(id)
    }
}

pub(in crate::invasion::vfx) fn draw(
    batch: &mut VfxBatch,
    pose: &WeaponPose,
    id: usize,
    load: Option<ReloadMotion>,
    bolt: &sniper::BoltPose,
) {
    let Some(i) = index(id) else {
        return paint(batch, pose, id, load);
    };
    let parts = parts(i);
    let live = batch.texture.is_some();
    batch.flush();
    let previous = if live {
        batch.texture.replace(atlas(i))
    } else {
        None
    };
    let rest = magazine(id, None);
    let mag = magazine(id, load);
    let turn = Quat::from_rotation_x(mag.angle - rest.angle);
    let pivot = vec3(0., 0.056, 0.089);
    let lift = Quat::from_rotation_z(bolt.lift * 0.95);
    let moves = [
        (Quat::IDENTITY, Vec3::ZERO),
        (turn, (mag.center - turn * rest.center) * 0.001),
        (Quat::IDENTITY, Vec3::Z * (0.123 * load.map_or(0., rack))),
        (lift, pivot - lift * pivot + Vec3::Z * (0.133 * bolt.slide)),
        (
            Quat::IDENTITY,
            -Vec3::Y * (0.007 * load.map_or(0., release)),
        ),
    ];
    SCRATCH.with_borrow_mut(|scratch| {
        for part in parts {
            let (spin, delta) = moves[part.id as usize];
            let rotate = pose.rot * spin;
            let base = pose.origin + pose.rot * (delta * pose.scale);
            scratch.draw(batch, part, rotate, base, pose.scale);
        }
    });
    batch.flush();
    batch.texture = previous;
}

// The menu uses its own projection and vertex lighting, with the same UV set.
pub(in crate::invasion::vfx) fn studio(id: usize, meshes: &mut [Mesh]) {
    let Some(i) = index(id) else { return };
    let map = atlas(i);
    for mesh in meshes {
        mesh.texture = Some(map.clone());
        for v in &mut mesh.vertices {
            v.uv.x -= 3.;
            v.color = [255; 4];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_campus_does_not_need_the_field_pack_or_graphics_context() {
        let game = Game::default();
        prepare_equipped(&game.raid)();
    }

    #[test]
    fn indexed_parts_match_the_original_per_vertex_transform() {
        let mut scratch = Transformed::default();
        for model in &MODELS {
            let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(
                (model.geometry)(),
                2 * 1024 * 1024,
            )
            .unwrap();
            let mut bytes = raw.as_slice();
            for part in model.parts.get_or_init(|| decode((model.geometry)())) {
                let rot =
                    Quat::from_rotation_y(-0.72) * Quat::from_rotation_x(part.id as f32 * 0.31);
                let base = vec3(1.2, -0.35, 3.);
                let scale = 0.82;
                let mut batch = VfxBatch::new_collector(None);
                scratch.draw(&mut batch, part, rot, base, scale);
                let mut output = batch
                    .finish_collected()
                    .into_iter()
                    .flat_map(|m| m.vertices);
                for chunk in &part.chunks {
                    assert_eq!(bytes[0], part.id);
                    let n = u16::from_le_bytes([bytes[1], bytes[2]]) as usize;
                    let m = u16::from_le_bytes([bytes[3], bytes[4]]) as usize;
                    assert_eq!((n, m), (chunk.points.len(), chunk.indices.len()));
                    let (data, rest) = bytes[5..].split_at(n * 17);
                    for v in records::<17>(data, n) {
                        let short = |i: usize| i16::from_le_bytes([v[i], v[i + 1]]) as f32;
                        let coord = |i: usize| u16::from_le_bytes([v[i], v[i + 1]]) as f32 / 65535.;
                        let axis = |i: usize| {
                            Vec3::from_array(std::array::from_fn(|j| v[i + j] as i8 as f32)) / 127.
                        };
                        let pos = vec3(short(0), short(2), short(4)) / 16000.;
                        let t = rot * axis(9) * 127. + Vec3::splat(127.5);
                        let actual = output.next().unwrap();
                        assert_eq!(actual.position, base + rot * (pos * scale));
                        assert_eq!(actual.normal, (rot * axis(6)).extend(0.));
                        assert_eq!(actual.uv, vec2(3. + coord(13), coord(15)));
                        assert_eq!(
                            actual.color,
                            [
                                t.x as u8,
                                t.y as u8,
                                t.z as u8,
                                if v[12] == 1 { 255 } else { 0 }
                            ]
                        );
                    }
                    let (indices, tail) = rest.split_at(m * 2);
                    assert!(
                        records::<2>(indices, m)
                            .map(u16::from_le_bytes)
                            .eq(chunk.indices.iter().copied())
                    );
                    bytes = tail;
                }
                assert!(output.next().is_none());
            }
            assert!(bytes.is_empty());
        }
    }

    #[test]
    fn field_mesh_partitions_keep_indices_maps_and_muzzle() {
        for id in [23, 24, 12, 31] {
            let pose = WeaponPose {
                origin: Vec3::ZERO,
                rot: Quat::IDENTITY,
                scale: 1.,
                grip_l: Vec3::ZERO,
                grip_r: Vec3::ZERO,
                optic: None,
                pump_slide: 0.,
                muzzle: tip(id),
            };
            for empty in [false, true] {
                let mut m = ReloadMotion::new(id, empty);
                for fraction in [0., 0.43, 1.] {
                    m.elapsed = m.duration * fraction;
                    let mut batch = VfxBatch::new_collector(None);
                    draw(&mut batch, &pose, id, Some(m), &sniper::BoltPose::default());
                    let meshes = batch.finish_collected();
                    assert!(meshes.len() > 1);
                    let mut near = f32::MAX;
                    for mesh in meshes {
                        assert!(
                            mesh.vertices.len() <= MAX_BATCH_VERTS
                                && mesh.indices.len() <= MAX_BATCH_INDICES
                        );
                        assert!(
                            mesh.indices
                                .iter()
                                .all(|&ix| (ix as usize) < mesh.vertices.len())
                        );
                        for v in mesh.vertices {
                            assert!(v.position.is_finite() && v.normal.is_finite());
                            assert!((3.0..=4.).contains(&v.uv.x) && (0.0..=0.5).contains(&v.uv.y));
                            near = near.min(v.position.distance(pose.muzzle));
                        }
                    }
                    assert!(near < 0.03, "gun {id} muzzle {near}");
                }
            }
        }
    }

    // Baseline hashes are the decoded RGBA planes and original interleaved
    // mesh streams from the approved four-gun build, before repacking.
    #[test]
    fn lossless_field_assets_match_original_pixels_and_meshes() {
        use crate::update::sha256_bytes;
        for (id, rgba, mesh) in [
            (
                23,
                "deb01f76211bc79bd3eba1428a2d961215e1a2e7f7620311c5942046b5d9f4d0",
                "3a6c295dd391b586c5a8796adfac9ae3a5ab0ec74652cc99d56009bbbc43c533",
            ),
            (
                24,
                "bdd0e5a5f72cee863bd83836025680ad91dd01a80749f0f03224513d96d85bb3",
                "6581b33017d4278539533e5dcac5d8512790dfed317fd970bce09152958002d2",
            ),
            (
                12,
                "fc6165999cd695e7479c62ccfa12f623d096867560ffef95ed097dd511e5c6ed",
                "d6d84d0a864ba98ecba1b49454bbd0f5122a7825a81033c01b87cc60ac02a2d2",
            ),
            (
                31,
                "7b027625c6fae81283ea2d8458b6089e04c28c19858eb727854e2730221e3c8b",
                "16eb0e0ccadedd847fc84e720fef49d5301bed852e33fd71558678f65a740736",
            ),
        ] {
            let i = index(id).unwrap();
            let model = &MODELS[i];
            assert_eq!(sha256_bytes(&pixels(i)), rgba, "texture {id}");
            let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(
                (model.geometry)(),
                2 * 1024 * 1024,
            )
            .unwrap();
            let mut bytes = raw.as_slice();
            let mut original = Vec::new();
            while !bytes.is_empty() {
                let count = u16::from_le_bytes([bytes[1], bytes[2]]) as usize;
                let size = u16::from_le_bytes([bytes[3], bytes[4]]) as usize;
                original.extend_from_slice(&bytes[..5]);
                let (points, rest) = bytes[5..].split_at(17 * count);
                let (indices, tail) = rest.split_at(2 * size);
                original.extend(records::<17>(points, count).flatten());
                original.extend(records::<2>(indices, size).flatten());
                bytes = tail;
            }
            assert_eq!(sha256_bytes(&original), mesh, "geometry {id}");
        }
    }
}
