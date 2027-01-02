use super::*;
mod grip;
mod hair;
use crate::appearance::{Look, Part::*};
impl Scene {
    pub(crate) fn tailored(&mut self, points: [Vec3; 4], normals: [Vec3; 4], color: u32) {
        self.emit_quad(points, c(color), 10., normals);
    }
    // Vary the section, not the light, at elbows, knees and gathered cuffs.
    fn sleeve(&mut self, start: Vec3, end: Vec3, profile: &[(f32, f32)], color: u32, sides: i32) {
        self.sleeve_panels(start, end, profile, sides, |_| color);
    }
    fn sleeve_panels(
        &mut self,
        start: Vec3,
        end: Vec3,
        profile: &[(f32, f32)],
        sides: i32,
        colour: impl Fn(usize) -> u32,
    ) {
        let Some(axis) = (end - start).try_normalize() else {
            return;
        };
        let r = if axis.x.abs() > 0.99 {
            axis.cross(Vec3::Z)
        } else {
            axis.cross(Vec3::X)
        }
        .normalize();
        let u = r.cross(axis);
        let point = |(v, phase): (Vec3, f32), k: usize| {
            let (t, width) = profile[k];
            let ripple = (phase + t * 11.).sin();
            let p = start.lerp(end, t) + v * width * (1. + 0.034 * ripple) + axis * 0.0045 * ripple;
            let dh = profile[(k + 1).min(profile.len() - 1)].1 - profile[k.saturating_sub(1)].1;
            let n = (v + axis * (ripple * 0.105 - dh * 3.)).normalize();
            (p, n)
        };
        let mut rim = geometry::circle(sides)
            .enumerate()
            .map(|(i, (sin, cos))| (r * cos + u * sin, TAU * i as f32 / sides as f32 * 5.));
        let Some(mut left) = rim.next() else { return };
        for right in rim {
            let mut a = point(left, 0);
            let mut b = point(right, 0);
            for k in 1..profile.len() {
                let next_a = point(left, k);
                let next_b = point(right, k);
                let q = [a, b, next_b, next_a];
                a = next_a;
                b = next_b;
                self.tailored(q.map(|x| x.0), q.map(|x| x.1), colour(k));
            }
            left = right;
        }
    }
    pub(crate) fn loft(&mut self, x: f32, rings: &[(f32, f32, f32, f32)], n: u32, sides: i32) {
        if rings.len() < 2 || sides <= 0 {
            return;
        }
        let sample = |j: usize, (sin, cos): (f32, f32)| {
            let (y, z, w, d) = rings[j];
            let point = |(_, z, w, d): (f32, f32, f32, f32)| vec3(x + w * sin, 0., z + d * cos);
            let l = rings[j.saturating_sub(1)];
            let h = rings[(j + 1).min(rings.len() - 1)];
            let tangent = vec3(w.max(0.01) * cos, 0., -d.max(0.01) * sin);
            let normal = tangent
                .cross(point(h) - point(l) + Vec3::Y * (h.0 - l.0))
                .normalize_or_zero();
            (point((y, z, w, d)) + Vec3::Y * y, normal)
        };
        // Adjacent bands share a ring. Replace samples only after reading
        // them, keeping the original face order and the full seam endpoint.
        let mut stack = [(Vec3::ZERO, Vec3::ZERO); geometry::CIRCLE_SAMPLES];
        let mut extra;
        let row = if (sides as usize) < stack.len() {
            &mut stack[..=sides as usize]
        } else {
            extra = vec![(Vec3::ZERO, Vec3::ZERO); sides as usize + 1];
            &mut extra[..]
        };
        let angles = geometry::circle(sides);
        for (slot, angle) in row.iter_mut().zip(angles.clone()) {
            *slot = sample(0, angle);
        }
        for j in 1..rings.len() {
            let mut rim = angles.clone();
            let mut a = row[0];
            let mut b = sample(j, rim.next().unwrap());
            row[0] = b;
            for (slot, angle) in row[1..].iter_mut().zip(rim) {
                let next_a = *slot;
                let next_b = sample(j, angle);
                *slot = next_b;
                let q = [a, next_a, next_b, b];
                a = next_a;
                b = next_b;
                self.tailored(q.map(|x| x.0), q.map(|x| x.1), n);
            }
        }
    }
}
mod apparel;
pub(crate) mod gait;
mod portrait;

/// Reuse the campus faculty portrait, including glasses, hair and blinking.
pub(crate) fn counselor_head(s: &mut Scene, skin: u32, near: bool, blink: f32) {
    portrait::head(s, Some(Walker::Teacher(5)), skin, near, None, false, blink);
}
mod student;
pub use portrait::Walker;
#[derive(Clone, Copy)]
pub(crate) struct DepotArm {
    pub elbow: Vec3,
    pub wrist: Vec3,
    pub palm: Vec3,
}

enum View {
    Depot(Look, [DepotArm; 2]),
    Walker(Walker, bool, Option<gait::Gait>),
    External(u32),
    Rappel(f32, Look),
    FirstPerson(Look),
    Player(Option<gait::Gait>, bool, Look),
    Sortie(Option<gait::Gait>, bool, Look),
}
pub fn person(s: &mut Scene, p: Vec2, y: f32, yaw: f32, walk: (f32, f32), ride: Ride, shirt: u32) {
    body(s, p, y, yaw, walk, ride, View::External(shirt));
}
pub(crate) fn player_body(s: &mut Scene, g: &Game, p: Vec2, y: f32, ride: Ride, close: bool) {
    let stride = match ride {
        Ride::Walk | Ride::Ready(_) => Some(false),
        Ride::Action(pose) if pose.uses_gait() => Some(pose.firearm),
        _ => None,
    }
    .map(|armed| gait::Gait::player(g, xyz(p, y + 0.048), armed));
    body(
        s,
        p,
        y,
        g.face,
        (g.phase, (g.velocity.length() / 5.).min(1.)),
        ride,
        if g.raid.extracting() && matches!(ride, Ride::Walk | Ride::Ready(_) | Ride::Action(_)) {
            View::Sortie(stride, close, g.look)
        } else {
            View::Player(stride, close, g.look)
        },
    );
}
// Same mesh, gait, articulation and accessories as a campus character.
// No game simulation, world collision data or dummy Game needed in the menu.
pub(crate) fn fitting(s: &mut Scene, look: Look, yaw: f32, walking: bool) {
    let speed = if walking { 2.1 } else { 0. };
    let phase = s.actor_time * speed * gait::cadence(speed);
    let gait = gait::Gait::walker(phase, speed / 3.5, s.actor_time);
    body(
        s,
        Vec2::ZERO,
        0.,
        yaw,
        (phase, speed / 5.),
        Ride::Walk,
        View::Player(Some(gait), false, look),
    );
}
// Match the mission outfit and the saved campus appearance. The gloves are
// drawn with the weapon in its own pass, so the bare hands must stay hidden.
pub(crate) fn depot_student(s: &mut Scene, look: Look, arms: [DepotArm; 2]) {
    body(
        s,
        Vec2::ZERO,
        -0.048,
        0.,
        (0., 0.),
        Ride::Walk,
        View::Depot(look, arms),
    );
}

