//! Movable race props and the short, non-interactive lead-in to a meeting.
//! No changes to the static rail colliders or to the campus pedestrian system.
use super::*;

pub(super) const REVEAL: f32 = 1.05;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Cone,
    Barrier,
    Counselor,
}

#[derive(Clone, Copy)]
pub(super) struct Flight {
    pub(super) age: f32,
    at: Vec2,
    velocity: Vec2,
    height: f32,
    up: f32,
    tilt_axis: Vec3,
    tilt: f32,
    spin: f32,
    yaw: f32,
    twist: f32,
    kind: Kind,
}

impl Flight {
    pub(super) fn launch(at: Vec2, from: Vec2, travel: Vec2, speed: f32, kind: Kind) -> Self {
        let forward = travel.normalize_or_zero();
        let (width, kick, lift, spin) = match kind {
            Kind::Cone => (CONE_RADIUS, 0.65, 5.7, 15.),
            Kind::Barrier => (BARRIER_RADIUS, 0.46, 4.5, 7.),
            Kind::Counselor => (COUNSELOR_RADIUS, 0.43, 4.1, 2.),
        };
        // Signed offset from the swept path, including drift and reversing.
        let side = ((at - from).dot(forward.perp()) / width).clamp(-1., 1.);
        let axis = (forward + forward.perp() * side * 1.15).normalize_or_zero();
        let energy = (speed / 31.).min(1.).sqrt() * (1. - 0.42 * side.abs());
        let person = matches!(kind, Kind::Counselor);
        Self {
            age: 0.,
            at,
            velocity: axis
                * if person {
                    (speed * kick).clamp(3.6, 10.) * (1. - 0.27 * side.abs())
                } else {
                    (speed * kick).min(16.) * (1. - 0.36 * side.abs())
                },
            height: 0.,
            up: lift * if person { energy.max(0.58) } else { energy },
            tilt_axis: vec3(axis.y, 0., -axis.x),
            tilt: 0.,
            spin: spin * energy,
            yaw: 0.,
            twist: side * energy * if person { 1.65 } else { 6. },
            kind,
        }
    }

    pub(super) fn step(&mut self, t: &'static Track, dt: f32) {
        let steps = (dt * 120.).ceil().max(1.) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.age += h;
            if self.up != 0. || self.height > 0. {
                self.height += (self.up - 4.905 * h) * h;
                self.up -= 9.81 * h;
                if self.height <= 0. {
                    self.height = 0.;
                    self.up = if self.up < -1.6 { -self.up * 0.19 } else { 0. };
                    self.velocity *= 0.62;
                    self.spin *= 0.52;
                }
            }
            let grounded = self.height == 0. && self.up == 0.;
            if self.velocity.length_squared() > 0.001 {
                self.at += self.velocity * h;
                // Deflect at the existing course edge, never send a prop
                // through the outside fence or let it block another lane.
                if let Some((fixed, normal)) = wall_hit(t, self.at) {
                    self.at = fixed;
                    self.velocity -= normal * self.velocity.dot(normal).min(0.) * 1.26;
                }
                self.velocity *= (if grounded { -6.2 * h } else { -0.48 * h }).exp();
            }
            self.yaw += self.twist * h;
            if matches!(self.kind, Kind::Counselor) {
                self.tilt = 1.48 * traversal::ease(self.age / 0.76);
            } else if grounded {
                // Settle on a face instead of balancing indefinitely on an edge.
                let quarter = PI * 0.5;
                let rest = (self.tilt / quarter).round() * quarter;
                self.tilt += (rest - self.tilt) * (1. - (-14. * h).exp());
            } else {
                self.tilt += self.spin * h;
            }
            if grounded {
                self.twist *= (-9. * h).exp();
            }
        }
    }

    fn pose(self, s: &mut Scene, mark: street::Mark, center: Vec3) {
        let rot =
            Quat::from_rotation_y(self.yaw) * Quat::from_axis_angle(self.tilt_axis, self.tilt);
        // Use the actual rotated support point, including shoes, feet and
        // barrier lights. A fixed centre height clips the prop as it rolls.
        let mut bottom = f32::INFINITY;
        for (i, m) in s.parts[mark.0..].iter().enumerate() {
            let start = if i == 0 { mark.1 } else { 0 };
            for v in &m.vertices[start..] {
                bottom = bottom.min((rot * (v.position - center)).y);
            }
        }
        if bottom.is_finite() {
            let y = traversal::vehicle_ground(self.at) + self.height - bottom;
            street::pose(s, mark, center, rot, Vec3::Y * (y - center.y));
        }
    }
}

