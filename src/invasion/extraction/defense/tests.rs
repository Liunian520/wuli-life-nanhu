use super::*;
use crate::armory::Armory;

const START: u32 = 4317;

fn run(r: &Raid) -> &Sortie {
    r.sortie.as_deref().unwrap()
}

fn defense(r: &Raid) -> &Defense {
    run(r).defense.as_ref().unwrap()
}

fn tick(r: &mut Raid, cast: Option<usize>) {
    r.step_sortie(
        0.1,
        Input {
            cast,
            ..Default::default()
        },
        100,
    );
}

fn until(r: &mut Raid, condition: impl Fn(&Raid) -> bool) {
    for _ in 0..750 {
        if condition(r) {
            return;
        }
        assert!(!r.finished(), "premature end in wave {}", defense(r).wave);
        tick(r, None);
    }
    panic!(
        "wave {} stalled with {} frogs and {} pending",
        defense(r).wave,
        r.mini_frogs.len(),
        defense(r).pending
    )
}

fn stand(r: &mut Raid, p: Vec2) {
    r.player = p;
    r.player_h = floor(p);
    r.player_eye_h = r.player_h + 1.64;
}

fn clear_wave(r: &mut Raid) {
    for i in (0..r.mini_frogs.len()).rev() {
        assert!(r.damage_mini_frog(i, 9999.));
    }
    tick(r, None);
}

// Start with a real campus, collision grids and an ordinary owned loadout.
// Only the player's route and hit accuracy are scripted.
fn capture(index: usize) -> (Game, Armory) {
    let mut g = Game {
        extraction_bank: START,
        ..Default::default()
    };
    g.store.blade = 1;
    g.store.packs = [3, 2];
    let stock = g.store;
    g.deploy_defense(index);
    assert!(g.raid.dropping() && g.raid.defending());
    g.step_insertion(0., &campus::world(), true);
    assert!(!g.raid.dropping());
    assert_eq!(g.store, stock);
    let r = &mut g.raid;
    assert!(r.mini_frogs.iter().any(|f| hall::inside(f.pos)));
    assert!(r.mini_frogs.iter().any(|f| !hall::inside(f.pos)));
    assert_eq!(defense(r).wave, 1);
    assert!(r.mini_frogs.iter().filter(|f| hall::inside(f.pos)).count() >= 6);
    assert!(
        r.mini_frogs
            .iter()
            .any(|f| defense(r).troop(f.id) == Troop::Sniper && hall::inside(f.pos))
    );
    assert!(
        r.mini_frogs
            .iter()
            .filter(|f| !hall::inside(f.pos))
            .all(|f| defense(r).troop(f.id) == Troop::Regular && !f.elite)
    );
    r.life = 44.;
    r.armor = 11.;
    r.ammo[WEAPONS[0].index()] = 4;
    r.ammo[WEAPONS[1].index()] = 2;
    clear_wave(r);
    // Enemy elimination alone cannot start a defense from the square.
    assert!(!defense(r).visited);
    assert_eq!((defense(r).break_time, run(r).value), (0., 0));
    stand(r, approach::hub());
    tick(r, None);
    assert!(defense(r).visited);
    assert_eq!((defense(r).break_time, defense(r).points), (BREAK, 6));
    assert_eq!((run(r).packs, run(r).value, r.bank()), (0, 500, START));
    assert_eq!((r.life, r.armor, run(r).kit.meds), (89., 46., 3));
    assert_eq!(WEAPONS.map(|k| r.ammo[k.index()]), [124, 22]);
    (g, stock)
}

fn settled(mut g: Game, stock: Armory, won: bool, payout: u32) {
    assert!(g.raid.finished());
    assert_eq!(g.extraction_bank, START);
    assert_eq!(g.store, stock);
    for _ in 0..2 {
        assert_eq!(g.raid.won(), won);
        assert_eq!(run(&g.raid).value, payout);
        assert_eq!(g.raid.bank(), START + payout);
        g.settle_bag();
        assert_eq!(g.extraction_bank, START + payout);
        assert_eq!(g.store, stock);
        g.raid.step_result(0.1);
        g.raid.defense_progress();
        g.raid.finish_defense(!won);
    }
}

fn planner(r: &mut Raid) -> &mut Defense {
    r.sortie.as_mut().unwrap().defense.as_mut().unwrap()
}

