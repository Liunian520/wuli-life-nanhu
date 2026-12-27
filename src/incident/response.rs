//! A pursuit owns one lead responder and a bounded set of guards from other posts.
use super::*;

impl Pursuit {
    pub(crate) fn team(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self)
            .chain(&self.backup)
            .filter(|g| g.health > 0.)
    }

    pub(super) fn at_post(&self, post: usize) -> Option<&Self> {
        std::iter::once(self)
            .chain(&self.backup)
            .find(|g| g.post == post)
    }

    pub(super) fn mobilize(&mut self, post: usize, player: Vec2, walls: &[Block]) -> &mut Self {
        if self.post == post {
            return self;
        }
        if let Some(index) = self.backup.iter().position(|g| g.post == post) {
            return &mut self.backup[index];
        }
        self.backup.push(Self::dispatch(post, player, walls));
        self.backup.last_mut().unwrap()
    }

    pub(super) fn call_posts(&mut self, player: Vec2, walls: &[Block]) {
        self.escape = 0.;
        self.hidden = 0.;
        self.closest = self.guard.distance(player);
        if self.radioed {
            return;
        }
        self.radioed = true;
        let mut posts = std::array::from_fn::<_, { POSTS.len() }, _>(|i| i);
        posts.sort_by(|&a, &b| {
            door(a)
                .distance_squared(player)
                .total_cmp(&door(b).distance_squared(player))
        });
        for i in posts {
            if self.backup.len() >= 2 {
                break;
            }
            if self.at_post(i).is_none() {
                self.mobilize(i, player, walls);
            }
        }
    }

    pub(super) fn escalate(&mut self, player: Vec2, space: ContactSpace) {
        if self.armed && self.health > 0. {
            return;
        }
        let mut next = Self::dispatch_police(player, space);
        next.tier = if self.armed {
            (self.tier + 1).min(2)
        } else {
            0
        };
        next.health = next.max_health();
        next.return_fire = next.tier > 0;
        next.attack_cooldown = 1.2;
        next.post = self.post;
        next.backup = std::mem::take(&mut self.backup);
        next.radioed = self.radioed;
        *self = next;
    }

    pub(super) fn max_health(&self) -> f32 {
        [100., 165., 245.][self.tier as usize]
    }

    pub(super) fn level(&self) -> f32 {
        self.elevation.unwrap_or_else(|| floor(self.guard))
    }

    pub(super) fn can_reach(&self, player: Vec2, space: ContactSpace) -> bool {
        if self.elevation.is_none() {
            return space.reachable(player, self.guard);
        }
        let level = self.level();
        (level - space.feet).abs() < 0.65
            && !space
                .solids
                .iter()
                .any(|s| s.between(player, self.guard, level))
    }

    // Route to the closest exterior point instead of throwing away the whole route for a roof.
    pub(super) fn approach(&self, player: Vec2, space: ContactSpace) -> Vec2 {
        let high = space.feet > floor(player) + 1.05;
        if clear(space.walls, player, GUARD_RADIUS) && (!high || !space.obstructed(player)) {
            return player;
        }
        let toward = (self.guard - player).try_normalize().unwrap_or(Vec2::Y);
        let mut best = None;
        for axis in [toward, Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            let mut d = 0.5;
            while d < 128. {
                let q = player + axis * d;
                if clear(space.walls, q, GUARD_RADIUS) && !space.obstructed(q) {
                    let cost = d + self.guard.distance(q) * 0.45;
                    if best.is_none_or(|(old, _)| cost < old) {
                        best = Some((cost, q));
                    }
                    break;
                }
                d += 0.75;
            }
        }
        best.map_or(player, |(_, q)| q)
    }

    // Climb from the facade, traverse the roof at its real support height, then
    // retrace the route to the ledge if the player drops back to street level.
    pub(super) fn climb(&mut self, dt: f32, player: Vec2, space: ContactSpace) -> bool {
        if self.in_car() {
            return false;
        }
        let above = space.feet - floor(player) > 1.05;
        let support = above
            && space.solids.iter().any(|s| {
                (s.top - space.feet).abs() < 0.26
                    && s.overlaps(player, 0.4, space.feet - 0.3, space.feet + 0.3)
            });
        if self.elevation.is_none() {
            if !support
                || !clear(space.walls, self.guard, GUARD_RADIUS)
                || space.obstructed(self.guard)
                || self.guard.distance(self.last_target) > 1.1
                || self.guard.distance(player) > 100.
            {
                return false;
            }
            self.ledge = self.guard;
            self.elevation = Some(floor(self.guard));
            self.roof = space.feet;
        }
        let pursuing =
            support && (space.feet - self.roof).abs() < 0.65 && self.guard.distance(player) < 102.;
        let level = self.level();
        let at_edge = self.guard.distance(self.ledge) < 0.06;
        if !pursuing && at_edge {
            let ground = floor(self.guard);
            if level <= ground + dt * 6. {
                self.elevation = None;
                self.repath = 0.;
                self.next = self.way.len();
            } else {
                self.elevation = Some(level - dt * 6.);
            }
            return true;
        }
        if level < self.roof {
            self.elevation = Some((level + dt * 3.6).min(self.roof));
            return true;
        }
        let delta = if pursuing { player } else { self.ledge } - self.guard;
        let next = self.guard + delta.clamp_length_max(dt * self.foot_speed());
        if !space
            .solids
            .iter()
            .any(|s| s.overlaps(next, GUARD_RADIUS, level + 0.24, level + 1.75))
        {
            self.guard = next;
        }
        true
    }

    pub(super) fn fire_at(&mut self, dt: f32, player: Vec2, space: ContactSpace, health: &mut f32) {
        let distance = self.guard.distance(player);
        let (range, damage, cooldown, aim) = match self.tier {
            0 => (18., 20., 0.9, 0.52),
            1 => (34., 23., 0.42, 0.38),
            _ => (52., 32., 0.30, 0.30),
        };
        if !self.armed
            || self.health <= 0.
            || !self.return_fire
            || self.in_car()
            || self.stun > 0.
            || distance > range
            || !self.can_reach(player, space)
        {
            self.aim_time = 0.;
            return;
        }
        self.aim_time += dt;
        let delta = player - self.guard;
        self.heading = delta.x.atan2(-delta.y);
        if self.aim_time >= aim && self.attack_cooldown <= 0. {
            self.attack_cooldown = cooldown;
            self.flash = 0.085;
            self.shot_target = xyz(player, space.feet + 1.15);
            *health = (*health
                - if distance < 2. && self.tier == 0 {
                    100.
                } else {
                    damage
                })
            .max(0.);
            if *health <= 0. {
                self.shot = true;
                self.caught = 0.001;
            }
        }
    }

    pub(super) fn draw_kit(&self, s: &mut Scene) {
        if self.elevation.is_some() {
            let base = xyz(self.ledge, floor(self.ledge));
            s.rod(
                base,
                xyz(self.ledge, self.roof + 1.),
                0.032,
                0.032,
                0xe7c771,
                6,
            );
        }
        if !self.armed || self.stun > 0. || self.caught > 0. {
            return;
        }
        let f = dir(self.heading);
        let y = self.level();
        let point = |x, z, h| xyz(self.guard + f * z + f.perp() * x, y + h);
        let steel = 0x19222c;
        let length = [0.52, 0.81, 1.01][self.tier as usize];
        let muzzle = point(0.24, length, 1.44);
        s.rod(point(0.24, 0.26, 1.44), muzzle, 0.048, 0.026, steel, 8);
        s.rod(
            point(0.24, 0.28, 1.43),
            point(0.24, 0.25, 1.23),
            0.045,
            0.036,
            steel,
            6,
        );
        if self.tier > 0 {
            let armor = if self.tier == 1 { 0x2b3949 } else { 0x35483a };
            s.ball(point(0., 0., 1.78), vec3(0.19, 0.145, 0.19), armor);
            s.rod(
                point(0., 0., 1.07),
                point(0., 0., 1.42),
                0.212,
                0.235,
                armor,
                10,
            );
            s.rod(
                point(0.24, 0.05, 1.43),
                point(0.24, 0.61, 1.43),
                0.062,
                0.062,
                steel,
                8,
            );
            s.rod(
                point(0.24, 0.44, 1.4),
                point(0.24, 0.49, 1.21),
                0.043,
                0.042,
                steel,
                5,
            );
            if self.tier == 2 {
                s.rod(
                    point(0.24, 0.28, 1.53),
                    point(0.24, 0.53, 1.53),
                    0.041,
                    0.041,
                    0x455564,
                    8,
                );
                for side in [-1., 1.] {
                    s.ball(point(side * 0.256, 0., 1.38), vec3(0.11, 0.13, 0.13), armor);
                }
            }
        }
        if self.flash > 0. {
            s.ball(muzzle, Vec3::splat(0.09), 0xffdd74);
            s.rod(muzzle, self.shot_target, 0.014, 0.006, 0xffc568, 5);
        }
    }
}
