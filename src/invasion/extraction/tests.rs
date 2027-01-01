use super::*;

fn round() -> Game {
    let mut g = Game::default();
    g.start_extraction();
    g
}

#[test]
fn solo_arms_stay_in_the_foreground_above_the_visible_shoes() {
    let mut g = round();
    g.raid.sortie.as_mut().unwrap().kit.blade = 1;
    for slot in [0, 2, 1, 2] {
        g.raid.select_sortie_weapon(Some(slot), false);
        g.raid.equip_anim = 1.;
        assert_eq!(g.raid.blade_active(), slot == 2);
        for pitch in [0.27, 0.29, 1., 1.35] {
            g.head_pitch = pitch;
            g.raid.player_pitch = pitch;
            let mut world = Scene::default();
            models::first_person_limbs(&mut world, &g);
            assert_eq!(
                world.parts.is_empty(),
                pitch < 0.72,
                "pitch {pitch}, slot {slot}"
            );
            // Exclude the world-space head, shoulders and raised firearm.
            assert!(
                world
                    .parts
                    .iter()
                    .flat_map(|p| &p.vertices)
                    .all(|v| v.position.is_finite() && v.position.y < g.h + 1.38)
            );
            assert!(!vfx::build_fp_arms_meshes(&g.raid, None, None).is_empty());
        }
    }
    g.leave_extraction();
    g.first_person = true;
    g.head_pitch = 1.;
    let mut world = Scene::default();
    models::first_person_limbs(&mut world, &g);
    assert!(!world.parts.is_empty(), "unarmed campus body disappeared");
}

#[test]
fn leaving_a_finished_sortie_restores_a_playable_campus() {
    let mut g = round();
    g.path = vec![ENTRY, EXITS[1]];
    g.navigate(&[]);
    assert!(g.path.is_empty());
    g.raid.outcome = Result::Won;
    g.extraction_bank = 2000;
    g.leave_extraction();
    assert!(g.mode == PlayMode::Daily && g.can_travel() && !g.raid.extracting());
    assert!(!g.raid.finished() && !g.eye_view());
    assert_eq!(g.extraction_bank, 2000);
}

#[test]
fn workshop_routes_and_sortie_progress_stay_separate() {
    let mut g = Game::default();
    g.start_workshop();
    let destination = g.journal.workshop.target().unwrap();
    g.start_extraction_at(0);
    assert!(!g.workshop_allowed());
    assert!(g.journal.workshop.target().is_none());
    g.start_workshop();
    assert!(g.journal.workshop.target().is_none());
    g.extraction_bank = 500;
    g.leave_extraction();
    assert!(g.journal.workshop.target().is_none());
    g.start_workshop();
    assert_eq!(g.target_stop(), destination);
    assert_eq!(g.extraction_bank, 500);
}

#[test]
fn smg_burst_has_consistent_cadence_and_reload_stops_fire() {
    for hz in [30, 60, 91, 144] {
        let mut g = round();
        let r = &mut g.raid;
        for _ in 0..hz {
            r.step_sortie(
                1. / hz as f32,
                Input {
                    fire: true,
                    ..Default::default()
                },
                100,
            );
        }
        assert_eq!(r.ammo[WEAPONS[0].index()], 105, "one second at {hz} Hz");
        for _ in 0..hz / 2 {
            r.step_sortie(
                1. / hz as f32,
                Input {
                    fire: true,
                    reload: true,
                    ..Default::default()
                },
                100,
            );
        }
        assert!(r.magazine.reloading());
        assert_eq!(r.ammo[WEAPONS[0].index()], 105);
    }
}

#[test]
fn plaza_round_with_live_fire_pickup_and_walkout() {
    let scene = campus::world();
    for i in 0..DROP_NAMES.len() {
        let mut g = Game::default();
        g.start_extraction_at(i);
        g.step_insertion(4.2, &scene, false);
        play_round(&mut g.raid, &scene);
    }
}