pub(crate) fn rappeller(s: &mut Scene, feet: Vec3, yaw: f32, bend: f32, look: Look) {
    body(
        s,
        feet.xz(),
        feet.y,
        yaw,
        (0., 0.),
        Ride::Walk,
        View::Rappel(bend, look),
    );
}
pub(crate) fn scooter_model(s: &mut Scene) {
    s.cube(0., 0., 0., 0.21, 0.081, 1.27, 0x21272b);
    for z in [-0.59, 0.59] {
        let p = vec3(0., -0.027, z);
        s.rod(
            p - Vec3::X * 0.054,
            p + Vec3::X * 0.054,
            0.165,
            0.165,
            0x202224,
            16,
        );
        s.ball(p, vec3(0.07, 0.15, 0.15), 0x4b5257);
    }
    s.rod(
        vec3(0., 0., -0.56),
        vec3(0., 0.99, -0.45),
        0.042,
        0.034,
        0x334047,
        12,
    );
    s.rod(
        vec3(-0.355, 0.98, -0.45),
        vec3(0.355, 0.98, -0.45),
        0.024,
        0.024,
        INK,
        10,
    );
    s.cube(0., 0.97, -0.49, 0.12, 0.12, 0.12, GOLD);
    s.cube(0., 0.144, 0.64, 0.14, 0.05, 0.045, 0xff4128);
}

