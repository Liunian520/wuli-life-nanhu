//! Boxue Square encounters. Only this mode replenishes the field from
//! fixed positions; the original raid keeps its boss-driven spawn rules.
use super::*;

// The first three targets also anchor the opening shot and pickup preview.
// The two lateral frogs in the front rank stay behind the first target's
// engagement distance and leave the line to the dropped pack open.
const OPENING: [(f32, f32, bool); 18] = [
    (0., -136., false),
    (-10., -116., false),
    (11., -114., false),
    (-23., -100., true),
    (23., -99., false),
    (5., -86., true),
    (-17., -122., false),
    (3., -118., true),
    (20., -122., false),
    (-12., -138., false),
    (12., -138., false),
    (-21., -130., false),
    (21., -130., false),
    (-29., -111., true),
    (-6., -105., false),
    (8., -106., false),
    (-12., -100., false),
    (24., -77., false),
];

#[derive(Default)]
pub(super) struct Waves {
    elapsed: f32,
    previous_kills: usize,
    cursor: usize,
    batch: usize,
}

pub(in crate::invasion) fn alert_radius(f: &MiniFrog) -> f32 {
    // Only the lead runner can engage from range. Injured frogs are handled by
    // step_minions; the smaller radius here applies only to idle frogs.
    if f.id == 1 {
        32.
    } else if f.elite {
        15.
    } else if f.id > OPENING.len() as u32 && f.id.is_multiple_of(5) {
        29.
    } else {
        17.
    }
}

impl Raid {
    pub(in crate::invasion) fn populate_sortie(&mut self) {
        if self.sortie.is_none() || !self.mini_frogs.is_empty() {
            return;
        }
        if self.defending() {
            self.occupy_library();
            return;
        }
        for (x, z, elite) in OPENING {
            self.try_sortie_spawn(pt(x, z), elite, false);
        }
    }

    pub(super) fn try_sortie_spawn(&mut self, pos: Vec2, elite: bool, reinforcement: bool) -> bool {
        let indoor = self.sortie.as_ref().and_then(|s| s.indoor_grid(pos));
        let Some(grid) = indoor.or(self.mini_walls.as_ref()) else {
            return false;
        };
        let radius = mini_walls::radius(elite);
        let cap = if indoor.is_some() {
            ACTOR_CAP
        } else {
            SORTIE_CAP
        };
        // Reject a blocked slot instead of pushing a spawn through a wall.
        if self.mini_frogs.len() >= cap
            || !clear(grid.near(pos), pos, radius)
            || self
                .mini_frogs
                .iter()
                .any(|f| f.pos.distance_squared(pos) < 7. * 7.)
            || SUPPLIES.iter().any(|p| p.distance_squared(pos) < 4. * 4.)
        {
            return false;
        }
        let to_player = self.player - pos;
        if reinforcement {
            let distance = to_player.length();
            if distance < 26.
                || (distance < 42. && dir(self.player_yaw).dot(-to_player) > distance * 0.55)
                || !grid.line(pos, pt(0., -125.), radius)
            {
                return false;
            }
        }
        let id = self.next_entity_id;
        let hp = if elite { 165. } else { 60. };
        let frog = MiniFrog {
            student: usize::MAX,
            id,
            pos,
            y: 0.,
            yaw: (-to_player.x).atan2(to_player.y),
            hp,
            max_hp: hp,
            hop_phase: (id - 1) as f32 * 1.7,
            attack_cd: 1.,
            elite,
            hit_flash: 0.,
        };
        let buffer = EXIT_RADIUS + alert_radius(&frog) + 1.;
        if EXITS
            .iter()
            .any(|p| p.distance_squared(pos) < buffer * buffer)
        {
            return false;
        }
        self.next_entity_id += 1;
        self.mini_frogs.push(frog);
        true
    }