fn launch(r: &mut Raid) {
    let d = planner(r);
    assert!(d.plan.choices.is_some());
    d.plan.choices = Some([6, 1, 4]);
    d.pick(0);
    d.command(plan::Action::Start);
    assert!(d.plan.returning);
    r.plan_input(0.1);
}

#[test]
fn defense_score_prioritizes_clears_then_partial_kills_then_clean_waves() {
    let mut d = Defense::new();
    assert_eq!(d.score(12).points(), 0);
    d.reward(12);
    assert_eq!(d.score(12).points(), 10000);
    d.begin();
    assert_eq!(d.score(17).points(), 10500);
    d.breached = true;
    d.hp = 100.; // A later repair does not erase a capture.
    d.reward(24);
    assert_eq!(d.score(24).points(), 20000);
    d.begin();
    assert!(!d.breached);
    d.reward(40);
    assert_eq!(d.score(40).points(), 30049);
    d.begin();
    assert_eq!(d.score(45).points(), 30549);
    d.flawless = 2;
    assert_eq!(d.score(44).points(), 30499);
    assert_eq!(d.score(45).points(), 30599);
    for wave in [2, 3, 5, 20, 200, 10000, u32::MAX] {
        d.wave = wave;
        d.cleared = wave - 1;
        d.flawless = wave - 2;
        let n = Defense::count_for(wave);
        assert!(n <= 84);
        assert!(d.score(40 + n).points() < 10000 * i64::from(wave));
    }
}

#[test]
fn defense_loss_counts_partial_kills_once_and_retry_resets_them() {
    let (mut g, _) = capture(0);
    let r = &mut g.raid;
    launch(r);
    until(r, |r| !r.mini_frogs.is_empty());
    assert!(r.damage_mini_frog(0, 9999.));
    r.life = 0.;
    tick(r, None);
    assert!(r.finished());
    assert_eq!(defense(r).score(r.mini_frogs_defeated).points(), 10100);
    g.settle_bag();
    assert_eq!(g.lb.board, leaderboard::BoardKey::LibraryDefense);
    g.lb.board = leaderboard::BoardKey::CampusTrial;
    g.settle_bag();
    assert_eq!(g.lb.board, leaderboard::BoardKey::CampusTrial);
    g.deploy_defense(0);
    assert_eq!(
        defense(&g.raid).score(g.raid.mini_frogs_defeated).points(),
        0
    );
    g.raid.finish_defense(false);
    g.settle_bag();
    assert_eq!(g.lb.board, leaderboard::BoardKey::CampusTrial);
}