fn play_round(r: &mut Raid, scene: &Scene) {
    let dt = 1. / 60.;
    let entry = r.player;
    // Drive the same actor, firearm, collisions, timers and collection code as
    // a live round, supplying only a sequence of positions and camera inputs.
    for frame in 0..1800 {
        let enemy = r.mini_frogs.iter().min_by(|a, b| {
            a.pos
                .distance_squared(r.player)
                .total_cmp(&b.pos.distance_squared(r.player))
        });
        let goal = if r.mini_frogs_defeated < 3 {
            entry
        } else if !r.exit_ready() {
            r.sortie
                .as_ref()
                .unwrap()
                .loot
                .iter()
                .find(|l| l.kind != Kind::Supply)
                .unwrap()
                .pos
        } else {
            EXITS[1]
        };
        let p = slide(
            &scene.walls,
            r.player,
            (goal - r.player).clamp_length_max(5. * dt),
            0.38,
        );
        let eye = xyz(p, ground(p) + 1.64);
        let fwd = (enemy.unwrap().center() - eye).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let yaw = fwd.x.atan2(-fwd.z);
        let live = LivePlayer {
            pos: p,
            h: ground(p),
            eye_h: eye.y,
            face: yaw,
            yaw,
            pitch: -fwd.y.asin() - 0.06,
            first_person: true,
            cam_pos: eye,
            cam_fwd: fwd,
            cam_right: right,
            cam_up: right.cross(fwd),
            ..Default::default()
        };
        // Returning across the occupied square may draw a pursuer. Continue
        // to defend the extraction zone instead of idling through melee hits.
        let defending = r.mini_frogs_defeated >= 3;
        let input = Input {
            cast: if frame == 0 {
                Some(1)
            } else if defending && r.equipped_firearm == Some(FirearmKind::SniperRifle) {
                Some(0)
            } else {
                None
            },
            ads: true,
            fire: frame > 20 && (!defending || enemy.unwrap().pos.distance(p) < 15.),
            ..Default::default()
        };
        r.advance_with_player(dt, input, &scene.walls, false, Some(live));
        if r.finished() {
            break;
        }
    }
    assert!(
        r.won() && r.bank() >= 500,
        "from {entry:?}: {:?} at {:?}, {} frogs, {} packs",
        r.outcome,
        r.player,
        r.mini_frogs_defeated,
        r.sortie.as_ref().unwrap().packs
    );
}

#[test]
fn solo_round_keeps_roam_options_and_normal_invasion_intact() {
    let mut g = round();
    assert!(g.eye_view() && !g.can_travel());
    assert!(!g.roam_view());
    assert!(!g.raid.laser && g.raid.pickups.is_empty());
    assert!(g.raid.assimilated_students.is_empty());
    assert_eq!(g.raid.equipped_firearm, Some(WEAPONS[0]));
    g.start_extraction();
    g.start_invasion(0);
    assert!(!g.raid.extracting() && !g.eye_view());
    assert_eq!(g.raid.equipped_firearm, Some(FirearmKind::AssaultRifle));
    assert!(!g.raid.pickups.is_empty());
}

