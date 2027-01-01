//! Opaque architectural panels can share a plane, e.g. masonry drawn over
//! glass. Even a perfect depth buffer cannot order those fragments reliably.
//! Cut the covered rectangles out once, before static mesh batching.
use super::*;

// Allow for rounding the same rotated plane at opposite ends of the map.
// Keep intentional millimetre reveals, offsets, and free-standing signs.
const EPS: f32 = 0.00016;

type Key = (usize, usize);
type Face = [Vertex; 4];

#[derive(Clone, Copy)]
struct Panel {
    key: Key,
    axis: usize,
    lo: Vec3,
    hi: Vec3,
}

impl Panel {
    fn new(key: Key, q: &Face) -> Option<Self> {
        // Only opaque architecture with world-space materials. Foliage,
        // cutouts, signs, gradients and custom window-strip UVs must survive.
        let [a, b, c, d] = q.map(|v| v.position);
        let wall = a.y == b.y && c.y == d.y && a.y < c.y && a.xz() == d.xz() && b.xz() == c.xz();
        let slab = a.y == b.y && a.y == c.y && a.y == d.y;
        if !(wall || slab)
            || q[0].color[3] != 255
            || !matches!(q[0].normal.w, 0. | 5. | 7. | 8. | 14. | 30.)
            || !q[0].normal.truncate().is_normalized()
        {
            return None;
        }
        let u = b - a;
        let v = d - a;
        // Ignore fine trim. Larger horizontal courses include both the
        // ceiling of a building and the underside of its roof slab.
        let limit = if wall { 0.12 } else { 1. };
        if u.length_squared() * v.length_squared() < limit * limit
            || (slab
                && (((c - d) - u).abs().max_element() > EPS
                    || u.dot(v).abs() > EPS * (u.length() + v.length())))
            || q[1..]
                .iter()
                .any(|v| v.color != q[0].color || v.normal != q[0].normal)
            || q.map(|v| v.uv) != [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y]
        {
            return None;
        }
        let lo = a.min(b).min(c).min(d);
        let hi = a.max(b).max(c).max(d);
        let axis = if slab {
            1
        } else if hi.x - lo.x >= hi.z - lo.z {
            2
        } else {
            0
        };
        Some(Self { key, axis, lo, hi })
    }
}

// Work in metres relative to the first corner. Compare all corners to
// reject crossing planes and non-aligned decoration on horizontal roofs.
fn coverage(base: &Face, cover: &Face) -> Option<Area> {
    // Identical finishes sample the same world coordinates. Splitting
    // those joins adds vertices without improving the rendered result.
    if base[0].color == cover[0].color && base[0].normal == cover[0].normal {
        return None;
    }
    let [o, b, _, d] = base.map(|v| v.position);
    let u = (b - o).normalize();
    let v = (d - o).normalize();
    let n = base[0].normal.truncate();
    let mut lo = Vec2::splat(f32::INFINITY);
    let mut hi = Vec2::splat(f32::NEG_INFINITY);
    for vertex in cover {
        let p = vertex.position - o;
        if p.dot(n).abs() > EPS {
            return None;
        }
        let xy = vec2(p.dot(u), p.dot(v));
        lo = lo.min(xy);
        hi = hi.max(xy);
    }
    if n.y.abs() > 0.5 {
        for i in [1, 3] {
            let edge = cover[i].position - cover[0].position;
            if edge.dot(u).abs().min(edge.dot(v).abs()) > EPS {
                return None;
            }
        }
    }
    Area::full(base).overlap(Area { lo, hi })
}

fn piece(mut q: Face, area: Area) -> Face {
    // World-space shaders need no new UVs. Retaining the standard corners
    // also lets the fragments share the original GPU UV buffer.
    let [a, b, c, d] = q.map(|v| v.position);
    let size = Area::full(&q).hi;
    let lo = area.lo / size;
    let hi = area.hi / size;
    for (i, vertex) in q.iter_mut().enumerate() {
        let u = if i == 0 || i == 3 { lo.x } else { hi.x };
        let v = if i < 2 { lo.y } else { hi.y };
        vertex.position = a.lerp(b, u).lerp(d.lerp(c, u), v);
    }
    q
}

