//! Read the visible top layer under a foot, including slopes, planted
//! islands, and bridges. Only probe the clustered static mesh on a beat.
use crate::{Scene, Vec2, Vec3, library};
use macroquad::prelude::Vec3Swizzles;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Floor {
    Paving,
    Asphalt,
    Tile,
    Grass,
    Court,
}

// The same two triangles and winding-independent edges as Scene::quad.
fn height(p: Vec2, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (u, v, w) = (b.xz() - a.xz(), c.xz() - a.xz(), p - a.xz());
    let det = u.perp_dot(v);
    if det.abs() < 0.00001 {
        return None;
    }
    let r = w.perp_dot(v) / det;
    let s = u.perp_dot(w) / det;
    (r >= -0.00001 && s >= -0.00001 && r + s <= 1.00001)
        .then_some(a.y + r * (b.y - a.y) + s * (c.y - a.y))
}

fn material(kind: f32, [r, g, b, _]: [u8; 4]) -> Option<Floor> {
    match kind {
        2. | 25. => Some(Floor::Grass),
        3. | 3.25 => Some(Floor::Asphalt),
        // Courts have no shader material. Read their original, unlit
        // swatches (sports/field, sports/hui, life::exercise, Zhiyuan).
        0. => match u32::from_be_bytes([0, r, g, b]) {
            0x618346 | 0x6b8e4b | 0x3d7748 | 0x50884d | 0x558060 => Some(Floor::Grass),
            0xb25347 | 0x25806b | 0xb06148 | 0x476798 | 0x3d9587 | 0xb9574d | 0xd5b48c
            | 0x55a3c3 | 0x345891 | 0x448369 | 0x418472 => Some(Floor::Court),
            // Field lines and centre spots do not make a separate floor.
            0xf4eee4 | 0xe6c9af | 0xf1f2e8 | 0xe0ded0 | 0xece5d6 => None,
            _ => Some(Floor::Paving),
        },
        _ => Some(Floor::Paving),
    }
}

pub(super) fn probe(scene: &Scene, p: Vec2, h: f32, rain: f32) -> (Floor, f32) {
    if h < library::HEIGHT && library::inside(p - library::CENTER) {
        return (Floor::Tile, 0.);
    }
    let mut wet = rain;
    let mut floor = Floor::Paving;
    let mut top = h - 0.18;
    for (mesh, &(mid, size)) in scene.parts.iter().zip(&scene.bounds) {
        if (p.x - mid.x).abs() > size.x + 0.001
            || (p.y - mid.z).abs() > size.z + 0.001
            || mid.y + size.y < top
            || (wet <= 0. && mid.y - size.y > h + 0.16)
        {
            continue;
        }
        for face in mesh.vertices.as_chunks::<4>().0 {
            let first = &face[0];
            if first.normal.y.abs() < 0.55 {
                continue;
            }
            let [a, b, c, d] = face.each_ref().map(|v| v.position);
            if p.x < a.x.min(b.x).min(c.x).min(d.x)
                || p.x > a.x.max(b.x).max(c.x).max(d.x)
                || p.y < a.z.min(b.z).min(c.z).min(d.z)
                || p.y > a.z.max(b.z).max(c.z).max(d.z)
            {
                continue;
            }
            let Some(y) = height(p, a, b, c).or_else(|| height(p, a, c, d)) else {
                continue;
            };
            if wet > 0. && y > h + 1.7 && (c - a).xz().length_squared() > 1. {
                wet = 0.;
            }
            if y >= top
                && y <= h + 0.16
                && let Some(layer) = material(first.normal.w, first.color)
            {
                top = y;
                floor = layer;
            }
        }
    }
    (floor, wet)
}