#[test]
fn real_plaza_has_clear_exits_loot_spawns_and_first_shot() {
    let scene = campus::world();
    let mut g = round();
    g.prepare_invasion_scene(&scene);
    assert_eq!(g.raid.mini_frogs.len(), 18);
    for p in EXITS.into_iter().chain([ENTRY]).chain(SUPPLIES) {
        assert!(clear(&scene.walls, p, 0.46), "blocked {:?}", p);
        assert!(
            (traversal::surface_height(p, 99.) - ground(p)).abs() < 0.95,
            "elevation {:?}",
            p
        );
    }
    assert!(
        EXITS
            .iter()
            .all(|&p| clear(&scene.walls, p, EXIT_RADIUS * 0.8))
    );
    g.raid.select_sortie_weapon(Some(1), false);
    g.raid.ads = 1.;
    g.raid.ads_toggled = true;
    let cam = g.camera(&scene.walls);
    let dir = (cam.target - cam.position).normalize();
    let live = LivePlayer {
        pos: g.p,
        h: g.h,
        eye_h: cam.position.y,
        yaw: g.yaw,
        face: g.face,
        pitch: g.head_pitch,
        first_person: true,
        cam_pos: cam.position,
        cam_fwd: dir,
        cam_right: dir.cross(cam.up).normalize(),
        cam_up: cam.up,
        ..Default::default()
    };
    let r = &mut g.raid;
    let center = r.mini_frogs[0].center();
    let ray = r.resolve_aim_point(cam.position, dir);
    assert!(
        ray.1 < 27. && ray.1 > 24.,
        "scope {:?} -> {:?}, actual {:?}",
        cam.position,
        ray,
        center
    );
    r.firearm_cd = 0.;
    for i in 0..22 {
        r.advance_with_player(
            1. / 60.,
            Input {
                fire: i == 0,
                ..Input::default()
            },
            &scene.walls,
            false,
            Some(live),
        );
    }
    assert_eq!(r.ammo[WEAPONS[1].index()], 19);
    assert_eq!(r.mini_frogs_defeated, 1);
    assert_eq!(r.sortie.as_ref().unwrap().loot.len(), SUPPLIES.len() + 1);
    assert!(!r.finished());
}

#[test]
fn reload_and_switch_never_give_free_ammo() {
    let mut g = round();
    let r = &mut g.raid;
    let k = WEAPONS[0];
    r.step_sortie(
        0.02,
        Input {
            fire: true,
            ..Default::default()
        },
        100,
    );
    assert_eq!(r.magazine.counts(k, r.ammo[k.index()]), (39, 80));
    r.step_sortie(
        0.01,
        Input {
            reload: true,
            ..Default::default()
        },
        100,
    );
    assert!(r.magazine.reloading());
    for _ in 0..10 {
        r.step_sortie(0.1, Input::default(), 100);
    }
    assert_eq!(r.magazine.counts(k, r.ammo[k.index()]), (40, 79));
    r.step_sortie(
        0.01,
        Input {
            cast: Some(1),
            ..Default::default()
        },
        100,
    );
    assert_eq!(r.equipped_firearm, Some(WEAPONS[1]));
    r.step_sortie(
        0.01,
        Input {
            cycle_weapon: true,
            ..Default::default()
        },
        100,
    );
    assert_eq!(r.equipped_firearm, Some(k));
    r.player = SUPPLIES[0];
    r.life = 60.;
    r.collect_sortie();
    assert_eq!(r.life, 95.);
    assert_eq!(r.ammo[k.index()], k.max_ammo());
    assert_eq!(r.sortie.as_ref().unwrap().packs, 0);
    r.collect_sortie();
    assert_eq!(r.life, 95.);
}

#[test]
fn secure_three_frogs_recover_pack_then_hold_without_damage() {
    let scene = campus::world();
    let mut g = round();
    g.prepare_invasion_scene(&scene);
    let r = &mut g.raid;
    let loot_pos = r.mini_frogs[0].pos;
    for i in (0..3).rev() {
        assert!(r.damage_mini_frog(i, 999.));
    }
    r.player = EXITS[0];
    r.check_exit(5.);
    assert!(!r.exit_ready() && !r.finished());
    r.player = loot_pos;
    r.collect_sortie();
    assert!(r.exit_ready());
    assert_eq!(r.bank(), 0);
    assert_eq!(r.sortie.as_ref().unwrap().value, 500);
    r.player = EXITS[0];
    r.check_exit(3.);
    r.player = ENTRY;
    r.check_exit(0.1);
    r.player = EXITS[1];
    r.check_exit(2.);
    r.hurt_typed(5., DamageType::Physical, "");
    r.check_exit(0.1);
    r.hurt = 0.;
    r.check_exit(3.);
    assert!(!r.finished());
    r.check_exit(1.);
    r.check_exit(5.);
    assert!(r.won());
    assert_eq!(r.bank(), 500);
    g.extraction_bank = r.bank();
    g.start_extraction();
    assert_eq!(g.raid.bank(), 500);
    assert!(!g.raid.exit_ready());
}

