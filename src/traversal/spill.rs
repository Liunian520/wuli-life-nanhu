//! Separate the rider from the chassis only on a fall. The physics anchor,
//! loan identity and seat heading stay at the last resolved contact.
use super::*;
use incident::crash::Hit;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Spill {
    pub kind: VehicleKind,
    pub offset: Vec2,
    tumble: Tumble,
    lean: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Tumble {
    side: f32,
    back: bool,
    bars: ebike::Bars,
    steering: f32,
    pedal_phase: f32,
}

impl Spill {
    // Sample the actual grip and crank frames before clearing the mounted state.
    pub(crate) fn at_contact(g: &Game, kind: VehicleKind, hit: Hit) -> Self {
        let mut spill = Self::new(kind, g.p, g.face, hit, &g.motion.solids);
        let bars = ebike::Bars::for_game(g);
        spill.tumble.bars = bars;
        spill.tumble.steering = bars.angle(&g.suspension);
        spill.tumble.pedal_phase = g.suspension.spin * 0.28;
        spill
    }
    pub(crate) fn new(kind: VehicleKind, p: Vec2, yaw: f32, hit: Hit, solids: &[Solid]) -> Self {
        let forward = dir(yaw);
        let right = forward.perp();
        let lateral = right.dot(hit.away);
        let preferred = if lateral > 0. { -1. } else { 1. };
        let back = forward.dot(hit.away) < -0.35 || (hit.speed < 7. && lateral.abs() < 0.55);
        let mut result = Self {
            kind,
            offset: Vec2::ZERO,
            lean: 0.,
            tumble: Tumble {
                side: preferred,
                back,
                bars: ebike::Bars::Personal,
                steering: 0.,
                pedal_phase: 0.,
            },
        };
        if kind == VehicleKind::Car {
            return result;
        }

        // Check a short continuous corridor on both sides, including space
        // for head and feet. Never project a rider through a facade or off
        // the edge of an elevated path just to reach the full animation.
        let floor = vehicle_ground(p);
        let distance = (0.78 + hit.speed * 0.021).min(1.16);
        let drift = if back { 0.14 } else { -0.17 };
        // A 60 cm longitudinal sample plus its radius fits inside the
        // stopped bike's nose clearance (51 cm wheelbase + 35.5 cm tyre probe).
        let blocked = |at: Vec2| {
            [-0.60, 0., 0.60].into_iter().any(|d| {
                let q = at + forward * d;
                solids
                    .iter()
                    .any(|s| s.overlaps(q, 0.25, floor + 0.10, floor + 1.06))
            })
        };
        'sides: for side in [preferred, -preferred] {
            let shift = right * (side * distance) + forward * drift;
            for step in 1..=12 {
                let delta = shift * (step as f32 / 12.);
                let at = p + delta;
                if (vehicle_ground(at) - floor).abs() > 0.29 || blocked(at) {
                    break;
                }
                if delta.length_squared() > result.offset.length_squared() + 0.001 {
                    result.offset = delta;
                    result.tumble.side = side;
                }
                if step == 12 {
                    break 'sides;
                }
            }
        }
        // If the opposite handlebar meets a wall, let it rest there
        // instead of swinging the frame through the wall.
        for step in 1..=16 {
            let angle = 1.36 * step as f32 / 16.;
            let bar = p - right * (result.tumble.side * 1.20 * angle.sin());
            if blocked(bar) {
                break;
            }
            result.lean = angle;
        }
        result
    }

    pub fn pose(self, t: f32) -> Pose {
        Pose {
            tumble: Some(self.tumble),
            ..Pose::collapse(t.max(0.001))
        }
    }

    // Roll away from the rider. Use the actual lowest point of each model
    // as support, so handlebars, basket and pedals all clear the pavement.
    pub fn tip(
        self,
        s: &mut Scene,
        mark: street::Mark,
        origin: Vec3,
        yaw: f32,
        floor: f32,
        t: f32,
    ) {
        let lean = ease((t - 0.045) / 0.435);
        let bounce = (PI * ((t - 0.48) / 0.16).clamp(0., 1.)).sin();
        let frame = Quat::from_rotation_y(-yaw);
        let rot = frame
            * Quat::from_rotation_z(self.tumble.side * (self.lean * (lean - 0.05 * bounce)))
            * frame.inverse();
        let mut low = f32::INFINITY;
        for (i, part) in s.parts[mark.0..].iter().enumerate() {
            let start = if i == 0 { mark.1 } else { 0 };
            for v in &part.vertices[start..] {
                low = low.min((rot * (v.position - origin)).y);
            }
        }
        if low.is_finite() {
            street::pose(
                s,
                mark,
                origin,
                rot,
                Vec3::Y * (floor - origin.y - low + 0.009 * self.lean * bounce),
            );
        }
    }
}