fn body(s: &mut Scene, p: Vec2, y: f32, yaw: f32, walk: (f32, f32), ride: Ride, view: View) {
    let close = matches!(
        view,
        View::FirstPerson(_) | View::Player(_, true, _) | View::Sortie(_, true, _)
    );
    let look = match view {
        View::Depot(l, _)
        | View::Player(_, _, l)
        | View::Sortie(_, _, l)
        | View::Rappel(_, l)
        | View::FirstPerson(l) => Some(l),
        _ => None,
    };
    let outfit = look.unwrap_or_default();
    // Preserve the mission uniform until the player chooses their own outfit.
    let student = matches!(view, View::Depot(..) | View::Sortie(..) | View::Rappel(..))
        && [Top, Fabric, Trousers, Bag, Shoes]
            .iter()
            .all(|&p| outfit.get(p) == 0);
    let gait = match view {
        View::Player(stride, ..) | View::Sortie(stride, ..) => stride,
        View::Walker(_, _, Some(walk)) => Some(walk),
        View::External(_) if matches!(ride, Ride::Walk) => {
            Some(gait::Gait::walker(walk.0, walk.1, s.actor_time))
        }
        View::Walker(w, _, None) if matches!(ride, Ride::Walk) => Some(gait::Gait::walker(
            walk.0,
            walk.1,
            s.actor_time + w.offset(),
        )),
        _ => None,
    };
    let shirt = match view {
        View::External(color) => color,
        View::Walker(w, ..) => w.shirt(),
        View::Depot(..)
        | View::Rappel(..)
        | View::FirstPerson(_)
        | View::Player(..)
        | View::Sortie(..) => 0xff673a,
    };
    let bike = matches!(
        ride,
        Ride::EBike(..) | Ride::Scooter | Ride::ScooterAction(_)
    );
    let action = match ride {
        Ride::Action(pose) | Ride::EBike(Some(pose), _) | Ride::ScooterAction(pose) => Some(pose),
        _ => None,
    };
    let police = shirt == incident::POLICE;
    let guard = shirt == incident::GUARD || police;
    let hero = shirt == 0xff673a;
    let shirt = match shirt {
        0xff673a => outfit.shirt(),
        0xe06352 => 0x763636,
        0xf1c252 => 0xc2ae8e,
        0x2a90a7 => 0x36576a,
        0x7768bc => 0x3c3d49,
        n => n,
    };
    let walker = match view {
        View::Walker(w, ..) => Some(w),
        _ => None,
    };
    let near = !matches!(view, View::Walker(_, false, _));
    let teacher = matches!(walker, Some(Walker::Teacher(_)));
    let lecturer = matches!(walker, Some(Walker::Teacher(0)));
    let scarf = matches!(walker, Some(Walker::Teacher(1 | 3 | 4)));
    let varsity = (hero && outfit.get(Top) == 0)
        || matches!(walker,Some(Walker::Student(i)) if matches!(i%8,0|2|6));
    let track = matches!(walker, Some(Walker::Student(64..=68)));
    let trendy = walker.is_some_and(Walker::trendy);
    let feminine = matches!(walker, Some(Walker::Student(i)) if matches!(i % 8, 3 | 5 | 7));
    let summer = (look.is_some() && outfit.get(Top) == 2)
        || matches!(walker, Some(Walker::Student(i)) if i<200 && (track || matches!(i%7,1|2|4)));
    let shorts = summer && matches!(walker,Some(Walker::Student(i)) if track || i%3!=0);
    let sleeve = if varsity && !track {
        apparel::IVORY
    } else {
        shirt
    };
    let pants = if student {
        student::DENIM
    } else if hero {
        outfit.pants()
    } else if lecturer {
        0x5c5639
    } else if teacher {
        0x252e3b
    } else if trendy && feminine {
        [0x364b63, 0x6b5267, 0x7b5d46, 0x333943][walker.map_or(0, |w| match w {
            Walker::Student(i) => i % 4,
            Walker::Teacher(i) => i % 4,
        })]
    } else if let Some(Walker::Student(i)) = walker {
        [
            0x34445a, 0x867764, 0x516778, 0x444847, 0x313948, 0x42716c, 0x7b695e,
        ][(i / 2) % 7]
    } else if shirt == 0x3c3d49 {
        0x948065
    } else {
        0x343a42
    };
    let skin = walker.map_or(outfit.skin(), Walker::skin);
    let (phase, weight) = if bike { (0., 0.) } else { walk };
    let blend = action.map_or(0., |pose| pose.blend());
    let cycle = walker.map_or(0., Walker::offset) + s.actor_time;
    let idle = if near && !bike && action.is_none() {
        1. - weight
    } else {
        0.
    };
    let breath = idle * (cycle * 1.86).sin();
    let bob = (1. - blend) * 0.037 * weight * (phase.cos().abs() - 0.46) + breath * 0.0045;
    let sway = if bike {
        0.
    } else {
        (1. - blend) * (0.014 * weight * phase.cos() + idle * 0.006 * (cycle * 1.13).sin())
    };
    let (bob, sway) = gait.map_or((bob, sway), |g| (g.offset.y, g.offset.x));
    let blend_limb = |walk: [Vec3; 3], pose: [Vec3; 3]| -> [Vec3; 3] {
        std::array::from_fn(|i| walk[i].lerp(pose[i], blend))
    };
    let detail = if hero {
        24
    } else if near {
        12
    } else {
        7
    };
    s.yaw = yaw;
    s.origin = xyz(p, 0.);

    s.origin.y = y + match ride {
        Ride::Walk | Ride::Ready(_) | Ride::Action(_) => 0.048,
        Ride::Scooter | Ride::ScooterAction(_) => 0.217,
        Ride::EBike(..) => -0.045,
    };
    for side in [-1., 1.] {
        let a = if side > 0. { phase } else { phase + PI };
        let tilt = if bike {
            side * 0.15
        } else {
            0.327 * weight * a.sin() + side * 0.032 * (1. - weight)
        };
        let swing = (-a.cos()).max(0.);
        let lift = (0.098 + 0.077 * weight) * weight * swing;
        let x = side * (0.116 - 0.019 * weight) + 0.014 * weight * a.cos();
        // Shoes stay planted on the floorboard of the step-through e-bike.
        let (tilt, lift) = if matches!(ride, Ride::EBike(..)) {
            (-0.156 + side * 0.026, 0.319)
        } else {
            (tilt, lift)
        };
        let ankle = if let Ride::EBike(None, rider) = ride
            && let Some(phase) = rider.pedals
        {
            life::cycles::pedal(phase, side) + vec3(0., 0.121, 0.056)
        } else {
            vec3(x, 0.122 + lift, tilt)
        };
        let ankle = if let Ride::EBike(None, rider) = ride {
            rider.brace_foot(ankle, side)
        } else {
            ankle
        };
        let knee = vec3(
            x,
            0.49 + bob + lift * 0.64,
            tilt * 0.49 - 0.025 - lift * 0.74,
        );
        let mut hip = vec3(sway + side * 0.094, 0.878 + bob, tilt * 0.102);
        if let Ride::EBike(None, rider) = ride {
            hip = rider.body_point(hip);
        }
        let knee = if matches!(ride, Ride::EBike(..)) {
            let d = ankle - hip;
            (ankle + hip) * 0.5
                + vec3(0., -d.z, d.y).normalize_or_zero()
                    * (0.411_f32.powi(2) - d.length_squared() * 0.25)
                        .max(0.)
                        .sqrt()
        } else {
            knee
        };
        let [hip, knee, ankle] = action.map_or([hip, knee, ankle], |pose| {
            blend_limb([hip, knee, ankle], pose.leg(side, a, weight))
        });
        let ([hip, knee, ankle], pitch) = gait.map_or(([hip, knee, ankle], 0.), |g| g.leg(side));
        let (knee, ankle, pitch) = if let View::Rappel(k, _) = view {
            let knee = hip + vec3(side * 0.082, -0.264 + side * 0.045, -0.29 - side * 0.04);
            let boot = knee + vec3(side * 0.025, -0.385, 0.087 + side * 0.04);
            (
                Vec3::new(x, 0.49, -0.025).lerp(knee, k),
                ankle.lerp(boot, k),
                -0.17 * k,
            )
        } else {
            (knee, ankle, pitch)
        };
        let (x, lift, tilt) = (ankle.x, ankle.y - 0.122, ankle.z);
        if hero {
            apparel::trousers(s, hip, knee, ankle, pants);
            s.rod(
                hip + Vec3::X * side * 0.106,
                knee + Vec3::X * side * 0.083,
                0.003,
                0.003,
                if student { 0x708195 } else { 0x605e5a },
                5,
            );
        } else if shorts {
            let edge = hip.lerp(knee, 0.65);
            s.rod(hip, edge, 0.112, 0.101, pants, detail);
            s.rod(edge, knee, 0.084, 0.071, skin, detail);
            let sock = ankle.lerp(knee, 0.32);
            s.rod(knee, sock, 0.074, 0.05, skin, detail);
            s.rod(sock, ankle, 0.058, 0.053, apparel::IVORY, detail);
            s.rod(sock, sock.lerp(ankle, 0.14), 0.059, 0.059, shirt, detail);
        } else if near {
            s.sleeve(
                hip,
                knee,
                &[(0., 0.106), (0.22, 0.11), (0.77, 0.084), (1.03, 0.081)],
                pants,
                10,
            );
            s.sleeve(
                knee,
                ankle,
                &[
                    (-0.04, 0.079),
                    (0.13, 0.081),
                    (0.38, 0.085),
                    (0.83, 0.064),
                    (0.92, 0.069),
                    (1., 0.063),
                ],
                pants,
                10,
            );
        } else {
            s.rod(hip, knee, 0.108, 0.078, pants, detail);
            s.rod(knee, ankle, 0.079, 0.055, pants, detail);
        }
        if !hero {
            s.ball(
                knee,
                vec3(0.078, 0.086, 0.083),
                if shorts { skin } else { pants },
            );
        }

        let hem = ankle.lerp(knee, 0.08);
        if lecturer {
            // High polished dark-brown military riding boots.
            let boot_top = ankle.lerp(knee, 0.78);
            s.rod(ankle, boot_top, 0.068, 0.082, 0x261b14, detail);
            s.rod(
                boot_top,
                ankle.lerp(knee, 0.84),
                0.085,
                0.084,
                0x362419,
                detail,
            );
        } else {
            s.rod(ankle, hem, 0.059, 0.061, 0x202833, detail);
        }
        let shoe_mark = street::mark(s);
        if hero {
            let colors = (!student).then_some((Shoes.palette()[outfit.get(Shoes)], shirt));
            student::trainer(s, side, ankle, colors);
        } else {
            let shoe = if lecturer {
                0x241912
            } else if teacher {
                0x463530
            } else {
                0xc9c6b9
            };

            if near {
                s.loft(
                    x,
                    &[
                        (lift - 0.014, tilt - 0.061, 0.061, 0.147),
                        (lift + 0.017, tilt - 0.061, 0.069, 0.152),
                        (lift + 0.042, tilt - 0.061, 0.067, 0.151),
                    ],
                    if teacher { 0x312820 } else { 0xe7e3d9 },
                    detail,
                );
                s.loft(
                    x,
                    &[
                        (lift - 0.022, tilt - 0.06, 0.063, 0.144),
                        (lift - 0.009, tilt - 0.06, 0.067, 0.148),
                    ],
                    0x514b44,
                    detail,
                );
                for j in 0..3 {
                    s.cube(
                        x,
                        lift + 0.092 + j as f32 * 0.01,
                        tilt - 0.122 + j as f32 * 0.023,
                        0.094,
                        0.009,
                        0.009,
                        if teacher { 0x211d1a } else { 0xe8e5d9 },
                    );
                }
            }
            s.loft(
                x,
                &[
                    (lift, tilt - 0.055, 0.056, 0.125),
                    (lift + 0.036, tilt - 0.055, 0.066, 0.142),
                    (lift + 0.082, tilt - 0.055, 0.063, 0.137),
                    (lift + 0.13, tilt, 0.059, 0.082),
                    (lift + 0.14, tilt, 0.041, 0.06),
                ],
                shoe,
                detail,
            );
            s.cube(x, lift + 0.082, tilt + 0.075, 0.064, 0.024, 0.018, 0x923c2b);
            if near && !teacher {
                apparel::trainer(s, side, ankle, 0x48617b);
            }
        }
        if gait.is_some() {
            if pitch != 0. {
                let turn = Quat::from_rotation_y(-yaw);
                street::pose(
                    s,
                    shoe_mark,
                    s.origin + turn * ankle,
                    turn * Quat::from_rotation_x(pitch) * turn.inverse(),
                    Vec3::ZERO,
                );
            }
        } else if let Some(pose) = action {
            pose.shoe(s, shoe_mark, ankle, yaw);
        } else if !bike && swing > 0. {
            // A lifted heel leads the swing, then the toe rises before landing.
            let turn = Quat::from_rotation_y(-yaw);
            let pitch = -0.46 * weight * swing * (a.sin() + 0.28);
            street::pose(
                s,
                shoe_mark,
                s.origin + turn * ankle,
                turn * Quat::from_rotation_x(pitch) * turn.inverse(),
                Vec3::ZERO,
            );
        }
        if close && (bike || student && !action.is_some_and(|p| p.underwater())) {
            continue;
        }
        let run_k = ((weight - 0.35).max(0.) / 0.65).clamp(0., 1.);
        let shoulder = vec3(
            sway + 0.183 * side,
            1.36 + bob + 0.004 * breath,
            -0.028 - tilt * 0.103 - 0.025 * run_k,
        );
        let elbow = vec3(
            sway + (0.236 - 0.018 * run_k) * side,
            1.094 + bob + (0.045 + 0.042 * run_k) * weight * a.sin().abs() + 0.026 * run_k,
            if bike {
                -0.12
            } else {
                0.024 - tilt * (0.52 + 0.14 * run_k) + 0.032 * run_k
            },
        );
        let hand = vec3(
            side * (0.248 - 0.045 * run_k) + sway,
            if bike {
                0.974
            } else {
                0.837
                    + bob
                    + (0.115 + 0.075 * run_k) * weight * a.sin().abs()
                    + (0.038 + 0.085 * run_k) * weight
            },
            if bike {
                -0.446
            } else {
                -0.079 - tilt * (0.94 + 0.18 * run_k) - 0.09 * run_k + 0.008 * breath
            },
        );
        let holding = teacher && !lecturer && side < 0. && action.is_none();
        let (shoulder, elbow, hand) = if holding {
            (
                shoulder,
                vec3(-0.263, 1.09 + bob, -0.022),
                vec3(-0.10, 1.107 + bob, -0.233),
            )
        } else if let Ride::EBike(_, rider) = ride {
            let joint = rider.body_point(shoulder);
            let grip = rider.controls.center()
                + Vec3::Y * 0.06
                + Quat::from_rotation_y(-rider.bars) * rider.controls.grip(side);
            let bend = elbow + 0.55 * (joint - shoulder) + Vec3::Z * (grip.z + ebike::REACH) * 0.42;
            (joint, bend, grip)
        } else {
            (shoulder, elbow, hand)
        };
        let [shoulder, elbow, hand] = action.map_or([shoulder, elbow, hand], |pose| {
            blend_limb([shoulder, elbow, hand], pose.arm(side, a, weight))
        });
        let [shoulder, elbow, hand] = gait
            .filter(|_| !holding)
            .map_or([shoulder, elbow, hand], |g| g.arm(side));
        let (elbow, hand) = if matches!(view, View::Rappel(..)) {
            if side > 0. {
                (vec3(0.344, 1.61, -0.236), vec3(0.14, 1.785, -0.295))
            } else {
                (vec3(-0.269, 1.102, -0.112), vec3(0.024, 1.048, -0.222))
            }
        } else {
            (elbow, hand)
        };
        let (elbow, wrist, hand) = if let View::Depot(_, arms) = view {
            let arm = arms[usize::from(side > 0.)];
            (arm.elbow, arm.wrist, arm.palm)
        } else {
            (elbow, hand.lerp(elbow, 0.20), hand)
        };
        if student {
            student::arm(s, side, shoulder, elbow, wrist, hand);
        } else if look.is_some() {
            apparel::swing_arm(s, outfit, shoulder, elbow, wrist, hand);
        } else if summer {
            let edge = shoulder.lerp(elbow, 0.62);
            s.rod(shoulder, edge, 0.102, 0.092, sleeve, detail);
            s.rod(edge, edge.lerp(elbow, 0.14), 0.092, 0.092, pants, detail);
            s.rod(edge, elbow, 0.067, 0.056, skin, detail);
            s.ball(elbow, Vec3::splat(0.056), skin);
            s.rod(elbow, hand, 0.057, 0.039, skin, detail);
        } else {
            if near {
                s.sleeve_panels(
                    shoulder,
                    elbow,
                    &[
                        (-0.16, 0.078),
                        (0.04, 0.093),
                        (0.19, 0.096),
                        (0.30, 0.094),
                        (0.38, 0.093),
                        (0.417, 0.092),
                        (0.46, 0.092),
                        (0.64, 0.086),
                        (0.81, 0.082),
                        (0.89, 0.077),
                        (1.035, 0.076),
                    ],
                    if hero { 20 } else { 10 },
                    |k| match k {
                        4 if varsity || track => shirt,
                        6 if varsity || track => apparel::NAVY,
                        _ => sleeve,
                    },
                );
            } else {
                s.rod(shoulder, elbow, 0.096, 0.074, sleeve, detail);
            }
            s.ball(shoulder, vec3(0.089, 0.085, 0.093), sleeve);
            s.ball(elbow, Vec3::splat(0.074), sleeve);

            if hero {
                s.sleeve(
                    elbow,
                    wrist,
                    &[
                        (-0.06, 0.078),
                        (0.09, 0.079),
                        (0.21, 0.085),
                        (0.33, 0.079),
                        (0.48, 0.075),
                        (0.69, 0.071),
                        (0.79, 0.075),
                        (0.89, 0.067),
                        (0.97, 0.072),
                        (1., 0.057),
                    ],
                    sleeve,
                    detail,
                );
            } else if near {
                s.sleeve(
                    elbow,
                    wrist,
                    &[
                        (-0.05, 0.074),
                        (0.21, 0.08),
                        (0.74, 0.065),
                        (0.94, 0.064),
                        (1., 0.057),
                    ],
                    sleeve,
                    10,
                );
            } else {
                s.rod(elbow, wrist, 0.076, 0.058, sleeve, detail);
            }
            s.rod(
                wrist,
                wrist.lerp(hand, 0.38),
                0.052,
                0.048,
                if teacher { 0xfff2da } else { 0x2b3033 },
                detail,
            );
            if near && (varsity || track) {
                apparel::cuff(s, wrist, hand, shirt);
            }
        }
        if matches!(view, View::Depot(..)) {
            continue;
        }
        if holding {
            portrait::books(s, bob, near, scarf);
            s.ball(hand, vec3(0.055, 0.042, 0.035), skin);
            if near {
                for j in 0..4 {
                    let p = hand + vec3(0.008, 0.021 - j as f32 * 0.014, -0.022);
                    s.rod(p, p + vec3(0.052, 0.01, -0.002), 0.009, 0.006, skin, 5);
                }
            }
        } else if near
            && !bike
            && !guard
            && action.is_none_or(|p| !p.punching() && p.held().is_none())
        {
            let curl = if student {
                0.94
            } else if matches!(ride, Ride::Walk) {
                gait.map_or(0., |g| g.curl(side))
            } else {
                0.
            };
            apparel::hand(s, side, hand, wrist, skin, curl);
        } else {
            s.ball(hand, vec3(0.05, 0.065, 0.05), skin);
            s.ball(
                hand + vec3(-side * 0.042, 0.002, -0.022),
                vec3(0.021, 0.038, 0.021),
                skin,
            );
        }
        let held = match ride {
            Ride::Ready(weapon) => Some((weapon, 0.)),
            Ride::Action(pose) => pose.held(),
            _ => None,
        };
        if side > 0.
            && let Some((weapon, k)) = held
        {
            match weapon {
                incident::Weapon::Fist => {}
                incident::Weapon::Stick => {
                    let direction = traversal::Pose::stick_direction(k);
                    let slide = action.map_or(0., |pose| pose.grip_slide());
                    let grip = hand + vec3(0.02, -0.01, 0.02) - direction * slide;
                    let tip = grip + direction * 0.83;
                    s.rod(grip, tip, 0.035, 0.027, 0x74472e, 8);
                    s.cube(tip.x, tip.y, tip.z, 0.065, 0.034, 0.065, 0x9b6b45);
                }
                incident::Weapon::Stone => {
                    // Release the stone near the end of the throw rather
                    // than keeping it glued to the palm through recovery.
                    if k < weapon.impact() {
                        let stone = hand + vec3(-0.03, 0.02, -0.03);
                        s.ball(stone, Vec3::splat(0.077), 0x746e64);
                    }
                }
            }
        }
    }
    if close {
        // Draw a sealed headless torso below shoulder height so looking down in
        // first-person never sees a hollow void or clips the camera near plane.
        let torso = street::mark(s);
        s.origin += Quat::from_rotation_y(-yaw) * vec3(sway, bob, 0.);
        s.yaw -= phase.sin() * weight * if gait.is_some() { 0. } else { 1. - blend } * 0.141;
        s.loft(
            0.,
            &[
                (0.79, 0., 0.18, 0.118),
                (0.86, 0., 0.21, 0.14),
                (0.99, 0., 0.192, 0.13),
            ],
            pants,
            detail,
        );
        if student {
            student::jacket(s, true);
        } else {
            s.loft(
                0.,
                &[
                    (0.889, 0., 0.195, 0.14),
                    (0.956, 0., 0.197, 0.14),
                    (1.05, 0., 0.204, 0.143),
                    (1.18, -0.008, 0.196, 0.136),
                    (1.31, -0.018, 0.185, 0.122),
                    (1.35, -0.020, 0.115, 0.082),
                    (1.36, -0.020, 0., 0.),
                ],
                shirt,
                detail,
            );
        }
        if let Some(gait) = gait {
            gait.torso(s, torso, yaw);
        } else if let Some(pose) = action {
            pose.torso(s, torso, yaw);
        } else if let Ride::EBike(None, rider) = ride {
            rider.torso(s, torso, yaw);
        }
        return;
    }
    if matches!(ride, Ride::Scooter | Ride::ScooterAction(_)) {
        scooter_model(s);
    }
    let torso = street::mark(s);
    s.origin += Quat::from_rotation_y(-yaw) * vec3(sway, bob, 0.);
    // Keep the forward shoulder opposite the leading foot.
    s.yaw -= phase.sin()
        * weight
        * if gait.is_some() { 0. } else { 1. - blend }
        * if teacher { 0.052 } else { 0.141 };
    if hero && !student && varsity {
        s.loft(
            0.,
            &[
                (0.871, 0., 0.19, 0.134),
                (0.883, 0., 0.207, 0.146),
                (0.918, 0., 0.208, 0.144),
            ],
            0x663925,
            detail,
        );
        for k in [-1., 1.] {
            s.rod(
                vec3(k * 0.195, 1.38, 0.012),
                vec3(k * 0.206, 1.18, 0.072),
                0.004,
                0.006,
                0xb26546,
                6,
            );
            s.rod(
                vec3(k * 0.167, 1.092, -0.07),
                vec3(k * 0.139, 0.963, -0.105),
                0.009,
                0.008,
                0x663925,
                6,
            );
        }
        s.rod(
            vec3(0., 0.91, -0.155),
            vec3(0., 1.403, -0.162),
            0.009,
            0.012,
            0x522f22,
            8,
        );
    }
    s.loft(
        0.,
        &[
            (0.79, 0., 0.18, 0.118),
            (0.86, 0., 0.21, 0.14),
            (0.99, 0., 0.192, 0.13),
        ],
        pants,
        detail,
    );
    if student {
        student::jacket(s, false);
    } else {
        s.loft(
            0.,
            &[
                (0.889, 0., 0.195, 0.14),
                (0.926, 0., 0.211, 0.154),
                (0.956, 0., 0.197, 0.14),
                (0.993, 0.004, 0.211, 0.143),
                (1.028, -0.003, 0.198, 0.137),
                (1.05, 0., 0.204, 0.143),
                (1.10, 0., 0.184, 0.126),
                (1.25, -0.012, 0.209, 0.146),
                (1.39, -0.026, 0.237, 0.131),
                (1.454, -0.026, 0.168, 0.116),
                (1.48, -0.029, 0.071, 0.066),
            ],
            shirt,
            detail,
        );
    }
    s.rod(
        vec3(0., 1.397, -0.032),
        vec3(0., 1.605, -0.044),
        0.071,
        0.058,
        skin,
        detail,
    );
    if lecturer {
        portrait::military_uniform(s, shirt, near);
    } else if teacher {
        portrait::jacket(s, shirt, near, scarf);
    } else if !student && let Some(style) = look {
        apparel::top(s, style, detail);
    } else if !guard && !student {
        if near && (varsity || track) {
            apparel::jersey(s, shirt, hero);
        }
        if track {
            s.loft(
                0.,
                &[
                    (1.434, -0.022, 0.123, 0.104),
                    (1.48, -0.03, 0.085, 0.081),
                    (1.478, -0.03, 0.062, 0.066),
                ],
                apparel::IVORY,
                10,
            );
        } else if trendy {
            portrait::streetwear(s, shirt, feminine, detail);
        } else {
            portrait::hood(s, shirt, detail, hero);
        }
    }
    let head = street::mark(s);
    // A fall releases the vehicle immediately but keeps the helmet attached
    // to the head, including the tucked-hair silhouette during the roll.
    let helmet =
        matches!(ride, Ride::EBike(..)) || action.is_some_and(traversal::Pose::riding_helmet);
    let long_hair = portrait::head(
        s,
        walker,
        skin,
        near,
        look,
        guard || shirt == 0x36576a || helmet,
        action.map_or(0., traversal::Pose::eye_closure),
    );
    if helmet {
        s.loft(
            0.,
            &[(1.674, -0.041, 0.129, 0.153), (1.696, -0.041, 0.132, 0.156)],
            0x23292e,
            24,
        );
        s.loft(
            0.,
            &[
                (1.696, -0.041, 0.133, 0.157),
                (1.746, -0.041, 0.13, 0.15),
                (1.791, -0.041, 0.109, 0.13),
                (1.825, -0.041, 0.075, 0.085),
                (1.844, -0.041, 0., 0.),
            ],
            0xf1ecdc,
            24,
        );
        s.ball(vec3(0., 1.697, -0.183), vec3(0.126, 0.012, 0.076), 0x436b6c);
        s.cube(0., 1.714, 0.113, 0.071, 0.018, 0.006, 0x358782);
        for side in [-1., 1.] {
            let chin = vec3(side * 0.062, 1.533, -0.109);
            s.rod(
                vec3(side * 0.114, 1.679, -0.033),
                chin,
                0.009,
                0.009,
                0x252a31,
                6,
            );
            s.rod(chin, vec3(0., 1.513, -0.112), 0.009, 0.008, 0x252a31, 6);
        }
    } else if hero {
        for side in [-1., 1.] {
            let ear = vec3(0.098 * side, 1.608, -0.045);
            s.ball(ear, vec3(0.009, 0.015, 0.009), 0xe6e4dd);
            s.rod(
                ear,
                ear + vec3(0.004 * side, -0.025, 0.004),
                0.005,
                0.004,
                0xe6e4dd,
                6,
            );
        }
    }
    if guard || shirt == 0x36576a {
        s.loft(
            0.,
            &[
                (1.696, -0.046, 0.117, 0.148),
                (1.75, -0.046, 0.115, 0.142),
                (1.802, -0.042, 0.085, 0.105),
                (1.828, -0.04, 0., 0.),
            ],
            0x374148,
            detail,
        );
        s.ball(vec3(0., 1.706, -0.194), vec3(0.126, 0.015, 0.082), 0x343e44);
        s.cube(0., 1.719, 0.102, 0.087, 0.02, 0.012, 0x191c1d);
        s.cube(0., 1.719, 0.11, 0.017, 0.018, 0.004, 0xb19a6e);
    }
    if let Some(pose) = action.filter(|_| gait.is_none()) {
        pose.head(s, head, yaw);
    } else if near && !bike {
        let pivot = s.origin + Quat::from_rotation_y(-s.yaw) * vec3(0., 1.49, -0.04);
        let glance = (0.8 * cycle).sin() * 0.12 * idle;
        let nod = (1.74 * cycle).sin() * 0.028 * idle + 0.019 * weight * (phase * 2.).sin();
        let look = gait.map_or_else(
            || Quat::from_rotation_y(glance) * Quat::from_rotation_x(nod),
            |g| g.gaze(glance, nod),
        );
        let rot = Quat::from_rotation_y(-yaw) * look * Quat::from_rotation_y(s.yaw);
        street::pose(s, head, pivot, rot, Vec3::ZERO);
    }
    if guard {
        for side in [-1., 1.] {
            s.rod(
                vec3(side * 0.122, 1.404, -0.11),
                vec3(side * 0.119, 1.075, -0.104),
                0.028,
                0.022,
                if police { 0x6ea1ca } else { 0xc7cb53 },
                6,
            );
            s.cube(side * 0.096, 1.235, -0.161, 0.082, 0.038, 0.022, 0xe0e1cf);
        }
        s.loft(
            0.,
            &[(1.058, 0., 0.207, 0.158), (1.117, 0., 0.201, 0.148)],
            if police { 0x151e2c } else { 0xc9ce67 },
            12,
        );
        s.cube(0., 1.72, -0.191, 0.04, 0.042, 0.011, 0xe8cb86);
    } else if student {
        student::pack(s, gait);
    } else if let Some(style) = look {
        if let Some(bag) = style.bag() {
            backpack(s, true, detail, bag, gait);
        }
    } else if !teacher && !long_hair && !track {
        let bag = if hero {
            0x163955
        } else {
            match walker {
                Some(Walker::Student(i)) => [0x27303e, 0x775746, 0x405447, 0x614757][(i / 3) % 4],
                _ => 0x21282b,
            }
        };
        backpack(s, hero, detail, bag, gait.filter(|g| hero || g.pedestrian));
    }
    // Apply the same motion to every torso, including uniforms and hair.
    if let Some(gait) = gait {
        gait.torso(s, torso, yaw);
    } else if let Some(pose) = action {
        pose.torso(s, torso, yaw);
    } else if let Ride::EBike(None, rider) = ride {
        rider.torso(s, torso, yaw);
    } else if !bike && weight > 0.05 {
        let world = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + Vec3::Y * 0.878;
        let run_lean = -0.055 * weight - 0.095 * ((weight - 0.45).max(0.) / 0.55);
        let stride_roll = 0.032 * weight * phase.sin();
        let rot = world
            * Quat::from_rotation_x(run_lean)
            * Quat::from_rotation_z(stride_roll)
            * world.inverse();
        street::pose(s, torso, pivot, rot, Vec3::ZERO);
    }
}
fn backpack(s: &mut Scene, hero: bool, detail: i32, bag: u32, gait: Option<gait::Gait>) {
    for a in [-1., 1.] {
        if hero {
            // Wrap the harness continuously around the clavicle and chest.
            let anchor = vec3(a * 0.145, 1.214, -0.139);
            student::ribbon(
                s,
                &[
                    vec3(a * 0.118, 1.384, 0.146),
                    vec3(a * 0.142, 1.461, 0.067),
                    vec3(a * 0.146, 1.476, -0.029),
                    vec3(a * 0.145, 1.456, -0.098),
                    vec3(a * 0.139, 1.395, -0.147),
                    vec3(a * 0.136, 1.32, -0.15),
                    anchor,
                    vec3(a * 0.155, 1.137, -0.11),
                    vec3(a * 0.178, 1.071, -0.066),
                    vec3(a * 0.19, 1.055, 0.05),
                    vec3(a * 0.135, 1.029, 0.185),
                ],
                Vec3::X * 0.026,
                0.01,
                bag,
                dim_hex(bag, 0.56),
            );
            s.cube(anchor.x, anchor.y, -0.152, 0.054, 0.028, 0.009, 0x324051);
            s.cube(anchor.x, anchor.y, -0.158, 0.034, 0.009, 0.004, 0xc5bc9b);
            continue;
        }
        s.rod(
            vec3(a * 0.137, 1.422, 0.14),
            vec3(a * 0.15, 1.455, -0.072),
            0.033,
            0.031,
            bag,
            8,
        );
        s.rod(
            vec3(a * 0.15, 1.455, -0.072),
            vec3(a * 0.16, 1.122, -0.128),
            0.034,
            0.027,
            bag,
            8,
        );
    }
    let pack = street::mark(s);
    s.loft(
        0.,
        &[
            (0.962, 0.18, 0., 0.),
            (0.988, 0.181, 0.164, 0.091),
            (1.082, 0.19, 0.18, 0.106),
            (1.327, 0.18, 0.169, 0.089),
            (1.405, 0.15, 0.128, 0.078),
            (1.432, 0.14, 0., 0.),
        ],
        bag,
        detail,
    );
    s.loft(
        0.,
        &[
            (1.01, 0.247, 0.082, 0.05),
            (1.046, 0.25, 0.148, 0.071),
            (1.167, 0.25, 0.137, 0.068),
            (1.193, 0.241, 0.124, 0.045),
        ],
        if hero && bag == 0x163955 {
            0x295675
        } else {
            dim_hex(bag, 0.87)
        },
        detail,
    );
    if hero {
        for k in [-1., 1.] {
            s.rod(
                vec3(k * 0.141, 1.421, 0.116),
                vec3(k * 0.192, 1.121, 0.051),
                0.027,
                0.024,
                0x232629,
                10,
            );
            s.rod(
                vec3(k * 0.192, 1.121, 0.051),
                vec3(k * 0.132, 1.008, 0.21),
                0.021,
                0.03,
                0x272c2d,
                10,
            );
            s.loft(
                0.155 * k,
                &[
                    (1.04, 0.188, 0.028, 0.043),
                    (1.123, 0.19, 0.036, 0.052),
                    (1.189, 0.185, 0.033, 0.048),
                ],
                0x303536,
                12,
            );
            let zip = |i: i32| {
                let a = i as f32 * PI / 36.;
                vec3(
                    k * 0.156 * a.cos(),
                    1.187 + 0.204 * a.sin(),
                    0.221 + 0.016 * a.cos(),
                )
            };
            for j in 0..18 {
                s.rod(zip(j), zip(j + 1), 0.0035, 0.0035, 0x81796a, 5);
            }
            s.cube(k * 0.088, 1.09, 0.307, 0.012, 0.114, 0.016, 0x24292b);
        }
        portrait::bag_details(s);
        s.cube(0., 1.228, 0.279, 0.209, 0.012, 0.018, 0x8a8a78);
    }
    if hero {
        apparel::crest(s);
    } else {
        s.cube(0., 1.281, 0.271, 0.081, 0.044, 0.006, 0xb4895e);
        s.cube(0., 1.282, 0.275, 0.054, 0.01, 0.004, 0x46372b);
    }
    s.cube(0., 1.163, 0.316, 0.18, 0.009, 0.009, 0x1c2226);
    s.cube(0.077, 1.141, 0.32, 0.01, 0.044, 0.011, 0xc6b693);
    if let Some(gait) = gait {
        gait.pack(s, pack);
    }
}