#[test]
fn death_or_timeout_forfeit_only_the_current_bag() {
    for timeout in [true, false] {
        let mut g = round();
        g.extraction_bank = 1750;
        g.start_extraction();
        let r = &mut g.raid;
        let run = r.sortie.as_mut().unwrap();
        run.drop_pack(ENTRY, true);
        r.collect_sortie();
        assert_eq!(r.sortie.as_ref().unwrap().value, 1500);
        if timeout {
            r.sortie.as_mut().unwrap().remaining = 0.01;
        } else {
            r.life = 0.;
        }
        r.step_sortie(0.02, Input::default(), 100);
        assert!(r.finished() && !r.won());
        assert_eq!(r.bank(), 1750);
        assert_eq!(r.sortie.as_ref().unwrap().value, 0);
    }
}

// Supply only movement and controller inputs. The deck, door crossing,
// encounter, hit volumes, loot, clock and exit all run in the same round.
fn hall_tick(g: &mut Game, scene: &Scene, velocity: Vec2, fire: bool) {
    let dt = 1. / 60.;
    g.library.step(dt);
    g.nearby_solids(scene);
    g.velocity = velocity;
    g.foot_step(dt, false, false);
    let eye = xyz(g.p, g.h + g.motion.head_height());
    let target = g
        .raid
        .mini_frogs
        .iter()
        .filter(|f| fire && hall::inside(f.pos))
        .min_by(|a, b| {
            a.pos
                .distance_squared(g.p)
                .total_cmp(&b.pos.distance_squared(g.p))
        });
    let fwd = target.map_or(xyz(dir(g.face), 0.), |f| (f.center() - eye).normalize());
    let right = fwd.cross(Vec3::Y).normalize();
    let yaw = fwd.x.atan2(-fwd.z);
    let live = LivePlayer {
        pos: g.p,
        h: g.h,
        eye_h: eye.y,
        face: yaw,
        yaw,
        pitch: -fwd.y.asin() - 0.06,
        first_person: true,
        cam_pos: eye,
        cam_fwd: fwd,
        cam_right: right,
        cam_up: right.cross(fwd),
        speed: velocity.length(),
        ..Default::default()
    };
    let input = Input {
        cast: fire.then_some(1),
        ads: fire,
        fire: target.is_some(),
        ..Default::default()
    };
    g.raid
        .advance_with_player(dt, input, &scene.walls, false, Some(live));
}