impl Game {
    pub(crate) fn draw_spill(&self, s: &mut Scene) -> bool {
        let (Some(spill), Some(t)) = (self.motion.spill, self.motion.fatal_fall) else {
            return false;
        };
        let floor = self.h + street::ground(self.p);
        let mark = street::mark(s);
        let origin = xyz(self.p, 0.);
        let saved = (s.origin, s.yaw);
        match spill.kind {
            VehicleKind::Bike => ebike::draw(s, self, false),
            VehicleKind::Scooter => {
                s.origin = origin + Vec3::Y * 0.217;
                s.yaw = self.face;
                models::scooter_model(s);
            }
            VehicleKind::Car => {
                car(s, self.p, self.face, 0x39646e, true, self.suspension.spin);
                street::pose(s, mark, origin, Quat::IDENTITY, Vec3::Y * floor);
                (s.origin, s.yaw) = saved;
                return true;
            }
        }
        spill.tip(s, mark, origin, self.face, floor, t);
        let at = self.p + spill.offset * ease(t / 0.43);
        models::player_body(
            s,
            self,
            at,
            vehicle_ground(at) + street::ground(at),
            self.body_pose(),
            false,
        );
        (s.origin, s.yaw) = saved;
        true
    }
}

// Rig coordinates: -Z is forward. A rear impact opens the torso onto
// the back. A sudden stop folds it onto a shoulder with staggered legs.
impl Pose {
    pub(crate) fn riding_helmet(self) -> bool {
        self.tumble.is_some_and(|t| t.bars != ebike::Bars::Board)
    }
}

impl Tumble {
    pub(super) fn hip(self, t: f32) -> Vec3 {
        let release = ease(t / 0.2);
        let drop = ease((t - 0.08) / 0.41);
        let rest = ease((t - 0.49) / 0.18);
        let start = if self.bars == ebike::Bars::Board {
            1.047
        } else {
            0.785
        };
        let height = if self.back { 0.135 } else { 0.202 };
        vec3(
            0.,
            start + (height - start) * drop + 0.055 * (release - drop) + 0.012 * rest,
            if self.back { 0.05 * drop } else { -0.07 * drop },
        )
    }

    pub(super) fn rotation(self, t: f32) -> Quat {
        let tip = ease((t - 0.045) / 0.465);
        let roll = ease((t - 0.065) / 0.53);
        let settle = ease((t - 0.51) / 0.16);
        let pitch = if self.back { 1.55 } else { -1.59 };
        let bank = if self.back { 0.2 } else { -1.37 };
        Quat::from_rotation_x(-0.14 * (1. - tip) + pitch * tip)
            * Quat::from_rotation_y(self.side * bank * roll)
            * Quat::from_rotation_z(self.side * (-0.09 * tip + 0.05 * settle))
    }

    // Align the sole with the shin rather than retaining the toe-down
    // pitch used by the ordinary prone collapse.
    pub(super) fn shoe(self, t: f32, ankle: Vec3) -> Quat {
        let k = ease((t - 0.16) / 0.30);
        if self.back {
            Quat::from_rotation_z(-ankle.x.signum() * 0.43 * k) * Quat::from_rotation_x(1.23 * k)
        } else {
            Quat::from_rotation_y(-self.side * 1.16 * k)
                * Quat::from_rotation_z(self.side * 1.5 * k)
        }
    }

    pub(super) fn leg(self, t: f32, hip: Vec3, side: f32) -> [Vec3; 3] {
        let s = self.side * side;
        let k = ease((t - 0.08 - 0.028 * s) / 0.43);
        // The falling rig uses the walking origin (+48 mm), while the
        // seated rig uses -45 mm and the standing board uses +217 mm.
        let foot = match self.bars {
            ebike::Bars::Pedal => {
                life::cycles::pedal(self.pedal_phase, side) + vec3(0., 0.028, 0.056)
            }
            ebike::Bars::Board => vec3(side * 0.116, 0.291, side * 0.15),
            _ => vec3(side * 0.116, 0.348, -0.156 + side * 0.026),
        };
        let end = if self.back {
            vec3(side * 0.245, 0.082, -0.63 - s * 0.08)
        } else {
            vec3(
                self.side * (0.135 + 0.13 * s),
                0.096 - s * 0.023,
                0.56 + s * 0.115,
            )
        };
        let ankle = hip + (foot.lerp(end, k) - hip).clamp_length_max(0.789);
        let bend = if self.back {
            vec3(side * 0.75, 0.52, 0.)
        } else {
            vec3(self.side, 0.15, 0.)
        };
        let pole = vec3(0.18 * side, 0., -1.).lerp(bend, k);
        [hip, Pose::joint(hip, ankle, pole, 0.395), ankle]
    }