#[test]
fn infinite_waves_preserve_quick_build_and_allow_retirement_after_six() {
    let (mut g, stock) = capture(1);
    let r = &mut g.raid;
    for (wave, slot) in [(2, 0), (3, 1), (4, 2), (5, 0), (6, 2)] {
        let weapon = r.equipped_firearm;
        // Time, loot and combat are frozen even if left indefinitely.
        for _ in 0..175 {
            tick(r, Some(4));
        }
        assert_eq!(defense(r).break_time, BREAK);
        let d = planner(r);
        let budget = d.points;
        d.quick(slot);
        assert_eq!(d.points, budget - [4, 8, 3][slot]);
        assert_eq!(r.equipped_firearm, weapon);
        launch(r);
        assert_eq!(defense(r).wave, wave);
        assert_eq!(defense(r).pending, Defense::count_for(wave));
        match wave {
            2 => {
                until(r, |r| defense(r).towers[..2].iter().all(|p| p.reload > 0.));
                assert!(defense(r).runners.iter().filter(|a| a.slow > 0.).count() >= 2);
            }
            3 => {
                // A shot first travels, then damages the same tracked actor.
                until(r, |r| defense(r).towers[2].shot.is_some());
                let id = defense(r).towers[2].shot.unwrap().0;
                let hp = |r: &Raid| r.mini_frogs.iter().find(|f| f.id == id).unwrap().hp;
                let before = hp(r);
                tick(r, None);
                assert_eq!(hp(r), before);
                until(r, |r| defense(r).towers[2].shot.is_none());
                assert_eq!(hp(r), before - 26.);
                until(r, |r| defense(r).towers[3].reload > 0.);
            }
            4 => {
                tick(r, Some(5));
                assert_eq!(defense(r).cooldown, 0.);
                until(r, |r| r.mini_frogs.iter().any(|f| f.pos.y > -160.));
                let f = r.mini_frogs.iter().find(|f| f.pos.y > -160.).unwrap();
                let (id, before) = (f.id, f.pos);
                tick(r, Some(5));
                assert!(defense(r).pulse > 0.);
                assert!(
                    r.mini_frogs
                        .iter()
                        .any(|f| f.id == id && f.pos.y < before.y)
                );
                let remaining = defense(r).cooldown;
                tick(r, Some(5));
                assert!(defense(r).cooldown > 0. && defense(r).cooldown < remaining);
            }
            _ => assert_eq!(defense(r).towers[0].level, 2),
        }
        let mut spawned = 0;
        let mut bosses = 0;
        for _ in 0..500 {
            if defense(r).pending == 0 && r.mini_frogs.is_empty() {
                break;
            }
            tick(r, None);
            assert!(r.mini_frogs.len() <= SORTIE_CAP);
            for f in &r.mini_frogs {
                let role = defense(r).troop(f.id);
                assert_eq!(f.elite, matches!(role, Troop::Heavy | Troop::Boss));
                bosses += usize::from(role == Troop::Boss);
                spawned += 1;
            }
            for i in (0..r.mini_frogs.len()).rev() {
                assert!(r.damage_mini_frog(i, 9999.));
            }
        }
        assert_eq!(spawned, Defense::count_for(wave));
        assert_eq!(bosses, usize::from(wave == 5));
        tick(r, None);
        assert_eq!(run(r).packs, 0);
        assert_eq!(run(r).value, 250 * wave * (wave + 1));
        assert!(!r.finished());
        assert_eq!((r.bank(), defense(r).break_time), (START, BREAK));
        assert!(run(r).loot.len() <= 80);
    }
    assert!(!planner(r).command(plan::Action::Cash));
    assert!(planner(r).command(plan::Action::Cash));
    r.finish_defense(true);
    assert_eq!(defense(r).score(r.mini_frogs_defeated).points(), 60099);
    assert_eq!((r.life, r.armor, run(r).kit.meds), (100., MAX_ARMOR, 5));
    assert_eq!(WEAPONS.map(|k| r.ammo[k.index()]), [724, 122]);
    settled(g, stock, true, 10500);
}

#[test]
fn scouts_lead_but_armor_hits_the_collection_harder() {
    let mut d = Defense::new();
    d.wave = 2;
    d.begin();
    let mut actors = Vec::new();
    let mut next = 1;
    d.spawn(6., &mut actors, &mut next);
    let [scout, regular, heavy] = [Troop::Scout, Troop::Regular, Troop::Heavy].map(|kind| {
        let f = actors.iter_mut().find(|f| d.troop(f.id) == kind).unwrap();
        let start = f.pos;
        let step = |d: &mut Defense, f: &mut MiniFrog| {
            d.march(0.1, std::slice::from_mut(f), approach::hub(), 0., 1.64);
        };
        step(&mut d, f);
        let moved = start.distance(f.pos);
        let before = d.hp;
        for _ in 0..600 {
            step(&mut d, f);
            if d.hp < before {
                break;
            }
        }
        assert_eq!(f.pos, approach::GOAL);
        (moved, f.max_hp, before - d.hp)
    });
    assert!(scout.0 > regular.0 && regular.0 > heavy.0);
    assert!(scout.1 < regular.1 && regular.1 < heavy.1);
    assert!(scout.2 < regular.2 && regular.2 < heavy.2);
}

