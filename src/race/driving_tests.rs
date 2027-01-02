use super::*;

#[test]
fn race_damage_flashes_like_daily_only_when_health_drops() {
    let mut daily = Game::default();
    daily.lose_health(1.);
    assert!(daily.damage_flash > 0.);

    let mut g = Game::default();
    g.start_circuit(0);
    g.race.phase = Phase::Running;
    g.hurt_driver(14.);
    assert_eq!(g.damage_flash, 0.);
    g.hurt_driver(30.);
    assert_eq!(g.damage_flash, daily.damage_flash);
    assert_eq!(g.health, 61.);

    // Repeated physics probes may only refresh the flash on additional loss.
    g.damage_flash *= 0.5;
    g.hurt_driver(29.);
    assert_eq!(g.damage_flash, daily.damage_flash * 0.5);
    g.hurt_driver(32.);
    assert_eq!(g.damage_flash, daily.damage_flash);
    assert_eq!(g.health, 54.);
    g.stop_race();
    assert_eq!(g.damage_flash, 0.);
}

#[test]
fn race_crash_freezes_the_attempt_without_finishing_or_healing_on_reset() {
    let scene = Scene::stage();
    for index in 0..COURSES {
        let mut g = Game::default();
        g.start_circuit(index);
        g.hurt_driver(NITRO_TOP);
        assert_eq!(g.health, 100., "grid is protected");
        assert_eq!(g.damage_flash, 0.);
        g.race.phase = Phase::Running;
        g.race.clock = 131.;
        g.race.lap = LAPS;
        g.race.next = 0;
        g.race.boost = 1.;
        g.velocity = dir(g.face) * NITRO_TOP;
        g.hurt_driver(NITRO_TOP);
        assert!(g.race.ended() && !g.race.finished());
        assert!(!g.event_active());
        assert_eq!(g.toast, "马房山车神的来时路");
        assert_eq!((g.health, g.race.boost, g.velocity), (0., 0., Vec2::ZERO));
        let gate = &track(index).gates[0];
        let d = dir(gate.heading);
        g.p = gate.at + d;
        g.race_step(0.1, gate.at - d, &scene);
        g.recover_race();
        assert_eq!((g.health, g.race.clock, g.race.done_laps()), (0., 131., 0));
        assert!(!g.race.burn() && !g.race.finished());
        g.race.restart_on(index, 3);
        g.place_on_grid();
        assert_eq!(g.race.phase(), Phase::Countdown);
        assert_eq!(g.damage_flash, 0.);
        assert_eq!((g.health, g.race.hurt_timer, g.race.clock), (100., 0., 0.));
        g.race.phase = Phase::Running;
        g.hurt_driver(NITRO_TOP);
        g.stop_race();
        assert!(g.health == 100. && !g.driving && !g.event_active());
    }
}

#[test]
fn race_crash_first_contact_does_not_depend_on_barrier_penetration() {
    let scene = campus::roads_only();
    let at = track(0).barriers[0];
    let mut remaining = None;
    for hz in [15, 30, 60, 144] {
        let mut g = Game::default();
        g.start_circuit(0);
        g.race.phase = Phase::Running;
        let dt = 1. / hz as f32;
        let old = at + Vec2::Y * (BARRIER_RADIUS + 0.01);
        g.velocity = -Vec2::Y * 37.;
        g.p = old + g.velocity * dt;
        g.race_step(dt, old, &scene);
        assert!(g.health < 100.);
        assert!(g.damage_flash > 0.);
        assert_eq!(g.health, *remaining.get_or_insert(g.health));
    }
}

#[test]
fn race_crash_movable_barrier_can_end_a_run_but_a_clip_or_cone_cannot() {
    let t = track(0);
    let scene = Scene::stage();
    for (at, offset, fatal) in [
        (t.cones[0], 0., false),
        (t.barriers[0], BARRIER_RADIUS - 0.08, false),
        (t.barriers[0], 0., true),
    ] {
        let mut g = Game::default();
        g.start_circuit(0);
        g.race.phase = Phase::Running;
        g.health = 5.;
        g.p = at + Vec2::X * offset;
        g.velocity = -Vec2::Y * 37.;
        g.race_step(0.07, g.p + Vec2::Y * 2.5, &scene);
        assert!(g.race.penalty > 0.);
        assert_eq!(g.race.ended(), fatal);
        assert_eq!(g.health, if fatal { 0. } else { 5. });
        assert_eq!(g.damage_flash > 0., fatal);
    }
}

#[test]
fn race_crash_uses_closing_speed_and_keeps_damage_through_recovery() {
    let mut g = Game::default();
    g.start_circuit(0);
    g.race.phase = Phase::Running;
    let rail = track(0).grid + Vec2::Y * track(0).half;
    for velocity in [pt(0., 10.), pt(45., 3.), pt(0., -26.)] {
        g.p = rail;
        g.velocity = velocity;
        g.clamp_track();
        assert_eq!(g.health, 100.);
        assert_eq!(g.damage_flash, 0.);
    }
    g.p = rail;
    g.velocity = pt(0., 30.);
    g.clamp_track();
    let after = g.health;
    assert!(after > 0. && after < 100.);
    assert!(g.damage_flash > 0.);
    g.p = rail;
    g.velocity = pt(0., 30.);
    g.clamp_track();
    assert_eq!(g.health, after);
    g.recover_race();
    assert_eq!(g.health, after);
    assert_eq!(g.race.added_ms, 3000);
    g.race_step(1., g.p, &Scene::stage());
    g.p = rail;
    g.velocity = pt(0., 30.);
    g.clamp_track();
    assert_eq!(g.health, 2. * after - 100.);
    g.stop_race();
    assert_eq!(g.health, 100.);
}

#[test]
fn race_crash_into_a_solid_consumes_one_hit_at_all_frame_rates() {
    let scene = Scene::stage();
    for fps in [15, 30, 60, 144] {
        let mut g = Game::default();
        g.start_circuit(0);
        g.race.phase = Phase::Running;
        g.velocity = Vec2::X * 32.;
        g.motion.solids.push(traversal::Solid::new(
            g.p + Vec2::X * 2.4,
            0.,
            pt(0.1, 6.),
            g.h,
            g.h + 2.,
        ));
        let dt = 1. / fps as f32;
        g.advance_car(dt, &scene, 1., 0., false);
        let after = g.health;
        assert!((45. ..75.).contains(&after), "{fps} Hz: {after}");
        assert!(g.damage_flash > 0.);
        for _ in 0..fps {
            g.advance_car(dt, &scene, 1., 0., false);
        }
        assert_eq!(g.health, after);
        assert_eq!(g.motion.wall_hit.speed, 0.);
        g.stop_race();
        assert_eq!(g.motion.wall_hit.speed, 0.);
    }
}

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
