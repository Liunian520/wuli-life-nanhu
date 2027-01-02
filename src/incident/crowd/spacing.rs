//! Foot traffic shares the same positions as rendering, targeting and vehicle sweeps.
use super::*;

const PLAYER_GAP: f32 = RADIUS + 0.30;
const HEIGHT: f32 = 1.78;

// Contact point on the spine projected onto the ground. A prone actor has
// a long footprint but still fits under an actor on a different floor.
fn closest(p: Vec2, spine: Vec2, other: Vec2) -> Vec2 {
    let len = spine.length_squared();
    if len == 0. {
        return p;
    }
    p + spine * ((other - p).dot(spine) / len).clamp(-1., 1.)
}

impl traversal::Motion {
    pub(crate) fn slide_past_people(&self, p: Vec2, delta: Vec2, yaw: f32, height: f32) -> Vec2 {
        let mut next = p + delta;
        if self.pedestrians.is_empty() {
            return next;
        }
        let y = height + street::ground(p);
        let spine = dir(yaw) * self.stance.length();
        for &(other, feet) in &self.pedestrians {
            if y >= feet + HEIGHT || y + self.stance.height() <= feet {
                continue;
            }
            let gap = closest(next, spine, other) - other;
            if gap.length_squared() >= PLAYER_GAP * PLAYER_GAP {
                continue;
            }
            // The foot solver sweeps in <= 8.5 cm increments. Remove only
            // inward travel and allow a spawn overlap to escape in any direction.
            let old = closest(p, spine, other) - other;
            let min = old.length().min(PLAYER_GAP);
            if gap.length_squared() < min * min {
                next += gap.normalize_or_zero() * min - gap;
            }
        }
        next
    }
}

#[derive(Clone, Copy)]
pub(super) struct Body {
    id: Option<usize>,
    original: Vec2,
    p: Vec2,
    y: f32,
}
impl Body {
    pub(super) fn walker(i: usize, p: Vec2) -> Self {
        Self {
            id: Some(i),
            original: p,
            p,
            y: floor(p),
        }
    }
}

impl Game {
    pub(crate) fn sense_pedestrians(&mut self) {
        self.motion.pedestrians.clear();
        if !self.campus_npcs() {
            return;
        }
        let mut fixed = std::mem::take(&mut self.crowd.fixed);
        fixed.clear();
        let focus = self.p;
        let mut add = |p: Vec2, y: Option<f32>| {
            if p.distance_squared(focus) < 48. * 48. {
                fixed.push(Body {
                    id: None,
                    original: p,
                    p,
                    y: y.unwrap_or_else(|| floor(p)),
                });
            }
        };
        let invasion = self.mode == PlayMode::Invasion;
        for i in 0..POSTS.len() {
            if invasion && self.raid.responder(i).is_some() {
                continue;
            }
            if let Some(g) = self.pursuit.as_ref().and_then(|p| p.at_post(i)) {
                if g.health > 0. && !g.in_car() && !g.crash.knocked() {
                    add(g.guard, Some(g.level()));
                }
            } else {
                add(door(i), None);
            }
        }
        if invasion {
            for p in self.raid.support_positions() {
                add(p, None);
            }
        }
        life::staff_positions(|p, _, _| add(p, Some(0.011)));
        for j in 0..life::PARCELS.len() {
            if let Some((p, _)) = self.recipient(j) {
                add(p, None);
            }
        }
        let nearby = &mut self.motion.pedestrians;
        for b in &fixed {
            if b.p.distance_squared(focus) < 25. {
                nearby.push((b.p, b.y));
            }
        }
        self.crowd.fixed = fixed;
        for i in 0..COUNT {
            if !self.crowd.available(i) {
                continue;
            }
            let p = self.crowd.walker(i, self.time).p;
            if p.distance_squared(focus) < 25. && !(invasion && self.raid.student_displaced(i)) {
                nearby.push((p, floor(p)));
            }
        }
    }
}

// Only the NPC's route offset changes. Recheck static geometry and vehicles
// so making space at a kerb never pushes a walker through a wall or a parked bike.
fn try_move(body: &mut Body, delta: Vec2, scene: &Scene, vehicles: &[Solid]) -> bool {
    let p = body.p;
    let q = p + delta;
    let y = floor(q);
    if (body.y - y).abs() > 0.23
        || (lake::depth(q) > 0.16 && lake::deck(q) <= 0.)
        || !clear_segment(&scene.walls, p, q, 0.23)
    {
        return false;
    }
    if scene
        .contact_candidates(p)
        .chain(vehicles.iter().copied())
        .any(|s| {
            s.top > y + 0.23
                && s.base < y + HEIGHT
                && s.crosses_footprint(p, q, RADIUS)
                && !s.overlaps(p, RADIUS, body.y + 0.23, body.y + HEIGHT)
        })
    {
        return false;
    }
    body.p = q;
    body.y = y;
    true
}

