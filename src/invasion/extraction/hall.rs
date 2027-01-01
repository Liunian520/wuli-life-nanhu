//! A single indoor encounter on the same deck and clock as the open world.
use super::*;
use library::{CENTER as ORIGIN, DECK, DOOR};
use mini_walls::Grid;

// Keep the plaza's full wave budget. Crossing the threshold never removes
// a living actor or reuses its id.
const CAST: [(f32, f32); 3] = [(0., -14.), (-2.4, 0.), (2.4, 14.)];
pub(in crate::invasion) const ACTOR_CAP: usize = SORTIE_CAP + CAST.len();
const HALF_WIDTH: f32 = library::WING_EDGE;
const CEILING: f32 = DECK + 20.;

const APRON_HALF: f32 = 52.5;

pub(super) fn inside(p: Vec2) -> bool {
    library::inside(p - ORIGIN)
}

pub(in crate::invasion) fn floor(p: Vec2) -> f32 {
    let local = p - ORIGIN;
    if inside(p)
        || (local.x.abs() <= APRON_HALF && (-library::APRON..=-DOOR + 0.1).contains(&local.y))
    {
        DECK
    } else {
        approach::stair_height(p).unwrap_or_else(|| ground(p))
    }
}

pub(super) struct Hall {
    pub(super) grid: Grid,
    fixtures: Vec<(Vec3, Vec3)>,
    north_contacts: Vec<traversal::Solid>,
    visited: bool,
}

impl Sortie {
    pub(super) fn pickup_clear(&self, from: Vec2, to: Vec2, outdoor: Option<&Grid>) -> bool {
        // Patrol grids seal the entire podium outdoors and the doorway indoors.
        // On the way in, check the actual railings, columns and open door panes.
        let north = |p: Vec2| {
            let q = p - ORIGIN;
            q.x.abs() <= APRON_HALF && (-library::STAIR_END..=-DOOR + PICKUP_RADIUS).contains(&q.y)
        };
        if let Some(hall) = &self.hall
            && (north(from) || north(to))
        {
            let feet = floor(from).max(floor(to));
            return !hall
                .north_contacts
                .iter()
                .any(|s| s.between(from, to, feet));
        }
        self.indoor_grid(to)
            .or(outdoor)
            .is_none_or(|g| g.can_hit(from, to))
    }

