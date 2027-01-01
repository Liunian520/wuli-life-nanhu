use super::*;
const DEPTH: f32 = 0.025;
const COVER: f32 = 0.0035;
const SPINE: f32 = 0.008;
const PAPER_DEPTH: f32 = DEPTH - 2. * COVER;

#[derive(Clone, Copy)]
pub(super) struct Book {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
}
impl Book {
    fn front(self) -> f32 {
        self.z - DEPTH * 0.5
    }
    fn left(self) -> f32 {
        self.x - self.w * 0.5
    }
    fn fore_edge(self) -> f32 {
        self.x + self.w * 0.5 - 0.004
    }
    fn page_width(self) -> f32 {
        self.w - SPINE - 0.004
    }
    fn paper_mid(self) -> f32 {
        self.left() + SPINE + self.page_width() * 0.5
    }
    fn boards(self, s: &mut Scene) {
        for side in [-1., 1.] {
            s.cube(
                self.x,
                self.y,
                self.z + side * (DEPTH - COVER) * 0.5,
                self.w,
                self.h,
                COVER,
                self.color,
            );
        }
    }
    fn pages(self, s: &mut Scene) {
        s.cube(
            self.paper_mid(),
            self.y,
            self.z,
            self.page_width(),
            self.h - 0.008,
            PAPER_DEPTH,
            0xefe3c3,
        );
    }
    fn spine(self, s: &mut Scene) {
        s.cube(
            self.left() + SPINE * 0.5,
            self.y,
            self.z,
            SPINE,
            self.h - 0.001,
            PAPER_DEPTH,
            dim_hex(self.color, 0.82),
        );
    }
    fn leaf_edges(self, s: &mut Scene) {
        let x = self.fore_edge() + 0.0002;
        let bottom = self.y - self.h * 0.5 + 0.005;
        let top = self.y + self.h * 0.5 - 0.005;
        for i in [-1., 0., 1.] {
            let z = self.z + PAPER_DEPTH * i * 0.26;
            s.face(
                [
                    vec3(x, bottom, z - 0.00045),
                    vec3(x, top, z - 0.00045),
                    vec3(x, top, z + 0.00045),
                    vec3(x, bottom, z + 0.00045),
                ],
                c(0xbdb092),
            );
        }
    }
    fn cover_mark(self, s: &mut Scene) {
        s.cube(
            self.x,
            self.y + self.h * 0.5 - 0.027,
            self.front() - 0.001,
            self.w - 0.03,
            0.008,
            0.002,
            0xf6cc74,
        );
    }
    pub(super) fn draw(self, s: &mut Scene, near: bool) {
        if !near {
            s.cube(self.x, self.y, self.z, self.w, self.h, DEPTH, self.color);
            return;
        }
        // Preserve the original outer box contribution if this Scene records solids.
        // Every new plate/paper/spine is thinner than the existing collider threshold.
        s.collider(vec3(self.x, self.y, self.z), vec3(self.w, self.h, DEPTH));
        self.boards(s);
        self.pages(s);
        self.spine(s);
        self.leaf_edges(s);
        self.cover_mark(s);
    }
    pub(super) fn label(self, s: &mut Scene) {
        // The abstract cover mark is attached to the existing front cover.
        let z = self.front();
        s.cube(
            self.x - 0.001,
            self.y + 0.047,
            z - 0.0015,
            0.118,
            0.044,
            0.003,
            0xffedc4,
        );
        for (i, w) in [0.078, 0.052].into_iter().enumerate() {
            s.cube(
                self.x,
                self.y + 0.053 - i as f32 * 0.012,
                z - 0.004,
                w,
                0.004,
                0.002,
                0x396563,
            );
        }
        s.cube(
            self.left() + 0.027,
            self.y - 0.002,
            z - 0.0025,
            0.008,
            self.h - 0.005,
            0.002,
            0xf1b85d,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOOK: Book = Book {
        x: -0.073,
        y: 1.232,
        z: -0.205,
        w: 0.202,
        h: 0.261,
        color: 0x186462,
    };
    fn points(s: &Scene) -> Vec<Vec3> {
        assert!(s.walls.is_empty());
        s.parts
            .iter()
            .flat_map(|p| p.vertices.iter().map(|v| v.position))
            .collect()
    }
    #[test]
    fn boards_enclose_original_depth_without_filling_the_paper_gap() {
        let mut s = Scene::default();
        BOOK.boards(&mut s);
        let p = points(&s);
        assert!(!p.is_empty());
        assert!(
            p.iter()
                .all(|q| (q.z - BOOK.z).abs() >= PAPER_DEPTH * 0.5 - 1e-6)
        );
        assert!(p.iter().any(|q| (q.z - BOOK.front()).abs() < 1e-6));
        assert!(p.iter().all(|q| (q.z - BOOK.z).abs() <= DEPTH * 0.5 + 1e-6));
    }
    #[test]
    fn paper_has_exposed_inset_edges_and_fits_the_cover_gap() {
        let mut s = Scene::default();
        BOOK.pages(&mut s);
        let p = points(&s);
        assert!(p.iter().all(|q| q.x >= BOOK.left() + SPINE - 1e-6
            && q.x <= BOOK.fore_edge() + 1e-6
            && (q.z - BOOK.z).abs() <= PAPER_DEPTH * 0.5 + 1e-6));
        assert!(p.iter().any(|q| (q.x - BOOK.fore_edge()).abs() < 1e-6));
    }
    #[test]
    fn bound_spine_touches_page_block_without_crossing_it() {
        let mut s = Scene::default();
        BOOK.spine(&mut s);
        let p = points(&s);
        assert!(
            p.iter()
                .all(|q| q.x >= BOOK.left() - 1e-6 && q.x <= BOOK.left() + SPINE + 1e-6)
        );
        assert!(p.iter().any(|q| (q.x - BOOK.left() - SPINE).abs() < 1e-6));
    }
    #[test]
    fn paper_lines_are_bounded_nonzero_faces_on_visible_edge() {
        let mut s = Scene::default();
        BOOK.leaf_edges(&mut s);
        let p = points(&s);
        assert_eq!(p.len(), 12);
        let (quads, remainder) = p.as_chunks::<4>();
        assert!(remainder.is_empty());
        for q in quads {
            assert!(
                q.iter()
                    .all(|v| (v.x - BOOK.fore_edge() - 0.0002).abs() < 1e-6
                        && (v.z - BOOK.z).abs() < PAPER_DEPTH * 0.5)
            );
            assert!((q[1] - q[0]).cross(q[2] - q[0]).length_squared() > 0.);
        }
    }
    #[test]
    fn cover_mark_and_label_follow_front_and_far_book_is_unchanged() {
        let mut s = Scene::default();
        BOOK.cover_mark(&mut s);
        BOOK.label(&mut s);
        assert!(
            points(&s)
                .iter()
                .all(|q| q.z <= BOOK.front() + 1e-6 && q.z >= BOOK.front() - 0.0051)
        );
        let mut far = Scene {
            solids: Some(Vec::new()),
            ..Scene::default()
        };
        BOOK.draw(&mut far, false);
        let mut old = Scene::default();
        old.cube(BOOK.x, BOOK.y, BOOK.z, BOOK.w, BOOK.h, DEPTH, BOOK.color);
        assert_eq!(points(&far), points(&old));
        let mut near = Scene {
            solids: Some(Vec::new()),
            ..Scene::default()
        };
        BOOK.draw(&mut near, true);
        assert!(points(&near).len() <= 132);
        let geometry = |s: &Scene| {
            s.solids
                .as_ref()
                .unwrap()
                .iter()
                .map(|v| (v.p, v.radius, v.axis, v.base, v.top))
                .collect::<Vec<_>>()
        };
        assert_eq!(geometry(&far), geometry(&near));
    }
}
