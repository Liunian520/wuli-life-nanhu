//! Continuous footprint sweeps for the large frog. The small actor grid has
//! too little tile padding for a body this wide or a full dash.
use super::*;

#[derive(Default)]
pub(super) struct Footing {
    #[cfg(test)]
    pub(super) walls: Vec<Block>,
    grid: Option<mini_walls::Grid>,
    route: navigation::Route,
    planted: Option<(Vec2, f32)>,
    recoil: Vec2,
    remaining: f32,
}

impl Footing {
    pub(super) fn bake(scene: &Scene) -> Self {
        let mut barriers = Scene::default();
        // Do not let street furniture block an entire body-width of roadway.
        barriers.walls.extend(
            scene
                .walls
                .iter()
                .copied()
                .filter(|b| b.r.max_element() >= 0.8),
        );
        for &solid in scene.solids.as_deref().unwrap_or_default() {
            let h = ground(solid.p);
            if solid.top > h + 2. && solid.base < h + 14. && solid.radius.max_element() >= 0.8 {
                solid.guard_wall(&mut barriers);
            }
        }
        Self::new(&barriers.walls)
    }

    pub(super) fn new(walls: &[Block]) -> Self {
        Self {
            #[cfg(test)]
            walls: walls.to_vec(),
            grid: Some(mini_walls::Grid::padded(walls, FROG_PUSH_RADIUS + 2.)),
            ..Default::default()
        }
    }

    // Use the same padded walls as the boss sweep. Keep the intro on
    // the plaza axis without planting the body through the lawn letters.
    pub(super) fn forecourt_spawn(&self) -> Option<Vec2> {
        let grid = self.grid.as_ref()?;
        (0..=32)
            .map(|step| CENTER + Vec2::Y * (step as f32 * 0.5))
            .find(|&p| clear(grid.near(p), p, FROG_PUSH_RADIUS + 0.2))
    }

    pub(super) fn visible(&self, a: Vec2, b: Vec2) -> bool {
        self.grid.as_ref().is_none_or(|grid| grid.line(a, b, 0.04))
    }

    pub(super) fn waypoint(&mut self, p: Vec2, q: Vec2, dt: f32) -> Vec2 {
        let Some(grid) = self.grid.as_ref() else {
            return q;
        };
        self.route
            .waypoint(grid, p, q, FROG_PUSH_RADIUS, dt)
            .unwrap_or(q)
    }

    // A leap is interpolated as one straight segment. If the frog already
    // faces a wall, take the first reachable bend instead of jumping in place.
    pub(super) fn landing(&mut self, p: Vec2, to: Vec2) -> Vec2 {
        let stop = self.sweep(p, to);
        if stop.distance_squared(p) >= 4. || to.distance_squared(p) < 4. {
            return stop;
        }
        let turn = self.waypoint(p, to, 0.);
        if turn.distance_squared(p) >= 4. {
            return self.sweep(p, turn);
        }
        // Planning may still be in progress. Choose the clearer lateral
        // direction without ever crossing the blocked footprint.
        let side = (to - p).perp().clamp_length_max(12.);
        [self.sweep(p, p + side), self.sweep(p, p - side), stop]
            .into_iter()
            .max_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
            .unwrap_or(stop)
    }

    pub(super) fn at_blocked_goal(&self) -> bool {
        self.route.waiting()
    }

