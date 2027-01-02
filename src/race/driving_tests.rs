use super::*;

#[test]
fn braking_turn_in_and_slide_recovery_across_frame_rates() {
    for hz in [30, 60, 144] {
        let dt = 1. / (hz * ((120 + hz - 1) / hz)) as f32;
        for trial in ["brake", "turn", "drift", "tap"] {
            let mut g = Game::default();
            g.start_race();
            let initial = g.face;
            g.velocity = dir(g.face) * 27.77778;
            let (mut peak, mut dist, mut recover) = (0f32, 0., 0.);
            for i in 0..(4. / dt) as usize {
                let t = i as f32 * dt;
                let brake = trial == "brake";
                let duration = if trial == "tap" { 0.1 } else { 0.5 };
                let turn = if !brake && t < duration { 1. } else { 0. };
                g.drive_race(
                    dt,
                    if brake { -1. } else { 0. },
                    turn,
                    trial == "drift" && t < 0.5,
                );
                let side = g.velocity.dot(dir(g.face).perp());
                let slip = side
                    .abs()
                    .atan2(g.velocity.dot(dir(g.face)).abs())
                    .to_degrees();
                peak = peak.max(slip);
                if t < 1.5 {
                    recover = slip;
                }
                dist += dt * g.velocity.length();
                if brake && g.velocity.length() < 0.001 {
                    break;
                }
            }
            let yaw = (g.face - initial).to_degrees();
            assert!(recover < 1.);
            match trial {
                "brake" => assert!((28.0..33.0).contains(&dist)),
                "turn" => assert!((27.0..32.).contains(&yaw) && peak < 10.),
                "drift" => assert!((16.0..26.).contains(&peak) && dist > 58.),
                _ => assert!((3.5..6.0).contains(&yaw)),
            }
            eprintln!(
                "{hz} {trial} dist={dist:.2} yaw={:.2} peak_slip={peak:.2} residual={recover:.2}",
                (g.face - initial).to_degrees()
            );
        }
    }
}

// Test driver sees the road, never modifies positions, speed, checkpoints or time.
fn lookahead(t: &Track, p: Vec2, mut metres: f32) -> Vec2 {
    let first = leg_at(t, p);
    let (start, _, d, len) = leg(t, first);
    metres += (p - start).dot(d).clamp(0., len);
    for j in first..first + t.pts.len() {
        let (a, _, d, len) = leg(t, j);
        if metres <= len {
            return a + metres * d;
        }
        metres -= len;
    }
    unreachable!()
}

#[test]
fn campus_three_laps_at_the_wheel() {
    let s = campus::world();
    for fps in [30, 60, 144] {
        run_three_laps(&s, fps);
    }
}

fn run_three_laps(s: &Scene, fps: usize) {
    for index in 0..COURSES {
        let t = track(index);
        let mut g = Game::default();
        g.start_circuit(index);
        let dt = 1. / fps as f32;
        let (mut hits, mut gates, mut distance) = (0, 0, 0.);
        for frame in 0..fps * 420 {
            if g.race.finished() {
                break;
            }
            if let Some(q) = g.race.quiz.as_mut() {
                if q.stage == 0 {
                    q.stage = 1
                }
                if let Some(a) = q.question().map(|a| a.right) {
                    g.race.answer(a);
                }
                g.race_step(dt, g.p, s);
                continue;
            }
            let f = dir(g.face);
            let speed = g.velocity.length();
            let target = lookahead(t, g.p, (5. + speed * 0.25).min(11.)) - g.p;
            let angle = target.dot(f.perp()).atan2(target.dot(f));
            let steer = angle - g.race.steer * 0.16;
            let steer = if steer.abs() > 0.027 {
                steer.signum()
            } else {
                0.
            };
            let (_, corner, d, _) = leg(t, leg_at(t, g.p));
            let mut reach = (corner - g.p).dot(d);
            let mut limit = 24f32;
            for i in 1..=12 {
                let (_, _, next, len) = leg(t, leg_at(t, g.p) + i);
                if next.dot(d) < 0.83 {
                    limit = (8.2f32.powi(2) + 17. * (reach - 10.).max(0.))
                        .sqrt()
                        .min(limit);
                    break;
                }
                reach += len;
                if reach > 48. {
                    break;
                }
            }
            if angle.abs() > 0.36 {
                limit = limit.min(7.5)
            }
            let gas = if speed < limit {
                1.
            } else if speed > limit + 0.6 {
                -1.
            } else {
                0.
            };
            g.nearby_solids(s);
            let prev = (g.p, g.race.wall, g.race.next);
            g.advance_car(dt, s, gas, steer, false);
            distance += g.p.distance(prev.0);
            if g.race.wall > prev.1 {
                hits += 1;
            }
            if g.race.next != prev.2 || g.race.finished() {
                gates += 1;
            }
            if (frame + 1) % (fps * 60) == 0 {
                eprintln!(
                    "{} {frame} {:?} lap {} next {} {:.1}m/s",
                    t.name, g.p, g.race.lap, g.race.next, speed
                )
            }
        }
        eprintln!(
            "{} {fps}fps time {:.2} splits {:?} penalties {:.2} distance {distance:.0}m rail_contacts {hits} gates {gates}",
            t.name, g.race.clock, g.race.splits, g.race.penalty
        );
        assert!(g.race.pace.delta.is_some());
        assert!(g.race.pace.longest <= g.race.pace.clean);
        assert!(usize::from(g.race.pace.clean) <= gates);
        assert!(hits < 4 && distance > 1500.);
        assert!(g.race.finished() && gates == t.gates.len() * usize::from(LAPS));
    }
}
