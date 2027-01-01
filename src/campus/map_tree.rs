//! Render the same hexagonal map symbols without per-tree heap allocation.
//! A CPU-only scratch mesh is re-used by the one render thread. Macroquad's
//! draw_mesh copies vertices/indices into QuadGl's batch buffers immediately.
use super::*;
use std::cell::RefCell;

const SIDES: usize = 6;
const COLOR: u32 = 0x5e874e;
const INDICES: [u16; 18] = [0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 5, 0, 5, 6, 0, 6, 7];

fn new_mesh() -> Mesh {
    let color = c(COLOR);
    let mut vertices = Vec::with_capacity(SIDES + 2);
    vertices.push(Vertex::new(0., 0., 0., 0., 0., color));
    for i in 0..=SIDES {
        // Same arithmetic and seam endpoint as Macroquad draw_poly(_,_,6,_,0,_).
        let angle = i as f32 / SIDES as f32 * PI * 2. + 0.;
        let (rx, ry) = (angle.cos(), angle.sin());
        vertices.push(Vertex::new(rx, ry, 0., rx, ry, color));
    }
    Mesh {
        vertices,
        indices: INDICES.to_vec(),
        texture: None,
    }
}

fn move_mesh(mesh: &mut Mesh, center: Vec2, radius: f32) {
    mesh.vertices[0].position = center.extend(0.);
    for vertex in &mut mesh.vertices[1..] {
        // UV stores the unit direction, unchanged by previous draws.
        let (rx, ry) = (vertex.uv.x, vertex.uv.y);
        vertex.position = vec3(center.x + radius * rx, center.y + radius * ry, 0.);
    }
}

thread_local! {
    static TREE_MESH: RefCell<Mesh> = RefCell::new(new_mesh());
}

pub(super) fn draw(center: Vec2, radius: f32) {
    TREE_MESH.with(|scratch| {
        let mut mesh = scratch.borrow_mut();
        move_mesh(&mut mesh, center, radius);
        draw_mesh(&mesh);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy(center: Vec2, radius: f32) -> Mesh {
        let color = c(COLOR);
        let mut vertices = vec![Vertex::new(center.x, center.y, 0., 0., 0., color)];
        let mut indices = Vec::new();
        for i in 0..=6 {
            let angle = i as f32 / 6. * PI * 2. + 0.;
            let rx = angle.cos();
            let ry = angle.sin();
            vertices.push(Vertex::new(
                center.x + radius * rx,
                center.y + radius * ry,
                0.,
                rx,
                ry,
                color,
            ));
            if i != 6 {
                indices.extend([0, i as u16 + 1, i as u16 + 2]);
            }
        }
        Mesh {
            vertices,
            indices,
            texture: None,
        }
    }

    #[test]
    fn map_tree_scratch_matches_legacy_without_reallocation() {
        let mut scratch = new_mesh();
        let vertices = scratch.vertices.as_ptr();
        let indices = scratch.indices.as_ptr();
        for (center, radius) in [
            (vec2(0., 0.), 0.75),
            (vec2(71.25, -53.7), 4.8),
            (vec2(-8., 124.), 2.),
        ] {
            move_mesh(&mut scratch, center, radius);
            let reference = legacy(center, radius);
            assert_eq!(scratch.indices, reference.indices);
            assert_eq!(scratch.vertices.len(), reference.vertices.len());
            assert!(scratch.texture.is_none());
            for (a, b) in scratch.vertices.iter().zip(reference.vertices) {
                assert_eq!(a.position, b.position);
                assert_eq!(a.uv, b.uv);
                assert_eq!(a.color, b.color);
                assert_eq!(a.normal, b.normal);
            }
            assert_eq!(scratch.vertices.as_ptr(), vertices);
            assert_eq!(scratch.indices.as_ptr(), indices);
        }
    }
}