    // Sweep against each expanded rectangle. Stop just outside the first
    // contact; the entire interpolation, including the landing, is then safe.
    pub(super) fn sweep(&self, p: Vec2, to: Vec2) -> Vec2 {
        let d = clamp_campus(to) - p;
        let Some(grid) = self.grid.as_ref() else {
            return p + d;
        };
        let n = (d.abs().max_element() * 0.25).ceil().max(1.) as usize;
        let step = d / n as f32;
        let mut a = p;
        for i in 1..=n {
            let b = if i == n { p + d } else { p + step * i as f32 };
            let walls = grid.near((a + b) * 0.5);
            let Some(hit) = Self::clip(walls, a, b - a) else {
                a = b;
                continue;
            };
            return hit;
        }
        a
    }
    fn clip(walls: &[Block], p: Vec2, d: Vec2) -> Option<Vec2> {
        let mut fraction = 1.0_f32;
        let mid = p + d * 0.5;
        let half = d.abs() * 0.5 + Vec2::splat(FROG_PUSH_RADIUS);
        for b in walls {
            if (b.p - mid).abs().cmpgt(half + b.r).any() {
                continue;
            }
            let extent = b.r + Vec2::splat(FROG_PUSH_RADIUS);
            let v = p - b.p;
            let mut enter = 0.0_f32;
            let mut exit = fraction;
            for i in 0..2 {
                if d[i].abs() < 1e-6 {
                    if v[i].abs() >= extent[i] {
                        exit = -1.;
                    }
                    continue;
                }
                let a = (-extent[i] - v[i]) / d[i];
                let z = (extent[i] - v[i]) / d[i];
                enter = enter.max(a.min(z));
                exit = exit.min(a.max(z));
            }
            if enter < exit {
                fraction = enter;
            }
        }
        if fraction < 1. {
            fraction = (fraction - 0.004 / d.length().max(0.004)).max(0.);
            Some(p + d * fraction)
        } else {
            None
        }
    }

    pub(super) fn walk(&self, p: Vec2, step: Vec2) -> Vec2 {
        let target = clamp_campus(p + step);
        let q = self.sweep(p, target);
        if q.distance_squared(target) < 0.000001 {
            return q;
        }
        let x = self.sweep(q, pt(target.x, q.y));
        let y = self.sweep(q, pt(q.x, target.y));
        let next = if x.distance_squared(q) > y.distance_squared(q) {
            x
        } else {
            y
        };
        if next.distance_squared(q) > step.length_squared() * 0.01 {
            return next;
        }
        let side = step.perp().normalize_or_zero() * q.distance(target);
        let alt = self.sweep(q, q + side);
        if alt == q {
            self.sweep(q, q - side)
        } else {
            alt
        }
    }

    pub(super) fn plant(&mut self, p: Vec2) {
        self.planted = Some((p, 0.22));
    }

    fn launch(&mut self, impulse: Vec2) {
        self.recoil = impulse;
        self.remaining = 0.46;
    }
}

impl Raid {
    pub(super) fn can_be_launched(&self) -> bool {
        !self.dodging() && self.active[0] <= 0. && self.career.counter <= 0.
    }

    pub(super) fn check_foot(&mut self, dt: f32) {
        let Some((p, left)) = self.footing.planted else {
            return;
        };
        self.footing.planted = (left > dt).then_some((p, left - dt));
        if self.stomp_foot_cd > 0.
            || self.player_airborne
            || self.player.distance(p) >= 5.
            || !self.footing.visible(p, self.player)
        {
            return;
        }
        self.footing.planted = None;
        self.stomp_foot_cd = 1.1;
        self.contact_cd = 0.85;
        let launch = self.can_be_launched();
        self.hurt_typed(30., DamageType::Physical, "被踩中");
        if launch {
            let away = (self.player - self.frog_pos)
                .try_normalize()
                .unwrap_or(Vec2::Y);
            self.pending_shock = Some(PlayerShock {
                knockback: away * 13.5,
                up_vel: 4.5,
                shake: 1.0,
            });
            self.sound = self.sound.max(0.85);
            self.tell("被奶蛙踩中！承受大量物理伤害");
        }
    }

    // Integrate separately from movement input, through the same substeps and
    // solid contacts as a sidestep. Never feed the impulse back into walking.
    pub(crate) fn recoil_step(&mut self, dt: f32) -> Vec2 {
        let f = &mut self.footing;
        let before = f.remaining / 0.46;
        f.remaining = (f.remaining - dt).max(0.);
        let after = f.remaining / 0.46;
        f.recoil * (0.46 / 3. * (before.powi(3) - after.powi(3)))
    }