#[test]
fn medic_stays_with_armor_and_stops_healing_when_pushed_or_defeated() {
    let (mut g, _) = capture(0);
    let r = &mut g.raid;
    planner(r).quick(2);
    launch(r);
    until(r, |r| defense(r).wave == 2 && defense(r).pending == 0);
    clear_wave(r);
    launch(r);
    until(r, |r| defense(r).wave == 3 && defense(r).pending == 0);

    let find = |r: &Raid, id| r.mini_frogs.iter().position(|f| f.id == id).unwrap();
    let frog = |r: &Raid, id| r.mini_frogs[find(r, id)];
    // Isolate one packet so the trailing medics cannot heal these actors.
    for i in (8..r.mini_frogs.len()).rev() {
        assert!(r.damage_mini_frog(i, 9999.));
    }
    let [west, east, medic] = [4usize, 5, 6].map(|i| r.mini_frogs[i].id);
    assert_eq!(defense(r).troop(medic), Troop::Medic);
    let max = frog(r, west).max_hp;
    // Remove the other medic and swap this one to the front of the actor list.
    assert!(r.damage_mini_frog(7, 500.));
    assert!(r.damage_mini_frog(0, 500.));
    // Reinforcements now arrive in packets. Wait for the medic to enter
    // the actual broadcast zone before testing the full healing cycle.
    until(r, |r| frog(r, medic).pos.y > -160.);
    for id in [west, east, medic] {
        assert!(!r.damage_mini_frog(find(r, id), 14.));
    }
    until(r, |r| defense(r).heal_flash(west) > 0.);
    assert_eq!(frog(r, west).hp, max - 4.);
    assert_eq!(defense(r).heal_flash(west), 1.);
    tick(r, None);
    let flash = defense(r).heal_flash(west);
    assert!(flash > 0. && flash < 1.);
    until(r, |r| defense(r).heal_flash(west) == 0.);
    until(r, |r| defense(r).heal_flash(west) > 0.);
    assert_eq!(frog(r, west).hp, max);
    assert_eq!(frog(r, east).hp, max - 14.);
    assert_eq!(frog(r, medic).hp, frog(r, medic).max_hp - 14.);

    assert!(!r.damage_mini_frog(find(r, west), 20.));
    let before = frog(r, medic).pos;
    tick(r, Some(5));
    assert!(frog(r, medic).pos.y < before.y);
    for _ in 0..26 {
        tick(r, None);
    }
    assert_eq!(frog(r, west).hp, max - 20.);
    assert!(r.damage_mini_frog(find(r, medic), 500.));
    for _ in 0..30 {
        tick(r, None);
    }
    assert_eq!(frog(r, west).hp, max - 20.);
    assert!(r.mini_frogs.iter().all(|f| f.id != medic));

    let drop = frog(r, west).pos;
    assert!(r.damage_mini_frog(find(r, west), 500.));
    assert!(
        run(r)
            .loot
            .iter()
            .any(|item| item.kind == Kind::Rare && item.pos == drop)
    );
    stand(r, drop);
    tick(r, None);
    assert_eq!((run(r).packs, run(r).value), (1, 3000));
}

#[test]
fn unguarded_runners_reach_the_collection_and_win_on_their_own() {
    let (mut g, stock) = capture(0);
    let r = &mut g.raid;
    stand(r, library::CENTER + pt(0., 7.));
    launch(r);
    until(r, Raid::finished);
    assert!(r.life > 0.);
    assert_eq!((defense(r).wave, defense(r).hp), (2, 0.));
    assert!(defense(r).breached);
    assert_eq!(defense(r).score(r.mini_frogs_defeated).points(), 10000);
    assert!(
        r.mini_frogs
            .iter()
            .any(|f| f.pos.distance(approach::GOAL) < 0.01)
    );
    settled(g, stock, false, 500);
}

