//! Close rider rig. Everything below uses the *steered* grip frame. Only
//! the shoulders have to be transformed back from the vehicle's frame.
use super::*;
use ebike::Bars;

// Equal 318 mm segments for the two-link elbow solver.
const SEGMENT: f32 = 318. / 1000.;

#[derive(Clone, Copy)]
struct Arm {
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
    grip: Vec3,
    twist: Quat,
}

impl Arm {
    fn solve(g: &Game, bars: Bars, side: f32) -> Self {
        let grip = bars.grip(side);
        let twist = Quat::from_rotation_x(bars.twist(side, &g.suspension));
        let wrist = grip + twist * vec3(0.012 * side, 0.005, 0.097);
        let unsteer = Quat::from_rotation_y(bars.angle(&g.suspension));
        let shoulder = if bars == Bars::Board {
            vec3(0.194 * side, 1.534, 0.012)
        } else {
            // Pitch, braking and impact move the shoulders but cannot
            // pull a palm away from the rotating bar.
            ebike::Rider::for_game(g).body_point(vec3(0.194 * side, 1.311, 0.065))
        };
        let target = unsteer * (shoulder - bars.center());
        // Reach forward with the outside shoulder before hyperextending
        // the elbow. The elbow pole points out and below the ribs.
        let shoulder = wrist + (target - wrist).clamp_length_max(0.625);
        let pole = unsteer * vec3(0.50 * side, -1., 0.28);
        let elbow = traversal::Pose::joint(shoulder, wrist, pole, SEGMENT);
        Self {
            shoulder,
            elbow,
            wrist,
            grip,
            twist,
        }
    }

    fn at(self, offset: Vec3) -> Vec3 {
        self.grip + self.twist * offset
    }

    fn sleeve(self, s: &mut Scene, look: Look) {
        let Self {
            shoulder,
            elbow,
            wrist,
            ..
        } = self;
        // One continuous mesh from the upper arm through the elastic cuff.
        // A rounded elbow avoids an exposed tube end when looking down.
        let upper = |t| elbow.lerp(shoulder, t);
        let lower = |t| elbow.lerp(wrist, t);
        let crease = upper(0.14).lerp(lower(0.14), 0.5);
        sections(
            s,
            &[
                (shoulder, 0.087, 0.090),
                (upper(0.48), 0.077, 0.077),
                (upper(0.24), 0.073, 0.073),
                (crease, 0.075, 0.072),
                (lower(0.24), 0.069, 0.068),
                (lower(0.52), 0.064, 0.061),
                (lower(0.64), 0.058, 0.057),
                (lower(0.71), 0.060, 0.061),
                (lower(0.76), 0.056, 0.055),
                (lower(0.79), 0.057, 0.057),
                (lower(0.815), 0.050, 0.049),
                (lower(0.84), 0.049, 0.048),
                (lower(0.863), 0.048, 0.047),
                (lower(0.89), 0.047, 0.046),
                (lower(0.91), 0.046, 0.045),
                (lower(0.97), 0.045, 0.042),
                (lower(0.985), 0.043, 0.040),
                (lower(0.986), 0.030, 0.024),
            ],
            16,
            10.,
            |i| match i {
                _ if look.get(Top) == 2 && i >= 3 => look.skin(),
                0..=10 => look.sleeve(),
                12 => look.shirt(),
                14 => look.sleeve(),
                17 => 0x131e2e,
                _ => apparel::NAVY,
            },
        );
    }
}

// Sweep elliptical skin sections along an articulated centreline. Share
// the shading normal across adjacent sections, including the finger joints.
// Width, thickness and the positions used by the hand below are in metres.
fn skin(s: &mut Scene, rings: &[(Vec3, f32, f32)], sides: i32, tint: u32) {
    sections(s, rings, sides, 0., |_| tint);
}