#[test]
fn hall_round_walks_in_collects_and_walks_back_out() {
    let scene = campus::world();
    let mut g = Game::default();
    g.start_extraction_at(2);
    g.step_insertion(0., &scene, true);
    assert!(g.library.open && g.library.slide == 1.);
    let walk = |g: &mut Game, goal: Vec2| {
        for _ in 0..900 {
            let d = goal - g.p;
            if d.length() < 0.05 {
                return;
            }
            g.face = d.x.atan2(-d.y);
            hall_tick(g, &scene, (d * 60.).clamp_length_max(7.7), false);
        }
        panic!("blocked at {:?} h={} heading for {goal:?}", g.p, g.h);
    };
    let at = |x, z| library::CENTER + pt(x, z);
    let stair = library::NORTH_STAIR_X;
    let base = at(stair, -library::ARRIVAL);
    let top = at(stair, library::NORTH_LANDING_Z);
    let porch = at(0., library::NORTH_LANDING_Z);
    let from = pt(g.p.x, base.y);
    for point in [from, base, top, porch] {
        walk(&mut g, point);
    }
    assert!(g.raid.mini_frogs.iter().all(|f| !hall::inside(f.pos)));
    walk(&mut g, at(0., -31.));
    assert!((g.h - library::DECK).abs() < 0.02);
    let residents: Vec<_> = g
        .raid
        .mini_frogs
        .iter()
        .filter(|f| hall::inside(f.pos))
        .collect();
    assert_eq!(residents.len(), 3);
    assert!(residents.iter().all(|f| f.origin().y >= library::DECK));
    for _ in 0..540 {
        hall_tick(&mut g, &scene, Vec2::ZERO, true);
        if g.raid.mini_frogs_defeated == 3 {
            break;
        }
    }
    assert_eq!(g.raid.mini_frogs_defeated, 3);
    assert!(g.raid.hitmarker_crit && g.raid.hitmarker_timer > 0.);
    let run = g.raid.sortie.as_ref().unwrap();
    let pack = run
        .loot
        .iter()
        .find(|item| hall::inside(item.pos))
        .unwrap()
        .pos;
    walk(&mut g, pack);
    assert!(g.raid.exit_ready());
    let value = g.raid.sortie.as_ref().unwrap().value;
    let other_top = at(-stair, library::NORTH_LANDING_Z);
    let other_base = at(-stair, -library::ARRIVAL);
    for point in [
        porch,
        other_top,
        other_base,
        pt(EXITS[0].x, base.y),
        EXITS[0],
    ] {
        walk(&mut g, point);
    }
    assert!(g.h.abs() < 0.1);
    for _ in 0..270 {
        hall_tick(&mut g, &scene, Vec2::ZERO, false);
    }
    assert!(g.raid.won(), "life {}, position {:?}", g.raid.life, g.p);
    assert_eq!(g.raid.bank(), value);
    g.leave_extraction();
    assert!(!g.library.open && g.library.slide == 0.);
}

#[test]
fn hall_opening_passes_aim_but_glazing_stops_a_swept_hit() {
    let scene = campus::world();
    let mut g = round();
    g.prepare_invasion_scene(&scene);
    let at = |x, z| xyz(library::CENTER + pt(x, z), library::DECK + 1.2);
    let r = &mut g.raid;
    assert!(r.hall_hit(at(0., -37.), at(0., -30.)).is_none());
    assert!(r.hit_building_at(at(0., -26.)).is_none());
    let origin = at(4., -37.);
    r.player = origin.xz();
    r.player_h = library::DECK;
    r.player_eye_h = origin.y;
    let (_, d) = r.resolve_aim_point(origin, Vec3::Z);
    assert!((1.5..3.5).contains(&d), "glazing at {d}");
    r.firearm_projs.push(FirearmProj {
        pos: origin,
        origin,
        vel: Vec3::Z * 225.,
        kind: FirearmKind::SniperRifle,
        age: 0.,
        life: 1.,
    });
    r.step_firearms(1. / 30., 120);
    assert!(r.firearm_projs.is_empty() && !r.sniper_wakes().is_empty());
    assert!(!r.buildings[6].broken);
    g.start_invasion(0);
    assert!(!g.library.open);
    assert_eq!(g.raid.hit_building_at(at(0., -26.)), Some(6));
}

#[test]
fn hall_encounter_is_once_per_round_and_loot_stays_on_its_floor() {
    let scene = campus::world();
    let mut g = round();
    g.prepare_invasion_scene(&scene);
    let r = &mut g.raid;
    let at = |x, z| library::CENTER + pt(x, z);
    r.player = at(0., 30.);
    r.player_h = library::DECK;
    r.enter_hall();
    let next = r.next_entity_id;
    let i = r
        .mini_frogs
        .iter()
        .position(|f| hall::inside(f.pos))
        .unwrap();
    let pack = r.mini_frogs[i].pos;
    assert!(r.damage_mini_frog(i, 500.));
    r.player = at(0., 37.);
    r.enter_hall();
    r.player = pack;
    r.enter_hall();
    assert_eq!(r.next_entity_id, next);
    r.player_h += 5.1;
    r.collect_sortie();
    assert_eq!(r.sortie.as_ref().unwrap().packs, 0);
    r.player_h = library::DECK;
    r.collect_sortie();
    assert_eq!(r.sortie.as_ref().unwrap().packs, 1);
    // The low desk blocks hops and low shots but leaves a clear space above.
    let a = at(0., 24.);
    let b = at(0., 28.);
    let grid = r.sortie.as_ref().unwrap().indoor_grid(a).unwrap();
    assert!(!grid.can_hit(a, b));
    let blocked = |h| r.hall_hit(xyz(a, library::DECK + h), xyz(b, library::DECK + h));
    assert!(blocked(0.6).is_some() && blocked(1.8).is_none());
}

