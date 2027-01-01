//! Temporary, axis-aligned cover in the plaza. Drawing, walking, frog
//! navigation and projectile contacts all use these same seven solids.
use super::*;
use crate::traversal::Solid;

const HIGH: f32 = 2.35;
const LOW: f32 = 1.04;

pub(in crate::invasion) fn barricades() -> [Solid; 7] {
    [
        (0., -145., 4.3, HIGH),
        (-12., -140., 3.8, LOW),
        (13., -140., 3.8, LOW),
        (-8., -121., 4., HIGH),
        (8., -116., 3.6, HIGH),
        (1., -99., 4., LOW),
        (-13., -91., 3.1, LOW),
    ]
    .map(|(x, z, half_x, height)| Solid::new(pt(x, z), 0., pt(2. * half_x, 1.04), 0., height))
}

impl Raid {
    pub(crate) fn defense_contacts(&self, p: Vec2, list: &mut Vec<Solid>) {
        let Some(d) = self.sortie.as_ref().and_then(|s| s.defense.as_ref()) else {
            return;
        };
        list.extend(barricades().into_iter().filter(|wall| wall.gap(p) < 16.));
        for tower in &d.towers {
            if tower.p.distance_squared(p) < (16. + tower.contact_radius()).powi(2) {
                list.extend(tower.solids().filter(|s| s.gap(p) < 16.));
            }
        }
    }

    pub(in crate::invasion) fn cover_hit(&self, a: Vec3, b: Vec3) -> Option<Vec3> {
        let d = self.sortie.as_ref()?.defense.as_ref()?;
        let mut hit = None;
        if a.y.min(b.y) <= HIGH && a.y.max(b.y) >= 0. {
            let bounds = barricades().into_iter().map(|wall| {
                (
                    xyz(wall.p - wall.radius, wall.base),
                    xyz(wall.p + wall.radius, wall.top),
                )
            });
            hit = hall::first_box_hit(a, b, bounds);
        }
        for tower in &d.towers {
            if let Some(point) = tower.ray_hit(a, hit.unwrap_or(b)) {
                hit = Some(point);
            }
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barricades_only_block_defense_and_leave_all_drops_and_frogs_clear() {
        let scene = campus::world();
        let normal = mini_walls::Grid::bake(&scene, false);
        let mut g = Game::default();
        g.start_extraction();
        for wall in barricades() {
            let p = wall.p;
            let a = xyz(p - Vec2::Y, 0.72);
            let b = xyz(p + Vec2::Y, 0.72);
            assert!(normal.can_hit(a.xz(), b.xz()) && g.raid.hall_hit(a, b).is_none());
            g.p = p;
            g.nearby_solids(&scene);
            assert!(!g.motion.solids.contains(&wall));
            for x in [-1., 0., 1.] {
                for z in [-1., 0., 1.] {
                    let q = p + pt(x, z) * wall.radius;
                    assert_eq!(traversal::surface_height(q, 99.), wall.base);
                    assert!(clear(normal.near(q), q, 0.15), "occupied at {q:?}");
                }
            }
        }
        for i in 0..DROP_NAMES.len() {
            g.deploy_defense(i);
            g.step_insertion(0., &scene, true);
            let grid = g.raid.mini_walls.as_ref().unwrap();
            assert!(clear(grid.near(g.p), g.p, 0.5));
            for p in [pt(0., -136.), pt(-8., -118.), pt(9., -112.)] {
                assert!(clear(grid.near(p), p, mini_walls::radius(true)));
                assert!(g.raid.mini_frogs.iter().any(|f| f.pos == p));
            }
            for wall in barricades() {
                let p = wall.p;
                assert!(!grid.can_hit(p - Vec2::Y, p + Vec2::Y));
                assert_ne!(grid.spawn(p, false), Some(p));
            }
        }
    }

    #[test]
    fn barricades_stop_walking_but_allow_a_held_jump_onto_the_flat_lid() {
        let scene = campus::world();
        for wall in barricades() {
            let mut g = Game::default();
            g.deploy_defense(0);
            g.step_insertion(0., &scene, true);
            g.p = wall.p - Vec2::Y * 1.16;
            g.yaw = PI;
            g.face = PI;
            g.nearby_solids(&scene);
            assert!(g.motion.solids.contains(&wall));
            let mut climbed = false;
            for tick in 0..72 {
                g.velocity = Vec2::Y * 5.2;
                g.foot_step_with_input(1. / 60., tick == 12, tick >= 12, Vec2::Y);
                if tick < 12 {
                    assert!(g.p.y < wall.p.y - wall.radius.y && g.h < 0.01);
                }
                if g.motion.climbing() {
                    climbed = true;
                } else if climbed {
                    break;
                }
            }
            assert!(
                climbed && g.motion.grounded && wall.gap(g.p) < 0.,
                "{wall:?}"
            );
            assert_eq!(g.h, wall.top);
        }
    }

    #[test]
    fn nearest_hit_wins_on_both_sides_of_cover_and_above_low_crates() {
        let mut g = Game::default();
        g.deploy_defense(0);
        let a = vec3(0., 1., -150.);
        let b = vec3(0., 7., -19.);
        let near = g.raid.cover_hit(a, b).unwrap();
        assert!((near.z + 145.52).abs() < 0.001);
        let mut scene = Scene::stage();
        scene.collider(vec3(0., 7., -24.), vec3(2., 2., 1.));
        g.raid.prepare_hall(&scene);
        assert_eq!(g.raid.hall_hit(a, b), Some(near));
        assert!((g.raid.hall_hit(b, a).unwrap().z + 23.5).abs() < 0.001);
        for wall in barricades() {
            let crosses = |height| {
                g.raid
                    .hall_hit(xyz(wall.p - Vec2::Y, height), xyz(wall.p + Vec2::Y, height))
            };
            assert!(crosses(wall.top + 0.01).is_none());
            assert!(crosses(wall.top - 0.01).is_some());
            assert_eq!(crosses(1.66).is_some(), wall.top == HIGH);
        }
    }

    #[test]
    fn reticle_and_fast_projectiles_stop_on_the_same_barricade() {
        let mut g = Game::default();
        g.deploy_defense(0);
        g.step_insertion(0., &campus::world(), true);
        let r = &mut g.raid;
        let i = r
            .mini_frogs
            .iter()
            .position(|f| f.pos == pt(0., -136.))
            .unwrap();
        let hp = r.mini_frogs[i].hp;
        let target = r.mini_frogs[i].center();
        let start = target - Vec3::Z * 15.;
        let (dot, _) = r.resolve_aim_point(start, Vec3::Z);
        assert!((dot.z + 145.52).abs() < 0.001);
        let mut fire = |origin| {
            r.firearm_projs.push(FirearmProj {
                origin,
                pos: origin,
                vel: Vec3::Z * 1200.,
                kind: FirearmKind::Smg,
                age: 0.,
                life: 1.,
            });
            r.step_firearms(1. / 60., 80);
            assert!(r.firearm_projs.is_empty());
            r.mini_frogs.get(i).map_or(0., |f| f.hp)
        };
        assert_eq!(fire(start), hp);
        assert!(fire(target - Vec3::Z * 6.) < hp);
    }
}