pub(super) fn sections(
    s: &mut Scene,
    rings: &[(Vec3, f32, f32)],
    sides: i32,
    kind: f32,
    tint: impl Fn(usize) -> u32,
) {
    debug_assert!((3..=16).contains(&sides));
    let mut previous = [(Vec3::ZERO, Vec3::ZERO, 1.); 17];
    for (i, &(center, w, h)) in rings.iter().enumerate() {
        let (a, aw, ah) = rings[i.saturating_sub(1)];
        let (b, bw, bh) = rings[(i + 1).min(rings.len() - 1)];
        let tangent = (b - a).normalize_or_zero();
        let up = Vec3::X.cross(tangent).try_normalize().unwrap_or(Vec3::Y);
        let right = tangent.cross(up);
        let inv = (b - a).length().max(0.001).recip();
        let mut last = (Vec3::ZERO, Vec3::ZERO, 1.);
        let base = tint(i);
        let mut old = last;
        for (j, (sn, cs)) in geometry::circle(sides).enumerate() {
            let point = center + right * (cs * w) + up * (sn * h);
            let taper = (bw - aw) * cs * cs + (bh - ah) * sn * sn;
            let normal = (right * (cs * h) + up * (sn * w) - tangent * (taper * inv * h))
                .normalize_or_zero();
            // Soft contact shading between the fingers and beneath the cuff.
            let ao = if kind == 0. {
                let wrist = if w > 0.025 && i < 2 { 0.83 } else { 1. };
                wrist * (0.86 + 0.14 * sn.max(0.))
            } else {
                1.
            };
            let next = (point, normal, ao);
            if i > 0 && j > 0 {
                let q = [old, previous[j], next, last];
                s.emit_colored_quad(
                    q.map(|v| v.0),
                    q.map(|v| shade(base, v.2).into()),
                    kind,
                    q.map(|v| v.1),
                );
            }
            old = previous[j];
            previous[j] = next;
            last = next;
        }
    }
}

fn hand(s: &mut Scene, arm: Arm, bars: Bars, side: f32, lever: f32, skin_tone: u32) {
    let at = |x, y, z| arm.at(vec3(x * side, y, z));
    let start = arm.wrist.lerp(arm.elbow, 0.09);
    // The heel of the palm sits behind the rubber, the knuckles sit
    // above it. Taper the back of the hand into the four separate digits.
    skin(
        s,
        &[
            (start, 0.034, 0.028),
            (arm.wrist, 0.033, 0.025),
            (at(0.008, 0.014, 0.070), 0.035, 0.022),
            (at(0.002, 0.023, 0.046), 0.041, 0.023),
            (at(0., 0.035, 0.020), 0.043, 0.017),
            (at(0., 0.037, 0.002), 0.041, 0.014),
            (at(0., 0.035, -0.014), 0.037, 0.009),
            (at(0., 0.034, -0.018), 0.031, 0.001),
        ],
        16,
        skin_tone,
    );
    // Opposed thumb closes around the underside towards the index finger.
    skin(
        s,
        &[
            (at(-0.018, 0.023, 0.063), 0.016, 0.015),
            (at(-0.030, 0.012, 0.046), 0.020, 0.019),
            (at(-0.037, -0.003, 0.035), 0.014, 0.015),
            (at(-0.040, -0.023, 0.026), 0.012, 0.013),
            (at(-0.036, -0.034, 0.006), 0.011, 0.011),
            (at(-0.035, -0.032, -0.009), 0.008, 0.008),
            (at(-0.032, -0.030, -0.013), 0.0004, 0.0004),
        ],
        10,
        dim_hex(skin_tone, 0.94),
    );
    for (i, x) in [-0.030, -0.010, 0.010, 0.029].into_iter().enumerate() {
        let reach = if i < 2 {
            traversal::ease(lever / 0.35)
        } else {
            0.
        };
        let r = [0.0106, 0.0108, 0.0101, 0.0091][i];
        let tip = bars.finger_stop(side, arm.grip.x + x * side, lever);
        let knuckle = at(x, 0.043 - (x + 0.01) * 0.095, -0.008 + x * 0.16);
        // Index and middle fingers unroll *above* the grip, then pull
        // against the actual blade. Ring and little finger stay wrapped.
        let curl = |p: Vec3, target: Vec3| {
            p.lerp(target, reach) + Vec3::Y * (0.018 * 4. * reach * (1. - reach))
        };
        let pip = curl(at(x, 0.021, -0.030), tip + vec3(0., 0.044, 0.023));
        let dip = curl(at(x, -0.007, -0.034), tip + vec3(0., 0.019, -0.008));
        let end = curl(at(x, -0.027, -0.019), tip + vec3(0., -0.006, -0.016));
        skin(
            s,
            &[
                (at(x * 0.92, 0.036, 0.020), r, r),
                (knuckle, r, r * 1.15),
                (knuckle.lerp(pip, 0.54), r * 0.93, r * 0.93),
                (pip, r * 0.99, r),
                (dip, r * 0.87, r * 0.90),
                (dip.lerp(end, 0.75), r * 0.80, r * 0.80),
                (end, r * 0.60, r * 0.56),
                (
                    end + (end - dip).normalize_or_zero() * 0.003,
                    0.0004,
                    0.0004,
                ),
            ],
            9,
            skin_tone,
        );
    }
}

