//! Police use a vehicle only on the wide portion of the pursuit route.
use super::*;

const CLEARANCE: f32 = 2.32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CruiserKind {
    Guard,
    Police,
}

pub(super) struct Cruiser {
    pub(super) center: Vec2,
    yaw: f32,
    spin: f32,
    pub(super) parked: bool,
    pub(super) kind: CruiserKind,
}

impl Cruiser {
    fn fits(p: Vec2, space: ContactSpace) -> bool {
        let y = floor(p);
        clear(space.walls, p, CLEARANCE)
            && (lake::depth(p) < 0.1 || lake::deck(p) > 0.)
            && !space
                .solids
                .iter()
                .any(|s| s.overlaps(p, CLEARANCE, y + 0.1, y + 1.76))
    }

    pub(super) fn draw(&self, s: &mut Scene, time: f32) {
        let start = mark(s);
        let flash = (time * 13.).sin() > 0.;
        match self.kind {
            CruiserKind::Police => {
                car(s, self.center, self.yaw, 0xe6edf0, self.parked, self.spin);
                s.cube(0., 1.55, 0., 1.18, 0.055, 0.25, 0x1b2d48);
                for side in [-1., 1.] {
                    let color = if side < 0. {
                        if flash { 0xff413c } else { 0x9b2229 }
                    } else if flash {
                        0x22427d
                    } else {
                        0x309cff
                    };
                    s.cube(side * 0.36, 1.65, 0., 0.5, 0.14, 0.22, color);
                    s.cube(side * 0.977, 0.81, 0., 0.024, 0.18, 2.74, 0x233f63);
                }
            }
            CruiserKind::Guard => {
                car(s, self.center, self.yaw, 0xeef2eb, self.parked, self.spin);
                s.cube(0., 1.55, 0., 1.18, 0.06, 0.34, 0x253844);
                for side in [-1., 1.] {
                    let color = if side < 0. {
                        if flash { 0xffb830 } else { 0x9c6b14 }
                    } else if flash {
                        0x1c4a8a
                    } else {
                        0x2e88ff
                    };
                    s.cube(side * 0.34, 1.65, 0., 0.44, 0.14, 0.22, color);
                    s.cube(side * 0.977, 0.81, 0., 0.024, 0.18, 2.74, 0x1e5c45);
                }
            }
        }
        pose(
            s,
            start,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::Y * floor(self.center),
        );
    }
}

impl Pursuit {
    pub(super) fn dispatch_police(player: Vec2, space: ContactSpace) -> Self {
        let mut chase = Self::new(player, space.walls);
        chase.armed = true;
        // The pedestrian post door is too close to the kiosk for a car.
        let start = chase.guard;
        let spawn = [Vec2::Y, Vec2::X, -Vec2::X]
            .into_iter()
            .map(|d| start + d * 4.)
            .find(|&p| {
                p.distance(player) > 3.
                    && Cruiser::fits(p, space)
                    && clear_segment(space.walls, start, p, GUARD_RADIUS)
            });
        if let Some(p) = spawn {
            chase.guard = p;
            chase.closest = p.distance(player);
            chase.next = chase.way.len();
            chase.plan(space.walls, player, Vec2::ZERO);
            let ahead = chase.way.get(chase.next).copied().unwrap_or(player) - p;
            chase.heading = ahead.x.atan2(-ahead.y);
            chase.cruiser = Some(Cruiser {
                center: p,
                yaw: chase.heading,
                spin: 0.,
                parked: false,
                kind: CruiserKind::Police,
            });
            chase.summon_cd = 4.5;
        }
        chase
    }