    pub(super) fn reinforce(&mut self, dt: f32) {
        if self.finished() || self.life <= 0. || self.mini_walls.is_none() {
            return;
        }
        let Some(run) = self.sortie.as_mut() else {
            return;
        };
        if run.hold > 0. || run.remaining <= 0. {
            return;
        }
        let waves = &mut run.waves;
        waves.elapsed += dt;
        let live = self.mini_frogs.len();
        let delay = if live < 5 {
            2.5
        } else if live < 10 || self.mini_frogs_defeated >= waves.previous_kills + 3 {
            7.
        } else {
            18.
        };
        let room = SORTIE_CAP.saturating_sub(live);
        if room < 3 || waves.elapsed < delay {
            return;
        }
        let count = room.min(3 + waves.batch % 3);
        let mut slot = waves.cursor;
        let mut added = 0;
        // A coprime stride visits each of the 8 x 6 positions once and
        // alternates sides of the square. Keep all rows inside the three
        // drop points so even later waves enter from the occupied square.
        for _ in 0..48 {
            let x = (slot % 8) as f32 * 9. - 31.5;
            let z = (slot / 8) as f32 * 12. - 146.;
            slot = (slot + 19) % 48;
            let elite = added == 0 && !self.next_entity_id.is_multiple_of(3);
            if self.try_sortie_spawn(pt(x, z), elite, true) {
                added += 1;
                if added == count {
                    break;
                }
            }
        }
        let waves = &mut self.sortie.as_mut().unwrap().waves;
        waves.cursor = slot;
        waves.previous_kills = self.mini_frogs_defeated;
        waves.elapsed = 0.;
        waves.batch += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_field() -> Game {
        let mut game = Game::default();
        game.start_extraction();
        game.raid.mini_walls = Some(mini_walls::Grid::from_walls(&[]));
        game.raid.populate_sortie();
        game
    }

    #[test]
    fn opening_preserves_the_first_shot_and_only_one_immediate_pursuer() {
        let scene = campus::world();
        let mut game = Game::default();
        game.start_extraction();
        game.prepare_invasion_scene(&scene);
        let r = &game.raid;
        assert_eq!(r.mini_frogs.len(), 18);
        for (i, f) in r.mini_frogs.iter().take(3).enumerate() {
            assert_eq!(f.id, i as u32 + 1);
            assert_eq!(f.pos, pt(OPENING[i].0, OPENING[i].1));
        }
        let mut forward = 0;
        let mut alert = 0;
        for f in &r.mini_frogs {
            let offset = f.pos - ENTRY;
            if offset.y > offset.x.abs() {
                forward += 1;
            }
            if offset.length() <= alert_radius(f) {
                alert += 1;
            }
        }
        assert_eq!(forward, OPENING.len());
        assert_eq!(alert, 1);
    }

    #[test]
    fn all_drops_face_the_defenders_and_the_reinforcements() {
        for i in 0..crate::invasion::DROP_NAMES.len() {
            let mut game = Game::default();
            game.start_extraction_at(i);
            let r = &mut game.raid;
            r.mini_walls = Some(mini_walls::Grid::from_walls(&[]));
            r.populate_sortie();
            let forward = dir(r.player_yaw);
            let in_view = r
                .mini_frogs
                .iter()
                .filter(|f| {
                    let to_frog = f.pos - r.player;
                    forward.dot(to_frog) > std::f32::consts::FRAC_1_SQRT_2 * to_frog.length()
                })
                .count();
            assert!(in_view >= 16, "drop {i}, {in_view} in front");
            r.reinforce(18.);
            assert_eq!(r.mini_frogs.len(), OPENING.len() + 3);
            for f in &r.mini_frogs {
                assert!(
                    forward.dot(f.pos - r.player) > 0.,
                    "drop {i}, frog {}",
                    f.id
                );
            }
        }
    }

    #[test]
    fn waves_accelerate_after_kills_and_leave_both_exits_clear() {
        let mut game = open_field();
        let r = &mut game.raid;
        r.reinforce(7.);
        assert_eq!(r.mini_frogs.len(), 18);
        for _ in 0..3 {
            r.damage_mini_frog(0, 500.);
        }
        r.reinforce(0.01);
        assert_eq!(r.mini_frogs.len(), 18);
        r.reinforce(18.);
        assert_eq!(r.mini_frogs.len(), 22);
        r.reinforce(60.);
        assert_eq!(r.mini_frogs.len(), 22);
        for (i, f) in r.mini_frogs.iter().enumerate() {
            if f.id > OPENING.len() as u32 {
                assert!(f.pos.distance(ENTRY) >= 26.);
            }
            for exit in EXITS {
                assert!(f.pos.distance(exit) > EXIT_RADIUS + alert_radius(f));
            }
            for other in &r.mini_frogs[..i] {
                assert_ne!(f.id, other.id);
                assert!(f.pos.distance(other.pos) >= 7.);
            }
        }
    }

    #[test]
    fn replenishment_stays_bounded_and_stops_during_extraction() {
        let mut game = open_field();
        let r = &mut game.raid;
        for _ in 0..4 {
            r.reinforce(18.);
        }
        assert_eq!(r.mini_frogs.len(), SORTIE_CAP);
        for _ in 0..12 {
            let next = r.next_entity_id;
            r.mini_frogs.clear();
            r.reinforce(2.5);
            assert!((3..=5).contains(&r.mini_frogs.len()));
            assert!(r.mini_frogs.iter().all(|f| f.id >= next));
        }
        let live = r.mini_frogs.len();
        r.sortie.as_mut().unwrap().hold = 1.;
        r.reinforce(20.);
        assert_eq!(r.mini_frogs.len(), live);
        r.sortie = None;
        r.reinforce(20.);
        assert_eq!(r.mini_frogs.len(), live);
    }
}