    pub(super) fn arm(self, t: f32, shoulder: Vec3, side: f32) -> [Vec3; 3] {
        let s = self.side * side;
        let k = ease((t - 0.035 - s * 0.024) / 0.465);
        let grip = self.bars.center() - Vec3::Y * 0.033
            + Quat::from_rotation_y(-self.steering) * self.bars.grip(side);
        let rest = if self.back {
            vec3(side * 0.59, 0.048, 0.24 + 0.16 * s)
        } else {
            vec3(self.side * (0.38 + 0.09 * s), 0.055, -0.55 - 0.31 * s)
        };
        let palm = shoulder + (grip.lerp(rest, k) - shoulder).clamp_length_max(0.599);
        let pole = vec3(side * 0.7, 0.06, if self.back { -0.58 } else { 0.8 });
        [shoulder, Pose::joint(shoulder, palm, pole, 0.30), palm]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_sprints_are_survivable_and_scrapes_cost_nothing() {
        for (normal, loss) in [
            (0., 0.),
            (3.6, 0.),
            (5.1 * 1.34, 6.),
            (9.5, 19.),
            (14.25, 30.),
            (16.5, 34.),
            (24., 100.),
        ] {
            assert_eq!(Hit::seated(normal, Vec2::X, false).damage, loss);
        }
        let mut last = 0.;
        for i in 0..=260 {
            let damage = Hit::seated(i as f32 / 10., Vec2::Y, false).damage;
            assert!(damage >= last);
            last = damage;
        }
    }

    #[test]
    fn fatal_contact_keeps_the_loan_and_heading_until_restart() {
        for slot in [0, 4] {
            let loan = Some(life::parking::Bike { row: 2, slot });
            let mut g = Game {
                p: pt(-381., 87.),
                face: 0.71,
                borrowed: loan,
                first_person: true,
                bike: true,
                health: 5.,
                ..Default::default()
            };
            g.suspension.spin = 4.1;
            g.suspension.steer = 0.23;
            let bars = ebike::Bars::for_game(&g);
            let seat = g.p;
            g.receive_impact(Hit::seated(10., Vec2::X, false));
            assert_eq!(g.health, 0.);
            assert!(g.fell() && !g.bike && !g.eye_view());
            assert!(g.step_fall(1.));
            let spill = g.motion.spill.unwrap();
            assert_eq!(spill.kind, VehicleKind::Bike);
            assert_eq!(spill.tumble.bars, bars);
            assert!(spill.pose(0.).riding_helmet() && spill.pose(0.7).riding_helmet());
            assert_eq!(spill.tumble.steering, 0.23);
            if bars == ebike::Bars::Pedal {
                for side in [-1., 1.] {
                    let shoe = spill.pose(0.).leg(side, 0., 0.)[2];
                    let at = life::cycles::pedal(4.1 * 0.28, side) + vec3(0., 0.028, 0.056);
                    assert!(shoe.distance(at) < 0.002);
                }
            }
            assert!((0.75..1.2).contains(&spill.offset.length()));
            assert_eq!((g.borrowed, g.p, g.face), (loan, seat, 0.71));
            assert!(
                matches!(g.body_pose(), Ride::Action(p) if p.tumble.is_some() && p.eye_closure() > 0.95)
            );
            g.reset_round(false);
            assert!(g.motion.spill.is_none() && g.borrowed.is_none() && !g.fell());
        }
    }

    #[test]
    fn obstruction_reverses_the_landing_and_rear_contact_changes_the_pose() {
        let p = pt(-381., 87.);
        let wall = Solid::new(p + Vec2::X * 0.71, 0., pt(0.10, 4.), -1., 2.);
        let spill = |away, solids: &[Solid]| {
            Spill::new(
                VehicleKind::Bike,
                p,
                0.,
                Hit::seated(12., away, false),
                solids,
            )
        };
        let front = spill(-Vec2::Y, &[]);
        assert!(front.offset.x > 0.8 && spill(-Vec2::Y, &[wall]).offset.x < -0.8);
        let nose = Solid::new(p - Vec2::Y * 0.92, 0., pt(6., 0.1), -1., 2.);
        let tight = spill(-Vec2::Y, &[wall, nose]);
        assert!(tight.offset.x < -0.8 && tight.lean < 0.4 && front.lean > 1.3);
        let rear = spill(Vec2::Y, &[]);
        assert!((front.pose(0.75).rotation() * Vec3::Y).z < -0.9);
        assert!((rear.pose(0.75).rotation() * Vec3::Y).z > 0.9);
        assert!(spill(Vec2::X, &[]).offset.x * spill(-Vec2::X, &[]).offset.x < 0.);
        for fall in [front, rear, spill(Vec2::X, &[])] {
            for i in 0..=96 {
                let pose = fall.pose(i as f32 * 0.01);
                for side in [-1., 1.] {
                    for joint in pose
                        .leg(side, 0., 0.)
                        .into_iter()
                        .chain(pose.arm(side, 0., 0.))
                    {
                        assert!(joint.is_finite() && joint.y >= 0., "{i} {joint:?}");
                    }
                }
            }
        }
    }
}