    pub(super) fn try_summon_vehicle(
        &mut self,
        player: Vec2,
        in_vehicle: bool,
        space: ContactSpace,
    ) -> bool {
        if self.in_car()
            || self.health <= 0.
            || self.stun > 0.
            || self.guard_attack > 0.
            || (self.return_fire && self.guard.distance(player) < 55.)
            || self.summon_cd > 0.
        {
            return false;
        }
        let distance = self.guard.distance(player);
        if !(distance >= 28.0 || (in_vehicle && distance >= 20.0)) {
            return false;
        }
        let Some(ahead) = self.way.get(self.next).copied() else {
            return false;
        };
        let offsets = [
            Vec2::ZERO,
            Vec2::Y * 2.6,
            -Vec2::Y * 2.6,
            Vec2::X * 2.6,
            -Vec2::X * 2.6,
        ];
        let Some(p) = offsets.into_iter().map(|d| self.guard + d).find(|&p| {
            let probe_step = (ahead - p).clamp_length_max(3.2);
            p.distance(player) > 10.5
                && Cruiser::fits(p, space)
                && clear_segment(space.walls, self.guard, p, GUARD_RADIUS)
                && Cruiser::fits(p + probe_step, space)
                && clear_segment(space.walls, p, p + probe_step, CLEARANCE)
        }) else {
            self.summon_cd = 0.5;
            return false;
        };
        let yaw = (ahead - p).x.atan2(-(ahead - p).y);
        self.guard = p;
        self.heading = yaw;
        self.run = 0.;
        self.cruiser = Some(Cruiser {
            center: p,
            yaw,
            spin: 0.,
            parked: false,
            kind: if self.armed {
                CruiserKind::Police
            } else {
                CruiserKind::Guard
            },
        });
        self.summon_cd = 4.0;
        true
    }

    pub(super) fn in_car(&self) -> bool {
        self.cruiser.as_ref().is_some_and(|car| !car.parked)
    }

    // A post identifies a cruiser even if dispatch reorders the team.
    pub(crate) fn car_pose(&self) -> Option<(usize, Vec2, f32)> {
        self.cruiser
            .as_ref()
            .map(|car| (self.post, car.center, car.yaw))
    }
    pub(crate) fn move_cruiser(&mut self, post: usize, p: Vec2) {
        let Some(unit) = std::iter::once((&mut self.guard, &mut self.cruiser, self.post))
            .chain(
                self.backup
                    .iter_mut()
                    .map(|g| (&mut g.guard, &mut g.cruiser, g.post)),
            )
            .find(|(_, _, id)| *id == post)
        else {
            return;
        };
        if let Some(car) = unit.1 {
            car.center = p;
            if !car.parked {
                *unit.0 = p;
            }
        }
    }

    pub(crate) fn parked_car(&self) -> Option<traversal::Solid> {
        let car = self.cruiser.as_ref().filter(|car| car.parked)?;
        let height = floor(car.center);
        Some(traversal::Solid::new(
            car.center,
            car.yaw,
            pt(2., 4.1),
            height,
            height + 1.54,
        ))
    }

    // The swept circle covers all four corners even during a tight turn.
    pub(super) fn drive(&mut self, dt: f32, player: Vec2, in_vehicle: bool, space: ContactSpace) {
        let Some(car) = &mut self.cruiser else { return };
        if car.parked {
            return;
        }
        let point = self.way.get(self.next).copied();
        let delta = point.unwrap_or(self.guard) - self.guard;
        let distance = self.guard.distance(player);
        let dismount_dist = if in_vehicle { 4.8 } else { 10. };
        let (speed, turn_rate) = match car.kind {
            CruiserKind::Police => {
                let max_speed = 18.5 + 2. * self.tier as f32;
                (
                    ((distance - dismount_dist + 1.5) * 1.65).clamp(4.2, max_speed),
                    3.6,
                )
            }
            CruiserKind::Guard => {
                let max_speed = 13.5;
                (
                    ((distance - dismount_dist + 1.5) * 1.45).clamp(3.8, max_speed),
                    3.3,
                )
            }
        };
        let turn = delta.x.atan2(-delta.y) - car.yaw;
        let angle = turn.sin().atan2(turn.cos());
        let step = delta.clamp_length_max(speed * dt);
        let next = self.guard + step;
        if distance > dismount_dist
            && point.is_some()
            && (!self.return_fire || distance > 18. + self.tier as f32 * 17.)
            && Cruiser::fits(next, space)
            && clear_segment(space.walls, self.guard, next, CLEARANCE)
        {
            car.yaw += angle.clamp(-dt * turn_rate, dt * turn_rate);
            self.heading = car.yaw;
            if angle.abs() < 0.26 {
                car.spin += step.length() / 0.355;
                car.center = next;
                self.guard = next;
                if delta.length() <= speed * dt {
                    self.next += 1;
                }
            }
            return;
        }
        car.parked = true;
        self.summon_cd = 4.5;
        let right = dir(car.yaw).perp();
        let side = if right.dot(player - self.guard) < 0. {
            -1.
        } else {
            1.
        };
        self.guard += right * (side * 1.55);
        self.run = 0.;
        self.repath = 0.;
        self.next = self.way.len();
    }
}