#[derive(Clone, Copy)]
pub enum Ride {
    Walk,
    Ready(incident::Weapon),
    Action(traversal::Pose),
    EBike(Option<traversal::Pose>, ebike::Rider),
    ScooterAction(traversal::Pose),
    Scooter,
}

pub fn first_person_limbs(s: &mut Scene, g: &Game) {
    // The foreground pass owns both hands for guns and blades. A blade
    // clears the firearm slot but still uses exactly the same arm rig.
    if g.has_firearm_rig() {
        if g.raid.extracting()
            && !g.raid.dropping()
            && !g.raid.finished()
            && g.head_pitch >= 0.72
            && g.motion.stance != traversal::Stance::Crawl
            && g.motion.head_height() > 0.87
            && g.motion.water < 0.12
            && !g.motion.climbing()
        {
            // Keep the nearby hem below the aim line as the hips sit back.
            // The foreground pass still owns both arms and the weapon.
            let crouch = ((1.66 - g.motion.head_height()) / 0.59).clamp(0., 1.);
            let reveal = traversal::ease((g.head_pitch - 0.72) / 0.42);
            let shift =
                0.26 + 0.14 * crouch + 0.17 * traversal::ease(g.raid.ads) + 0.18 * (1. - reveal);
            player_body(
                s,
                g,
                g.p - dir(g.face) * shift,
                g.h + street::ground(g.p) - g.motion.immersion(),
                g.body_pose(),
                true,
            );
        }
        return;
    }
    let casting = g.mode == PlayMode::Invasion && g.raid.cast_pose().is_some();
    if matches!(
        g.motion.stance,
        traversal::Stance::Stand | traversal::Stance::Squat
    ) && g.motion.water < 0.12
        && (g.head_pitch > 0.28 || g.attack_timer > 0. || g.motion.climbing() || casting)
    {
        // Shift the self-body slightly behind eye center so looking straight down
        // never clips the chest or shoulders against the near plane.
        let body_p = g.p - dir(g.face) * 0.14;
        player_body(
            s,
            g,
            body_p,
            g.h + street::ground(g.p) - g.motion.immersion(),
            g.body_pose(),
            true,
        );
    }
}