pub(super) fn advance_props(
    t: &'static Track,
    cones: &mut [Option<Flight>],
    barriers: &mut [Option<Flight>],
    car: Vec2,
    dt: f32,
) {
    for (slots, starts, cooldown) in [(cones, t.cones, 6.), (barriers, t.barriers, 4.)] {
        for (slot, &home) in slots.iter_mut().zip(starts) {
            if let Some(f) = slot {
                f.step(t, dt);
                // Keep the lane clear if the player stopped on the spawn.
                if f.age >= cooldown && car.distance_squared(home) > 6. * 6. {
                    *slot = None;
                }
            }
        }
    }
}

pub(super) fn prop(s: &mut Scene, home: Vec2, flight: Option<Flight>, draw: fn(&mut Scene, Vec2)) {
    let Some(f) = flight else {
        return draw(s, home);
    };
    let mark = street::mark(s);
    draw(s, f.at);
    f.pose(s, mark, xyz(f.at, traversal::vehicle_ground(f.at)));
}

pub(super) fn counselor(s: &mut Scene, c: Counselor, flight: Option<Flight>, driver: Vec2) {
    let at = flight.map_or(c.at, |f| f.at);
    let near = at.distance_squared(driver) < 36. * 36.;
    let base = xyz(at, traversal::vehicle_ground(at));
    let mark = street::mark(s);
    s.origin = base;
    s.yaw = c.face;
    let age = flight.map_or(0., |f| f.age);
    let startled = traversal::ease(age / 0.19);
    let tuck = startled * (1. - 0.65 * traversal::ease((age - 0.49) / 0.37));
    let wave = (c.sway * 3.6).sin() * (1. - startled);
    const SKIN: u32 = 0xe8b48e;
    const SHIRT: u32 = 0xe9f3fa;
    const SLACKS: u32 = 0x25344a;
    let sides = if near { 10 } else { 6 };
    // Independent thigh, shin and shoe anchors let the knees fold on impact.
    for side in [-1., 1.] {
        let hip = vec3(side * 0.108, 0.91, 0.);
        let bend = tuck * if side < 0. { 1. } else { 0.68 };
        let knee = vec3(
            side * (0.127 + 0.077 * bend),
            0.51 + 0.105 * bend,
            -0.032 - 0.264 * bend,
        );
        let foot = vec3(
            side * (0.146 + 0.147 * bend),
            0.101 + 0.147 * bend,
            0.03 * side - 0.07 * bend,
        );
        s.rod(hip, knee, 0.112, 0.082, SLACKS, sides);
        s.ball(knee, vec3(0.082, 0.088, 0.082), SLACKS);
        s.rod(knee, foot, 0.084, 0.062, SLACKS, sides);
        s.ball(foot - Vec3::Z * 0.049, vec3(0.079, 0.073, 0.148), 0x18222e);
        s.cube(
            foot.x,
            foot.y - 0.072,
            foot.z - 0.047,
            0.148,
            0.044,
            0.268,
            0x111824,
        );
    }
    s.loft(
        0.,
        &[
            (0.83, 0., 0.189, 0.132),
            (0.949, 0., 0.205, 0.136),
            (1.009, 0., 0.193, 0.126),
        ],
        SLACKS,
        sides,
    );
    s.loft(
        0.,
        &[
            (0.986, 0., 0.2, 0.14),
            (1.032, 0., 0.216, 0.149),
            (1.15, -0.006, 0.203, 0.14),
            (1.34, -0.011, 0.241, 0.15),
            (1.418, 0., 0.236, 0.115),
            (1.474, 0., 0.113, 0.095),
        ],
        SHIRT,
        sides,
    );
    s.loft(
        0.,
        &[(0.962, 0., 0.212, 0.144), (1.009, 0., 0.21, 0.145)],
        0x342b2c,
        sides,
    );
    s.cube(0., 0.985, -0.15, 0.087, 0.043, 0.014, 0xbca87a);
    s.rod(
        vec3(0., 1.42, 0.),
        vec3(0., 1.565, -0.033),
        0.084,
        0.072,
        SKIN,
        sides,
    );
    for side in [-1., 1.] {
        let collar = vec3(side * 0.086, 1.455, -0.076);
        s.rod(
            collar,
            vec3(side * 0.042, 1.372, -0.153),
            0.047,
            0.01,
            0xc2dce9,
            5,
        );
        // Cobalt lanyard and laminated ID badge.
        let shoulder = vec3(side * 0.107, 1.431, -0.104);
        let chest = vec3(side * 0.062, 1.316, -0.169);
        s.rod(shoulder, chest, 0.012, 0.01, 0x145899, 5);
        s.rod(chest, vec3(0., 1.193, -0.162), 0.01, 0.01, 0x145899, 5);
    }
    s.cube(0., 1.139, -0.164, 0.094, 0.13, 0.012, 0x165689);
    s.cube(0., 1.13, -0.172, 0.081, 0.094, 0.006, 0xfffdf4);
    if near {
        s.cube(-0.012, 1.145, -0.177, 0.037, 0.042, 0.006, 0x678caa);
        s.cube(0., 1.102, -0.177, 0.063, 0.009, 0.006, 0x233b54);
    }
    models::counselor_head(s, SKIN, near, startle_blink(age));
    for side in [-1., 1.] {
        let waving = side < 0.;
        let shoulder = vec3(side * 0.224, 1.347, 0.);
        let elbow = vec3(side * (0.346 + 0.166 * tuck), 1.09 + 0.216 * tuck, -0.057);
        let hand = if waving {
            elbow
                + vec3(
                    -0.092 + 0.068 * wave - 0.13 * tuck,
                    0.286 - 0.09 * tuck,
                    -0.131,
                )
        } else {
            elbow
                + vec3(
                    -0.155 + 0.295 * tuck,
                    0.018 + 0.222 * tuck,
                    -0.235 + 0.11 * tuck,
                )
        };
        s.ball(shoulder, Vec3::splat(0.091), SHIRT);
        s.rod(shoulder, elbow, 0.095, 0.072, SHIRT, sides);
        if waving {
            s.rod(
                shoulder.lerp(elbow, 0.33),
                shoulder.lerp(elbow, 0.74),
                0.096,
                0.087,
                0xd02931,
                sides,
            );
        }
        s.ball(elbow, Vec3::splat(0.072), 0xd4e6f0);
        s.rod(elbow, hand, 0.072, 0.043, SHIRT, sides);
        s.rod(elbow.lerp(hand, 0.81), hand, 0.053, 0.05, 0xb8d2df, sides);
        s.ball(hand, vec3(0.052, 0.065, 0.044), SKIN);
        if waving {
            for i in 0..4 {
                let p = hand + vec3((i as f32 - 1.5) * 0.021, 0.038, 0.);
                s.rod(
                    p,
                    p + vec3(-0.009, 0.061 - 0.008 * (i as f32 - 1.5).abs(), 0.),
                    0.012,
                    0.009,
                    SKIN,
                    5,
                );
            }
            s.ball(
                hand + vec3(0.047, 0.01, -0.008),
                vec3(0.021, 0.041, 0.02),
                SKIN,
            );
        } else {
            // Folder follows the wrist throughout the fall.
            let p = hand + vec3(0.071, 0.083, 0.022);
            s.cube(p.x, p.y, p.z, 0.223, 0.304, 0.035, 0x154775);
            s.cube(p.x, p.y, p.z - 0.02, 0.194, 0.273, 0.008, 0xfffae8);
            s.cube(p.x, p.y + 0.132, p.z - 0.029, 0.086, 0.033, 0.011, 0x70889a);
            if near {
                for i in 0..4 {
                    s.cube(
                        p.x,
                        p.y + 0.064 - i as f32 * 0.027,
                        p.z - 0.027,
                        0.136,
                        0.006,
                        0.004,
                        0x638099,
                    );
                }
            }
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    if let Some(f) = flight {
        f.pose(s, mark, base + Vec3::Y * 0.9);
    }
}

fn startle_blink(age: f32) -> f32 {
    if age > 0. && age < 0.34 { 1. } else { 0. }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swept_impact_follows_the_car_and_lands_at_all_frame_rates() {
        let t = track(0);
        let at = t.grid + Vec2::X * 8.;
        for hz in [30, 60, 144] {
            let dt = 1. / hz as f32;
            for kind in [Kind::Cone, Kind::Barrier, Kind::Counselor] {
                for dir in [Vec2::X, Vec2::NEG_X] {
                    let mut f = Flight::launch(at, at - dir * 2., dir * 3., 30., kind);
                    let mut peak = 0_f32;
                    for _ in 0..2 * hz {
                        f.step(t, dt);
                        peak = peak.max(f.height);
                        assert!(f.height >= 0. && f.at.is_finite());
                    }
                    assert!((f.at - at).dot(dir) > 6.);
                    assert!(peak > 0.7 && f.height == 0. && f.up == 0.);
                }
            }
        }
    }

    #[test]
    fn clipped_barrier_spins_away_and_cannot_respawn_under_car() {
        let t = track(0);
        let at = t.barriers[0];
        let mut slots = [None];
        for sign in [-1., 1.] {
            let mut f = Flight::launch(at, at + pt(sign, 2.), pt(0., -2.), 22., Kind::Barrier);
            f.step(t, 0.22);
            assert!((f.at.x - at.x) * sign < 0. && f.yaw * sign < 0.);
            slots[0] = Some(f);
            advance_props(t, &mut [], &mut slots, at, 4.1);
            assert!(slots[0].is_some());
            advance_props(t, &mut [], &mut slots, at + Vec2::Y * 9., 0.1);
            assert!(slots[0].is_none());
        }
    }

    #[test]
    fn counselor_hit_stops_car_then_requires_the_whole_meeting() {
        let mut g = Game::default();
        g.start_circuit(0);
        let t = track(0);
        g.race.phase = Phase::Running;
        let at = t.grid + Vec2::X * 15.;
        g.race.counselor = Some(Counselor {
            at,
            face: -PI * 0.5,
            sway: 0.,
        });
        let old = at - Vec2::X * 2.6;
        g.p = at + Vec2::X * 0.2;
        g.velocity = Vec2::X * 42.;
        g.race_step(1. / 15., old, &Scene::default());
        assert!(g.race.quiz_active() && g.race.counselor.is_none());
        assert_eq!(g.velocity, Vec2::ZERO);
        let r = &mut g.race;
        r.tick(0.3, at, at, t);
        let (_, f) = r.encounter.unwrap();
        assert!(f.at.x > at.x + 2. && f.height > 0.4);
        assert!(!r.answer(0));
        r.tick(REVEAL, at, at, t);
        assert!(r.encounter.is_none() && r.quiz.is_some() && !r.released());
        r.quiz.as_mut().unwrap().stage = 1;
        for _ in 0..3 {
            assert!(!r.released());
            let correct = r.quiz.unwrap().question().unwrap().right;
            r.answer(correct);
            r.tick(0.8, at, at, t);
        }
        assert!(r.released() && r.quiz_done == Some((3, 0)));
        assert!(r.clock >= 3. && r.added_ms == 0);
    }

    #[test]
    fn props_move_on_contact_and_do_not_issue_repeat_penalties() {
        let mut g = Game::default();
        g.start_circuit(0);
        g.race.phase = Phase::Running;
        let t = track(0);
        for (at, penalty) in [(t.barriers[0], 1500), (t.cones[0], 600)] {
            let start = g.race.added_ms;
            for _ in 0..2 {
                g.velocity = pt(0., -30.);
                g.p = at;
                g.race_step(0.08, at + pt(0., 2.4), &Scene::default());
            }
            assert_eq!(g.race.added_ms - start, penalty);
        }
        assert!(g.race.barriers[0].unwrap().height > 0.);
        assert!(g.race.cones[0].unwrap().height > 0.);
        g.race.restart_on(1, 4);
        assert!(
            g.race
                .barriers
                .iter()
                .chain(&g.race.cones)
                .all(Option::is_none)
        );
        assert!(g.race.encounter.is_none());
    }
}