impl Crowd {
    pub(crate) fn space_walkers(
        &mut self,
        scene: &Scene,
        motion: &traversal::Motion,
        vehicles: &[Solid],
        player: Option<(Vec2, f32, f32)>,
        raid: &invasion::Raid,
    ) {
        let bodies = &mut self.close;
        bodies.retain(|a| a.id.is_some_and(|id| !raid.student_displaced(id)));
        let count = bodies.len();
        if count == 0 {
            return;
        }
        if player.is_some() {
            bodies.extend_from_slice(&self.fixed);
        }
        // The player's final capsule is authoritative when a pedestrian walks
        // into a stationary player. Never feed walking contacts to damage logic.
        let spine = player.map_or(Vec2::ZERO, |(_, _, yaw)| dir(yaw) * motion.stance.length());
        for _ in 0..4 {
            let mut changed = false;
            for i in 0..count {
                let (left, right) = bodies.split_at_mut(i + 1);
                let a = &mut left[i];
                for b in right {
                    let diff = a.p - b.p;
                    let dist = diff.length_squared();
                    if dist >= (2. * RADIUS).powi(2) || (a.y - b.y).abs() >= HEIGHT {
                        continue;
                    }
                    let n = diff.try_normalize().unwrap_or(Vec2::X);
                    // A small tangent breaks the symmetric head-on deadlock.
                    // The route then carries the walkers past one another.
                    let step = n * (2. * RADIUS - dist.sqrt() + 0.001);
                    let step = step + step.perp() * 0.42;
                    let shared = b.id.is_some();
                    let moved =
                        try_move(a, if shared { step * 0.5 } else { step }, scene, vehicles);
                    changed |= moved;
                    if shared {
                        let other =
                            try_move(b, if moved { -step * 0.5 } else { -step }, scene, vehicles);
                        changed |= other;
                        if moved && !other {
                            try_move(a, step * 0.5, scene, vehicles);
                        }
                    }
                }
                if let Some((p, y, _)) = player
                    && y < a.y + HEIGHT
                    && y + motion.stance.height() > a.y
                {
                    let d = a.p - closest(p, spine, a.p);
                    if d.length_squared() < PLAYER_GAP * PLAYER_GAP {
                        let n = d.try_normalize().unwrap_or(Vec2::X);
                        let shift = n * (PLAYER_GAP + 0.001 - d.length());
                        changed |= try_move(a, shift + shift.perp() * 0.4, scene, vehicles)
                            || try_move(a, shift - shift.perp() * 0.4, scene, vehicles);
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for b in &bodies[..count] {
            let i = b.id.unwrap();
            if let Some(a) = &mut self.people[i] {
                a.who.p = b.p;
            } else {
                self.traffic_offset[i] += b.p - b.original;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_visibility_and_collision_use_the_doorway_not_the_post_center() {
        let at = door(0);
        let mut g = Game {
            p: at + Vec2::Y * PLAYER_GAP,
            ..Default::default()
        };
        g.nearby_solids(&Scene::default());
        assert!(g.motion.pedestrians.iter().any(|&(p, _)| p == at));
        let mut mesh = Scene::default();
        g.draw_people(&mut mesh, g.p, |p| p == at);
        assert!(
            mesh.parts
                .iter()
                .flat_map(|b| &b.vertices)
                .any(|v| v.position.xz().distance(at) < 0.5)
        );
    }

    #[test]
    fn contacts_slide_along_shoulders_clear_upper_floors_and_include_prone_feet() {
        let mut m = traversal::Motion::default();
        m.pedestrians.push((Vec2::ZERO, 0.));
        let p = -Vec2::X * PLAYER_GAP;
        let step = pt(0.04, 0.05);
        let slid = m.slide_past_people(p, step, 0., 0.);
        assert!(slid.length() >= PLAYER_GAP - 0.001 && slid.y > 0.04);
        assert_eq!(m.slide_past_people(p, step, 0., 3.), p + step);
        m.stance = traversal::Stance::Crawl;
        let p = Vec2::Y * 1.36;
        assert!(m.slide_past_people(p, -Vec2::Y * 0.08, 0., 0.).y >= 1.34);
    }
    #[test]
    fn walking_contacts_cannot_push_a_pedestrian_through_a_thin_wall() {
        let scene = Scene {
            solids: Some(vec![Solid::new(pt(0.36, 0.), 0., pt(0.02, 2.), 0., 3.)]),
            ..Default::default()
        };
        let mut person = Body::walker(0, Vec2::ZERO);
        assert!(!try_move(&mut person, Vec2::X * 0.72, &scene, &[]));
        assert_eq!(person.p, Vec2::ZERO);
    }
}