// Close-up controls are world geometry. Looking sideways leaves the grips
// on the bicycle, and the same tyre and terrain transforms move the frame.
pub fn handlebars(s: &mut Scene, g: &Game) {
    let frame = (s.origin, s.yaw);
    let bars = ebike::Bars::for_game(g);
    let ride = if bars == ebike::Bars::Board {
        Ride::Scooter
    } else {
        Ride::EBike(None, ebike::Rider::for_game(g))
    };
    body(
        s,
        g.p - dir(g.face) * 0.10,
        0.,
        g.face,
        (0., 0.),
        ride,
        View::FirstPerson(g.look),
    );
    if bars == ebike::Bars::Board {
        board(s, g);
    } else {
        ebike::draw(s, g, true);
    }
    grip::draw(s, g, bars);
    (s.origin, s.yaw) = frame;
}

fn board(s: &mut Scene, g: &Game) {
    let wheel = &g.suspension;
    s.origin = xyz(g.p, 0.);
    s.yaw = g.face;
    let height = ebike::Bars::Board.center().y;
    let metal = 0xabb8ba;
    s.cube(0., 0.22, 0., 0.21, 0.081, 1.27, 0x21272b);
    s.rod(
        vec3(0., 0.18, -0.59),
        vec3(0., height, -0.56),
        0.042,
        0.032,
        INK,
        12,
    );
    ebike::Bars::Board.attach(s, g, 0.);
    s.rod(-Vec3::X * 0.235, Vec3::X * 0.235, 0.014, 0.014, metal, 16);
    s.cube(0., 0., 0., 0.069, 0.053, 0.065, 0x334147);
    s.cube(0., 0.028, 0., 0.063, 0.005, 0.022, GOLD);

    let rubber = 0x20282e;
    for k in [-1., 1.] {
        let x = Vec3::X * k;
        s.ball(
            x * 0.022 + vec3(0., 0.027, 0.021),
            Vec3::splat(0.005),
            metal,
        );
        s.rod(x * 0.202, x * 0.35, 0.022, 0.024, rubber, 16);
        for i in 0..=9 {
            let a = x * (0.204 + 0.016 * i as f32);
            s.rod(a, a + x * 0.004, 0.024, 0.024, 0x384145, 12);
        }
        s.ball(x * 0.35, vec3(0.009, 0.024, 0.024), rubber);
        let [pivot, _, tip] = ebike::Bars::Board.lever(k, wheel.lever);
        s.rod(x * 0.184, pivot, 0.022, 0.013, rubber, 10);
        s.rod(pivot, tip, 0.009, 0.006, 0x657379, 10);
        s.ball(tip, Vec3::splat(0.008), metal);
        // Bowden cables loop down from the brake levers to the fork.
        let mut prev = pivot;
        for i in 1..=12 {
            let t = i as f32 / 12.;
            let p = pivot.lerp(vec3(-k * 0.036, -0.24, 0.051), t)
                + vec3(-k * 0.07, 0.066, -0.158) * (4. * t * (1. - t));
            s.rod(prev, p, 0.0035, 0.0035, rubber, 7);
            prev = p;
        }
    }
    // Bell and thumb lever.
    s.rod(Vec3::X * 0.123, Vec3::X * 0.148, 0.019, 0.019, rubber, 12);
    s.ball(vec3(0.136, 0.027, 0.), vec3(0.032, 0.027, 0.032), 0xc9943b);
    s.ball(vec3(0.136, 0.054, 0.), Vec3::splat(0.006), rubber);
    s.cube(0.157, 0.011, 0.039, 0.022, 0.012, 0.047, rubber);
}