#[test]
fn hall_gallery_prevents_contact_damage_from_frogs_below() {
    let scene = campus::world();
    let mut g = round();
    g.prepare_invasion_scene(&scene);
    let r = &mut g.raid;
    r.player = library::CENTER + pt(0., -19.);
    r.player_h = library::DECK;
    r.enter_hall();
    let frog = r
        .mini_frogs
        .iter_mut()
        .find(|f| hall::inside(f.pos))
        .unwrap();
    frog.pos = r.player + Vec2::X * 0.9;
    frog.attack_cd = 0.;
    let initial = (r.life, r.armor);
    r.player_h += 5.1;
    r.player_eye_h = r.player_h + 1.66;
    for _ in 0..90 {
        r.step_minions(1. / 60., 1., 120);
    }
    assert_eq!((r.life, r.armor), initial);
    // The same contact must still work when both actors are on the deck.
    r.player_h = library::DECK;
    r.player_eye_h = r.player_h + 1.66;
    r.step_minions(1. / 60., 1., 120);
    assert!(r.life < initial.0 && r.armor < initial.1);
}

#[test]
fn fall_damage_ignores_combat_buffs_and_uses_raid_life() {
    let mut g = Game::default();
    g.start_invasion(0);
    let r = &mut g.raid;
    r.active[0] = 2.;
    r.career.counter = 1.;
    r.armor = 70.;
    let boss = r.hp;
    assert!(!r.fall_impact(22.));
    assert_eq!((r.life, r.armor, r.hp), (78., 70., boss));
    assert!(r.fall_impact(90.));
    assert!(r.finished() && !r.won() && r.fatal_fall);
    assert!(!r.fall_impact(90.));
    assert_eq!(r.life, 0.);
}

#[test]
fn sprint_into_a_fence_costs_the_same_life_even_with_raid_speed_bonus() {
    let scene = Scene::stage();
    for raid in [false, true] {
        for (slot, speed, expected) in [(0, 5.1 * 1.34, 6.), (4, 14.25, 30.)] {
            let mut g = Game::default();
            if raid {
                g.start_extraction();
            }
            g.p = pt(-439., 87.);
            g.h = traversal::vehicle_ground(g.p);
            g.face = 0.;
            g.bike = true;
            g.borrowed = Some(crate::life::parking::Bike { row: 2, slot });
            let mult = if raid && slot == 4 {
                street::RAID_RIDE_MULT
            } else {
                1.
            };
            g.velocity = pt(0., -speed * mult);
            g.motion.solids.push(crate::traversal::Solid::new(
                g.p - Vec2::Y * 1.15,
                0.,
                pt(5., 0.1),
                0.,
                2.,
            ));
            let frame = crate::life::traffic::Frame::capture(&g);
            g.vehicle_step(0.08);
            g.step_traffic(&scene, frame, 0.08);
            let life = if raid { g.raid.life } else { g.health };
            assert_eq!(life, 100. - expected, "raid={raid} slot={slot}");
            assert!(g.bike && g.motion.spill.is_none() && !g.fell());
        }
    }
}