#[test]
fn death_keeps_only_earned_waves_and_collected_bags_once() {
    let (mut g, stock) = capture(2);
    let r = &mut g.raid;
    let drop = run(r)
        .loot
        .iter()
        .find(|item| item.kind == Kind::Pack && hall::inside(item.pos))
        .unwrap()
        .pos;
    stand(r, drop);
    launch(r);
    tick(r, None);
    tick(r, None);
    assert_eq!((run(r).packs, run(r).value, r.bank()), (1, 1000, START));
    until(r, |r| defense(r).wave == 2);
    r.life = 0.;
    tick(r, None);
    assert_eq!(defense(r).hp, 100.);
    settled(g, stock, false, 1000);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn leader_is_animated_and_uses_the_visible_body_for_hit_tests() {
    let mut game = Game::default();
    let scene = campus::world();
    game.deploy_defense(1);
    game.step_insertion(0., &scene, true);
    let r = &mut game.raid;
    let (id, rig) = r.leader_rig().unwrap();
    assert_eq!(defense(r).troop(id), Troop::Sniper);
    let body = rig.upper_point(vec3(0., 12.6, 0.));
    let target = r.leader_target().unwrap().1;
    let ray = Vec3::Z * 2.;
    assert!(target.first_hit(body - ray, body + ray).is_some());
    let above = body + Vec3::Y * 2.5;
    assert!(target.first_hit(above - ray, above + ray).is_none());
    let index = r.mini_frogs.iter().position(|f| f.id == id).unwrap();
    assert!(r.damage_mini_frog(index, 9999.));
    assert!(r.leader_target().is_none());
    game.defense_photo(17, &scene, None);
    let (_, walk) = game.raid.leader_rig().unwrap();
    game.defense_photo(18, &scene, None);
    let (_, windup) = game.raid.leader_rig().unwrap();
    assert!(windup.hand_l.y > walk.hand_l.y && windup.hand_r.y > walk.hand_r.y);
}

#[test]
fn pollen_benefits_from_a_slow_field_built_after_it() {
    for kinds in [[0, 4], [4, 0]] {
        let mut d = Defense::new();
        d.begin();
        let mut actors = Vec::new();
        let mut next = 1;
        d.spawn(0., &mut actors, &mut next);
        let p = actors[0].pos;
        for k in kinds {
            d.towers.push(Tower::new(k, p, PI));
        }
        let mut life = 100.;
        let hits = d.operate(0.1, &mut actors, Vec2::ZERO, &mut life);
        assert_eq!(hits, vec![(actors[0].id, 18.)]);
    }
}

#[test]
fn recharging_early_does_not_replace_a_flying_book() {
    for (level, surge) in [(5, None), (4, Some(9))] {
        let mut d = Defense::new();
        d.begin();
        d.surge = surge;
        let mut actors = Vec::new();
        let mut next = 1;
        d.spawn(0., &mut actors, &mut next);
        let mut tower = Tower::new(1, actors[0].pos + pt(3., 0.), PI);
        tower.level = level;
        d.towers.push(tower);
        let mut life = 100.;
        let mut hits = Vec::new();
        for _ in 0..36 {
            hits.extend(d.operate(1. / 60., &mut actors, Vec2::ZERO, &mut life));
        }
        assert_eq!(hits, vec![(actors[0].id, 18. + 8. * level as f32)]);
    }
}

#[test]
fn packs_extend_reserves_without_refilling_the_magazine_or_the_store() {
    let (mut g, stock) = capture(1);
    let r = &mut g.raid;
    let [main, sniper] = WEAPONS;
    assert_eq!(r.round_counts(main), (4, 120));
    assert_eq!(r.round_counts(sniper), (2, 20));
    launch(r);
    let p = approach::hub();
    stand(r, p);
    let s = r.sortie.as_mut().unwrap();
    s.loot.clear();
    s.drop_pack(p, false);
    s.drop_pack(p, true);
    r.collect_sortie();
    r.collect_sortie();
    assert_eq!((run(r).packs, run(r).value), (2, 2500));
    assert_eq!(r.round_counts(main), (4, 240));
    assert_eq!(r.round_counts(sniper), (2, 32));
    r.ammo[main.index()] = u16::MAX - 1;
    r.sortie.as_mut().unwrap().drop_pack(p, true);
    r.collect_sortie();
    assert_eq!(r.round_counts(main), (4, 65535 - 1 + 90 - 4));
    assert_eq!(r.round_counts(sniper), (2, 41));
    r.ammo[main.index()] = 32768;
    r.firearm_cd = 0.;
    r.step_sortie(
        0.02,
        Input {
            fire: true,
            ..Default::default()
        },
        100,
    );
    assert_eq!(r.round_counts(main), (3, 32767 + 89 - 3));
    assert_eq!(defense(r).extra[0], 0);
    r.finish_defense(true);
    settled(g, stock, true, 4000);
}

#[test]
fn empty_mags_still_need_reload_and_packs_only_supply_carried_guns() {
    let (mut g, _) = capture(0);
    let r = &mut g.raid;
    launch(r);
    let [main, sniper] = WEAPONS;
    r.unlocked[sniper.index()] = false;
    r.ammo[sniper.index()] = 0;
    r.ammo[main.index()] = 0;
    let p = approach::hub();
    stand(r, p);
    let s = r.sortie.as_mut().unwrap();
    s.loot.clear();
    s.drop_pack(p, false);
    r.collect_sortie();
    assert_eq!(r.round_counts(sniper), (0, 0));
    assert_eq!(r.round_counts(main), (0, 30));
    assert!(!r.magazine.advance(Some(main), 30, 0.1, false));
    assert!(r.magazine.reloading());
    assert!(r.magazine.advance(Some(main), 30, 1., false));
    assert_eq!(r.round_counts(main), (30, 0));
}