#[derive(Clone, Copy)]
struct Area {
    lo: Vec2,
    hi: Vec2,
}

impl Area {
    fn full(q: &Face) -> Self {
        let [a, b, _, d] = q.map(|v| v.position);
        Self {
            lo: Vec2::ZERO,
            hi: vec2(a.distance(b), a.distance(d)),
        }
    }

    fn overlap(self, b: Self) -> Option<Self> {
        let lo = self.lo.max(b.lo);
        let hi = self.hi.min(b.hi);
        ((hi - lo).min_element() > EPS).then_some(Self { lo, hi })
    }

    fn subtract(self, cut: Self, out: &mut Vec<Self>) {
        let Some(hole) = self.overlap(cut) else {
            out.push(self);
            return;
        };
        let mut middle = self;
        for axis in 0..2 {
            let mut left = middle;
            left.hi[axis] = hole.lo[axis];
            let mut right = middle;
            right.lo[axis] = hole.hi[axis];
            if left.hi[axis] - left.lo[axis] > EPS {
                out.push(left);
            }
            if right.hi[axis] - right.lo[axis] > EPS {
                out.push(right);
            }
            middle.lo[axis] = hole.lo[axis];
            middle.hi[axis] = hole.hi[axis];
        }
    }
}

pub(super) fn trim(parts: &mut [Vec<Vertex>]) {
    let mut panels = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        for (j, q) in part.as_chunks::<4>().0.iter().enumerate() {
            if let Some(panel) = Panel::new((i, j), q) {
                panels.push(panel);
            }
        }
    }
    // Sweep the thinnest dimension. Decide precedence *before* sorting
    // into render tiles, even for panels that straddle a tile boundary.
    panels.sort_unstable_by(|a, b| {
        a.axis
            .cmp(&b.axis)
            .then_with(|| a.lo[a.axis].total_cmp(&b.lo[b.axis]))
            .then_with(|| a.key.cmp(&b.key))
    });
    let face = |(i, j): Key| &parts[i].as_chunks::<4>().0[j];
    let mut cuts = Vec::new();
    for (i, a) in panels.iter().enumerate() {
        let end = a.hi[a.axis] + EPS;
        for b in &panels[i + 1..] {
            if a.axis != b.axis || b.lo[a.axis] > end {
                break;
            }
            if (a.hi.min(b.hi) - a.lo.max(b.lo)).min_element() < -EPS {
                continue;
            }
            let first = a.key.min(b.key);
            let last = a.key.max(b.key);
            if let Some(shared) = coverage(face(first), face(last)) {
                cuts.push((first, shared));
            }
        }
    }
    drop(panels);
    // Reuse storage between faces and copy unchanged runs in bulk. The
    // input meshes retain their order, including across a mesh split.
    cuts.sort_by_key(|(key, _)| *key);
    let (mut visible, mut next) = (Vec::new(), Vec::new());
    for changes in cuts.chunk_by(|((i, _), _), ((j, _), _)| i == j) {
        let ((i, _), _) = changes[0];
        let part = &mut parts[i];
        let faces = part.as_chunks::<4>().0;
        let mut rebuilt = Vec::with_capacity(part.len());
        let mut start = 0;
        for layers in changes.chunk_by(|a, b| a.0 == b.0) {
            let ((_, j), _) = layers[0];
            rebuilt.extend_from_slice(&part[start..j * 4]);
            let q = faces[j];

            visible.clear();
            visible.push(Area::full(&q));
            for &(_, cut) in layers {
                next.clear();
                for area in visible.drain(..) {
                    area.subtract(cut, &mut next);
                }
                std::mem::swap(&mut visible, &mut next);
            }
            for &area in &visible {
                rebuilt.extend(piece(q, area));
            }
            start = (j + 1) * 4;
        }
        rebuilt.extend_from_slice(&part[start..]);
        *part = rebuilt;
    }
}