pub(super) fn draw(s: &mut Scene, g: &Game, bars: Bars) {
    bars.attach(s, g, 0.);
    for side in [-1., 1.] {
        let arm = Arm::solve(g, bars, side);
        arm.sleeve(s, g.look);
        hand(s, arm, bars, side, g.suspension.lever, g.look.skin());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rider(slot: u8) -> Game {
        Game {
            p: pt(416.4, 50.85),
            face: -1.7,
            yaw: -1.7,
            first_person: true,
            bike: true,
            borrowed: Some(life::parking::Bike { row: 2, slot }),
            ..Game::default()
        }
    }

    #[test]
    fn both_loan_models_emit_two_hands_at_the_steering_head_not_world_zero() {
        for (slot, span) in [(4, 0.278), (0, 0.270)] {
            let mut g = rider(slot);
            for turn in [-0.38, 0., 0.38] {
                g.suspension.steer = turn;
                let mut s = Scene::render_only();
                s.origin = vec3(77., 12., -50.);
                s.yaw = 1.8;
                let original = (s.origin, s.yaw);
                super::super::handlebars(&mut s, &g);
                assert_eq!((s.origin, s.yaw), original);
                let center = xyz(g.p + dir(g.face) * ebike::REACH, ebike::GRIP_HEIGHT);
                let axle = xyz(dir(g.face + turn).perp(), 0.);
                let mut skin = [0; 2];
                for v in s.parts.iter().flat_map(|m| &m.vertices) {
                    assert!(v.position.is_finite() && v.normal.is_finite());
                    assert!(v.position.xz().distance(g.p) < 1.6);
                    let [r, green, b, _] = v.color;
                    if r > 150 && r.saturating_sub(green) > 35 && green.saturating_sub(b) > 12 {
                        for (i, sign) in [-1., 1.].into_iter().enumerate() {
                            let p = v.position - (center + axle * (span * sign));
                            if p.length() < 0.062 && p.y > 0.022 {
                                skin[i] += 1;
                            }
                        }
                    }
                }
                assert!(
                    skin.iter().all(|n| *n > 50),
                    "slot {slot}, turn {turn}, skin {skin:?}"
                );
            }
        }
    }

    #[test]
    fn steering_and_free_look_keep_wrists_planted_and_elbow_lengths_constant() {
        for slot in [0, 4] {
            let mut g = rider(slot);
            let bars = Bars::for_game(&g);
            for side in [-1., 1.] {
                let neutral = Arm::solve(&g, bars, side);
                for turn in [-0.38, 0.38] {
                    g.suspension.steer = turn;
                    g.suspension.rider_lift = 0.03;
                    g.yaw = g.face - 1.1;
                    let arm = Arm::solve(&g, bars, side);
                    assert_eq!(arm.wrist, neutral.wrist);
                    assert!((arm.elbow.distance(arm.shoulder) - SEGMENT).abs() < 0.0001);
                    assert!((arm.wrist.distance(arm.elbow) - SEGMENT).abs() < 0.0001);
                    let mut s = Scene::default();
                    bars.attach(&mut s, &g, 0.);
                    let grip = s.origin + Quat::from_rotation_y(-s.yaw) * arm.grip;
                    let depth = (grip.xz() - g.p).dot(dir(g.face)) - ebike::REACH;
                    assert!(depth * side * turn < 0.);
                    g.yaw = g.face;
                    assert_eq!(arm.elbow, Arm::solve(&g, bars, side).elbow);
                }
            }
        }
    }

    #[test]
    fn brake_fingers_follow_lever_and_only_right_motor_grip_twists() {
        for slot in [0, 4] {
            let mut g = rider(slot);
            let bars = Bars::for_game(&g);
            g.suspension.throttle = 1.;
            for side in [-1., 1.] {
                let at = |t| bars.lever(side, t);
                assert_eq!(at(0.)[0], at(1.)[0]);
                assert!(at(1.)[2].z > at(0.)[2].z + 0.025);
                assert_eq!(bars.twist(side, &g.suspension) > 0., slot == 4 && side > 0.);
                for lever in [0.35, 0.6, 1.] {
                    g.suspension.lever = lever;
                    let arm = Arm::solve(&g, bars, side);
                    let mut s = Scene::default();
                    hand(&mut s, arm, bars, side, lever, g.look.skin());
                    for x in [-0.030, -0.010] {
                        let stop = bars.finger_stop(side, arm.grip.x + x * side, lever);
                        let gap = s
                            .parts
                            .iter()
                            .flat_map(|m| &m.vertices)
                            .map(|v| v.position.distance(stop))
                            .fold(f32::INFINITY, f32::min);
                        assert!(gap < 0.012, "{bars:?} {lever} {gap}");
                    }
                }
                g.suspension.lever = 0.;
            }
        }
    }
}