    pub(crate) fn recoil_pose(&self, face: f32) -> Option<traversal::Pose> {
        let f = &self.footing;
        (f.remaining > 0.).then(|| {
            traversal::Pose::stagger(ease(f.remaining / 0.46), face, f.recoil.normalize_or_zero())
        })
    }
}

impl Game {
    pub(super) fn apply_raid_shock(&mut self, shock: PlayerShock) {
        if self.driving || self.bike {
            self.velocity += shock.knockback * 0.72;
        } else {
            self.raid.footing.launch(shock.knockback);
            self.vy = self.vy.max(shock.up_vel);
            self.motion.grounded = false;
        }
        self.motion.fx.hit(
            xyz(self.p, self.h + 1.),
            shock.knockback.normalize_or_zero(),
            shock.knockback.length(),
        );
        let _ = shock.shake;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thin_wall_stops_steps_dash_blink_and_leap() {
        let wall = Block {
            p: CENTER + pt(20., 0.),
            r: pt(0.03, 45.),
        };
        let mut r = Raid {
            footing: Footing::new(&[wall]),
            ..Default::default()
        };
        assert_eq!(r.frog_pos, CENTER);
        let target = CENTER + pt(120., 0.);
        for kind in [
            BossMobility::Leap,
            BossMobility::ChargeDash,
            BossMobility::BlinkHop,
        ] {
            r.frog_pos = CENTER;
            r.start_mobility(kind, target, None);
            assert!(r.mobility_to.x > CENTER.x + 10.);
            for _ in 0..36 {
                r.step_boss_mobility(1. / 13., 1., 90);
                assert!(r.frog_pos.x < wall.p.x - FROG_PUSH_RADIUS);
            }
        }
        let mut p = CENTER;
        for _ in 0..24 {
            p = r.footing.walk(p, pt(2., 0.));
        }
        assert!(p.x < wall.p.x - FROG_PUSH_RADIUS && p.y != CENTER.y);
    }

    #[test]
    fn mobility_uses_free_side_when_already_against_wall() {
        let wall = Block {
            p: CENTER + pt(7.75, 0.),
            r: pt(0.12, 23.),
        };
        let mut footing = Footing::new(&[wall]);
        let q = footing.landing(CENTER, CENTER + Vec2::X * 45.);
        assert!(q.distance(CENTER) > 2.);
        assert!(clear_segment(&[wall], CENTER, q, FROG_PUSH_RADIUS));
    }

    #[test]
    fn late_foot_contact_staggers_once_and_respects_defense() {
        let mut g = Game {
            mode: PlayMode::Invasion,
            ..Default::default()
        };
        let r = &mut g.raid;
        r.time = INTRO;
        r.player = CENTER + Vec2::X * 11.;
        r.footing.plant(CENTER + Vec2::X * 4.5);
        r.check_foot(0.08);
        assert!(r.take_player_shock().is_none());
        r.player = CENTER + Vec2::X * 8.;
        r.check_foot(0.08);
        let shock = r.take_player_shock().unwrap();
        let hp = r.life;
        assert!(r.damage_flash() > 0.);
        r.check_foot(0.04);
        assert_eq!(r.life, hp);
        assert!(r.take_player_shock().is_none());
        g.apply_raid_shock(shock);
        assert!(g.vy > 0. && !g.motion.grounded && g.raid.recoil_pose(0.).is_some());
        let mut d = Vec2::ZERO;
        for _ in 0..7 {
            d += g.raid.recoil_step(1. / 13.);
        }
        assert!(d.x > 2. && d.y.abs() < 0.001 && g.raid.recoil_pose(0.).is_none());
        let r = &mut g.raid;
        r.active[0] = 1.;
        r.hurt = 0.;
        r.stomp_foot_cd = 0.;
        r.footing.plant(r.player);
        r.check_foot(0.08);
        assert_eq!(r.life, hp);
        assert_eq!(r.damage_flash(), 0.);
        assert!(r.take_player_shock().is_none());
    }
}
