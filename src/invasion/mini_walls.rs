//! Ground-level barriers shared by spawn, pursuit, pounce and melee.
use super::*;

const TILE: f32 = 16.;
const PADDING: f32 = 3.;
const COLS: usize = ((CAMPUS_MAX.x - CAMPUS_MIN.x) / TILE) as usize + 1;
const ROWS: usize = ((CAMPUS_MAX.y - CAMPUS_MIN.y) / TILE) as usize + 1;

fn tile(pos: Vec2) -> (usize, usize) {
    let v = (clamp_campus(pos) - CAMPUS_MIN) / TILE;
    (v.x as usize, v.y as usize)
}

pub(super) fn radius(elite: bool) -> f32 {
    if elite { 0.62 } else { 0.48 }
}

pub(super) struct Grid(Vec<Vec<Block>>);

impl Grid {
    pub(super) fn bake(scene: &Scene, defending: bool) -> Self {
        let mut barriers = Scene::default();
        barriers.walls.extend_from_slice(&scene.walls);
        for &solid in scene.solids.as_deref().unwrap_or_default() {
            let h = ground(solid.p);
            if solid.top > h + 0.25 && solid.base < h + 1.0 {
                solid.guard_wall(&mut barriers);
            }
        }
        if defending {
            for solid in extraction::barricades() {
                solid.guard_wall(&mut barriers);
            }
        }
        Self::from_walls(&barriers.walls)
    }

    pub(super) fn from_walls(walls: &[Block]) -> Self {
        Self::padded(walls, PADDING)
    }
    pub(super) fn padded(walls: &[Block], padding: f32) -> Self {
        let mut cells = vec![Vec::new(); COLS * ROWS];
        for &b in walls {
            let extent = b.r + Vec2::splat(padding);
            let (x0, y0) = tile(b.p - extent);
            let (x1, y1) = tile(b.p + extent);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    cells[y * COLS + x].push(b);
                }
            }
        }
        Self(cells)
    }

    pub(super) fn near(&self, p: Vec2) -> &[Block] {
        let (x, y) = tile(p);
        &self.0[y * COLS + x]
    }

    // Each midpoint owns at least radius + 2 metres of tile overlap.
    // Sampling would miss thin walls. Test the full segment within each tile.
    pub(super) fn line(&self, p: Vec2, q: Vec2, r: f32) -> bool {
        let n = ((q - p).abs().max_element() * 0.25).ceil().max(1.) as usize;
        let step = (q - p) / n as f32;
        let mut a = p;
        for i in 1..=n {
            let b = if i == n { q } else { p + step * (i as f32) };
            if !clear_segment(self.near((a + b) * 0.5), a, b, r) {
                return false;
            }
            a = b;
        }
        true
    }
    pub(super) fn can_hit(&self, p: Vec2, q: Vec2) -> bool {
        clear_segment(self.near(p), p, q, 0.04)
    }

    pub(super) fn spawn(&self, p: Vec2, elite: bool) -> Option<Vec2> {
        let free = |q| clear(self.near(q), q, radius(elite));
        if free(p) {
            return Some(p);
        }
        for ring in 1..=32 {
            for ray in 0..16 {
                let q = clamp_campus(p + Vec2::from_angle(ray as f32 * TAU / 16.) * ring as f32);
                if free(q) {
                    return Some(q);
                }
            }
        }
        None
    }

    pub(super) fn advance(&self, f: &MiniFrog, delta: Vec2) -> Vec2 {
        self.move_actor(f.pos, delta, radius(f.elite), f.id)
    }
    pub(super) fn displace(&self, mut p: Vec2, delta: Vec2) -> Vec2 {
        let steps = delta.length().ceil().max(1.) as usize;
        for _ in 0..steps {
            p = slide(self.near(p), p, delta / steps as f32, 0.30);
        }
        p
    }
    pub(super) fn move_actor(&self, mut p: Vec2, delta: Vec2, radius: f32, id: u32) -> Vec2 {
        // Each sweep stays inside the tile padding, even after a long frame.
        let steps = delta.length().ceil().max(1.) as usize;

        for _ in 0..steps {
            let w = self.near(p);
            let d = clamp_campus(p + delta / steps as f32) - p;
            if clear_segment(w, p, p + d, radius) {
                p += d;
                continue;
            }
            let next = slide(w, p, d, radius);
            if next.distance_squared(p) < d.length_squared() * 0.16 {
                // A head-on collision needs a consistent side until the corner clears.
                let tangent = if d.x.abs() > d.y.abs() {
                    Vec2::Y
                } else {
                    Vec2::X
                };
                let along = tangent * d.length() * if id.is_multiple_of(2) { 1. } else { -1. };
                let side = slide(w, p, along, radius);
                p = if side == p {
                    slide(w, p, -along, radius)
                } else {
                    side
                };
            } else {
                p = next;
            }
            p = clamp_campus(p);
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_campus_waves_stay_clear_at_the_lowest_frame_rate() {
        let scene = world();
        let grid = Grid::bake(&scene, false);
        let mut raid = Raid {
            mini_walls: Some(grid),
            ..Default::default()
        };
        raid.spawn_mini_frogs(5, false);
        raid.spawn_mini_frogs(4, true);
        for _ in 0..60 {
            raid.step_minions(1. / 13., 1., 120);
            assert_eq!(raid.mini_frogs.len(), MAX_MINIS);
            for f in &raid.mini_frogs {
                let w = raid.mini_walls.as_ref().unwrap().near(f.pos);
                assert!(clear(w, f.pos, radius(f.elite)));
            }
        }
    }

    #[test]
    fn thin_barriers_block_pounces_melee_and_spawns_at_tile_edges() {
        let mut scene = Scene::stage();
        let p = pt(0., -2.);
        scene.collider(xyz(p, ground(p) + 0.6), vec3(0.04, 1.2, 30.));
        let grid = Grid::bake(&scene, false);
        for elite in [false, true] {
            assert!(!grid.can_hit(p - Vec2::X * 0.75, p + Vec2::X * 0.75));
            assert!(grid.spawn(p, elite).unwrap().x.abs() > radius(elite));
            let mut raid = Raid::default();
            raid.spawn_mini_frogs(1, elite);
            let f = &mut raid.mini_frogs[0];
            f.pos = p - Vec2::X * 5.;
            f.pos = grid.advance(f, Vec2::X * 10.);
            assert!(f.pos.x <= -radius(elite));
        }
    }

    #[test]
    fn blocked_melee_and_chase_resume_around_the_end_of_a_wall() {
        let mut raid = Raid::default();
        raid.spawn_mini_frogs(1, true);
        let p = raid.player - Vec2::X * 0.7;
        let b = Block { p, r: pt(0.02, 1.) };
        raid.mini_walls = Some(Grid::from_walls(&[b]));
        raid.mini_frogs[0].pos = p - Vec2::X * 0.7;
        raid.mini_frogs[0].attack_cd = 0.;
        let health = (raid.life, raid.armor);
        raid.step_minions(0.01, 0., 120);
        assert_eq!(health, (raid.life, raid.armor));
        raid.player += Vec2::X * 7.;
        for _ in 0..50 {
            raid.step_minions(1. / 13., 1., 120);
            assert!(!b.hit(raid.mini_frogs[0].pos, radius(true)));
        }
        assert!(raid.mini_frogs[0].pos.x > p.x + 2.);
    }
}