#[test]
fn traffic_impact_uses_sortie_life_and_never_spends_banked_value() {
    let mut g = Game {
        extraction_bank: 1750,
        ..Default::default()
    };
    g.start_extraction();
    g.raid.sortie.as_mut().unwrap().hold = 3.;
    g.raid.sortie.as_mut().unwrap().value = 925;
    let hit = crate::incident::crash::Hit::seated(5., Vec2::X, false);
    g.receive_impact(hit);
    assert_eq!(g.raid.life, 100. - hit.damage);
    assert_eq!(g.raid.sortie.as_ref().unwrap().hold, 0.);
    g.motion.crash.step(1.);
    g.receive_impact(crate::incident::crash::Hit::seated(24., Vec2::Y, false));
    assert!(g.fall_animating() && g.raid.finished() && !g.raid.won());
    assert!(g.raid.fatal_crash && !g.raid.fatal_fall);
    assert_eq!((g.health, g.raid.life, g.raid.bank()), (100., 0., 1750));
    assert_eq!(g.raid.sortie.as_ref().unwrap().value, 0);
    g.start_extraction();
    assert!(!g.fell() && !g.raid.fatal_crash && g.eye_view());
}

#[test]
fn fall_interrupts_extraction_and_only_loses_the_current_bag() {
    let mut g = Game {
        extraction_bank: 1750,
        ..Default::default()
    };
    g.start_extraction();
    let r = &mut g.raid;
    let run = r.sortie.as_mut().unwrap();
    run.hold = 3.1;
    run.value = 1500;
    assert!(!r.fall_impact(5.));
    assert_eq!(r.sortie.as_ref().unwrap().hold, 0.);
    g.h += 12.;
    for _ in 0..90 {
        g.foot_step(1. / 60., false, false);
        if g.fell() {
            break;
        }
    }
    assert!(g.fall_animating() && g.raid.finished() && !g.raid.won());
    assert_eq!((g.health, g.raid.life, g.raid.bank()), (100., 0., 1750));
    assert_eq!(g.raid.sortie.as_ref().unwrap().value, 0);
    g.start_extraction();
    assert!(!g.fell() && !g.raid.fatal_fall && g.eye_view());
}

#[test]
fn scripted_arrival_is_safe_and_falling_in_defense_banks_rewards_once() {
    let mut g = Game {
        extraction_bank: 800,
        ..Default::default()
    };
    g.deploy_defense(0);
    assert!(g.raid.dropping() && !g.raid.fall_impact(100.));
    assert_eq!(g.raid.life, 100.);
    g.step_insertion(0., &campus::world(), true);
    g.raid.sortie.as_mut().unwrap().value = 500;
    g.h += 12.;
    for _ in 0..90 {
        g.foot_step(1. / 60., false, false);
        if g.fell() {
            break;
        }
    }
    assert!(g.fall_animating() && g.raid.finished() && !g.raid.won());
    assert_eq!(g.extraction_bank, 1300);
    g.settle_bag();
    assert_eq!(g.extraction_bank, 1300);
}

#[test]
fn drowning_uses_combat_life_and_separate_defeat_reason() {
    for extraction in [true, false] {
        let mut g = Game {
            extraction_bank: 1620,
            ..Default::default()
        };
        if extraction {
            g.start_extraction();
        } else {
            g.start_invasion(0);
        }
        g.p = pt(104., -371.);
        g.h = 0.;
        g.motion.water = 1.;
        g.motion.grounded = true;
        g.raid.armor = 70.;
        if let Some(run) = g.raid.sortie.as_mut() {
            run.value = 1700;
            run.hold = 1.;
        }
        for _ in 0..318 {
            g.step_dive(0.1, true, false);
        }
        assert!(g.fell() && g.raid.finished() && !g.raid.won());
        assert!(g.raid.fatal_dive && !g.raid.fatal_fall && !g.raid.fatal_crash);
        assert_eq!((g.health, g.raid.life, g.raid.armor), (100., 0., 70.));
        if extraction {
            assert_eq!(g.raid.bank(), 1620);
            assert_eq!(g.extraction_bank, 1620);
        }
    }
}