    pub(in crate::invasion) fn indoor_grid(&self, p: Vec2) -> Option<&Grid> {
        self.hall.as_ref().filter(|_| inside(p)).map(|h| &h.grid)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Game {
    // Rebuild from the same drop on every pass. A survey renders each camera
    // twice; neither pass should inherit enemies or loot from the previous one.
    pub(super) fn hall_photo(&mut self, idx: usize, scene: &Scene) {
        self.start_extraction_at(2);
        self.step_insertion(0., scene, true);
        let (p, yaw, pitch) = match idx {
            0 => (pt(-3.6, -44.2), PI - 0.32, -0.13),
            1 => (pt(-0.72, -30.7), PI - 0.07, 0.026),
            2 => (pt(1.45, -18.7), PI + 0.11, -0.21),
            3 => (pt(0.85, -16.85), PI + 0.10, 0.31),
            4 => (pt(-2.8, 17.45), 0.14, 0.12),
            _ => (pt(-0.8, -26.2), 0.055, -0.015),
        };
        self.p = ORIGIN + p;
        self.h = DECK + if idx == 4 { 5.1 } else { 0. };
        self.face = yaw;
        self.yaw = yaw;
        self.head_pitch = pitch - 0.06;
        self.pitch = pitch;
        let r = &mut self.raid;
        if idx > 0 {
            r.player = ORIGIN + pt(0., -31.);
            r.player_h = DECK;
            r.enter_hall();
        }
        // Show the first pack before it is collected, its value on the
        // gallery, and the active exit indicators on the return trip.
        let kills = match idx {
            3 | 4 => 1,
            5 => CAST.len(),
            _ => 0,
        };
        for &(x, z) in &CAST[..kills] {
            let pos = ORIGIN + pt(x, z);
            if let Some(i) = r.mini_frogs.iter().position(|f| f.pos == pos) {
                r.damage_mini_frog(i, 500.);
                if idx >= 4 {
                    r.player = pos;
                    r.collect_sortie();
                }
            }
        }
        r.bursts.clear();
        r.particles.clear();
        r.hit_flash = 0.;
        r.player = self.p;
        r.player_h = self.h;
        r.player_eye_h = self.h + self.motion.head_height();
        let run = r.sortie.as_mut().unwrap();
        run.remaining -= [24., 27., 30., 32., 43., 62.][idx];
        if !matches!(idx, 1 | 3) {
            run.notice_time = 0.;
        }
    }
}

impl Raid {
    pub(in crate::invasion) fn prepare_hall(&mut self, scene: &Scene) {
        let Some(run) = &mut self.sortie else { return };
        let mut barriers = Scene::default();
        let mut fixtures = Vec::new();
        let mut north_contacts = Vec::new();
        // Both sortie modes lock the sliding doors fully open.
        library::Library {
            open: true,
            slide: 1.,
            ..Default::default()
        }
        .contacts(&mut north_contacts);
        // Use the same solid slices as pedestrian collision. Keep their
        // vertical extent for aim and impacts; only low obstacles affect hops.
        for &s in scene.solids.as_deref().unwrap_or_default() {
            let q = s.p - ORIGIN;
            let d = q.abs() - s.radius;
            // Include a pickup radius beyond the approach at either end.
            if d.x <= APRON_HALF + PICKUP_RADIUS
                && q.y + s.radius.y >= -library::STAIR_END - PICKUP_RADIUS
                && q.y - s.radius.y <= -DOOR + 2. * PICKUP_RADIUS
                && s.top > 0.
                && s.base < DECK + 2.
            {
                north_contacts.push(s);
            }
            if d.x > HALF_WIDTH + 1.
                || d.y > library::APRON
                || s.top < DECK - 0.01
                || s.base > CEILING
            {
                continue;
            }
            let start = barriers.walls.len();
            s.guard_wall(&mut barriers);
            for b in &barriers.walls[start..] {
                fixtures.push((xyz(b.p - b.r, s.base), xyz(b.p + b.r, s.top)));
            }
            if s.top <= DECK + 0.2 || s.base >= DECK + 1.05 {
                barriers.walls.truncate(start);
            }
        }
        // Patrol boundaries belong only to the frogs' 2D navigation layer.
        // The player and projectiles still cross the actual open doors.
        for sign in [-1., 1.] {
            barriers.wall(ORIGIN.x, ORIGIN.y + sign * DOOR, 2. * HALF_WIDTH, 0.1);
            barriers.wall(ORIGIN.x + sign * HALF_WIDTH, ORIGIN.y, 0.1, 2. * DOOR);
        }
        run.hall = Some(Hall {
            grid: Grid::from_walls(&barriers.walls),
            fixtures,
            north_contacts,
            visited: false,
        });
    }

    pub(super) fn enter_hall(&mut self) {
        if !inside(self.player) || !(DECK - 0.2..DECK + 3.).contains(&self.player_h) {
            return;
        }
        let Some(hall) = self.sortie.as_mut().and_then(|s| s.hall.as_mut()) else {
            return;
        };
        if hall.visited {
            return;
        }
        hall.visited = true;
        for (x, z) in CAST {
            self.try_sortie_spawn(ORIGIN + pt(x, z), false, false);
        }
        self.sortie.as_mut().unwrap().notify("图书馆 · 奶蛙出现");
    }

    // The landmark's coarse cylinder is still used by the original raid
    // and the upper storeys. The walkable interior uses the scene boxes.
    pub(in crate::invasion) fn hall_volume(&self, p: Vec3) -> bool {
        self.sortie.as_ref().is_some_and(|run| run.hall.is_some())
            && (p.x - ORIGIN.x).abs() < HALF_WIDTH
            && (DECK..=CEILING).contains(&p.y)
    }

    pub(in crate::invasion) fn hall_hit(&self, a: Vec3, b: Vec3) -> Option<Vec3> {
        // Shorten the segment to the first outdoor impact. The hall can
        // replace it only when a fixture is closer to the origin.
        let cover = self.cover_hit(a, b);
        let Some(hall) = self.sortie.as_ref().and_then(|s| s.hall.as_ref()) else {
            return cover;
        };
        let b = cover.unwrap_or(b);
        if a.y.max(b.y) < DECK
            || a.y.min(b.y) > CEILING
            || !segment_hits_aabb(a.xz(), b.xz(), ORIGIN, pt(HALF_WIDTH + 1., library::APRON))
        {
            return cover;
        }
        first_box_hit(a, b, hall.fixtures.iter().copied()).or(cover)
    }
}

pub(super) fn first_box_hit(
    a: Vec3,
    b: Vec3,
    boxes: impl IntoIterator<Item = (Vec3, Vec3)>,
) -> Option<Vec3> {
    let d = b - a;
    let mut nearest = 1.0f32;
    let mut hit = None;
    'fixture: for (lo, hi) in boxes {
        let (mut enter, mut exit) = (0.0f32, nearest);
        for i in 0..3 {
            if d[i].abs() < 1e-6 {
                if a[i] < lo[i] || a[i] > hi[i] {
                    continue 'fixture;
                }
            } else {
                let u = (lo[i] - a[i]) / d[i];
                let v = (hi[i] - a[i]) / d[i];
                enter = enter.max(u.min(v));
                exit = exit.min(u.max(v));
                if enter > exit {
                    continue 'fixture;
                }
            }
        }
        nearest = enter;
        hit = Some(a + d * enter);
    }
    hit
}
