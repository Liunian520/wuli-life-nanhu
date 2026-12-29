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
        assert!(r.damage_mini_frog(i, 500.));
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
    assert!(
        r.mini_frogs
            .iter()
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
    assert_eq!((defense(r).break_time, defense(r).points), (BREAK, 1));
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

#[test]
fn five_waves_build_both_lanes_and_win_without_looting() {
    let (mut g, stock) = capture(1);
    let r = &mut g.raid;
    let mut levels = [0; 3];
    for (wave, slot) in [(2, 0), (3, 1), (4, 2), (5, 0)] {
        assert_eq!(defense(r).points, 1);
        let weapon = r.equipped_firearm;
        levels[slot] += 1;
        tick(r, Some(slot + 3));
        tick(r, Some(slot + 3)); // holding the key cannot spend a point twice
        assert_eq!(defense(r).level, levels);
        assert_eq!(defense(r).points, 0);
        assert_eq!(r.equipped_firearm, weapon);
        until(r, |r| defense(r).break_time == 0.);
        assert_eq!(defense(r).wave, wave);
        assert_eq!(defense(r).pending, 2 + 2 * usize::from(wave));
        match wave {
            2 => {
                until(r, |r| defense(r).posts[..2].iter().all(|p| p.reload > 0.));
                assert!(defense(r).runners.iter().filter(|a| a.slow > 0.).count() >= 2);
            }
            3 => {
                // A shot first travels, then damages the same tracked actor.
                until(r, |r| defense(r).posts[2].shot.is_some());
                let id = defense(r).posts[2].shot.unwrap().0;
                let hp = |r: &Raid| r.mini_frogs.iter().find(|f| f.id == id).unwrap().hp;
                let before = hp(r);
                tick(r, None);
                assert_eq!(hp(r), before);
                until(r, |r| defense(r).posts[2].shot.is_none());
                assert_eq!(hp(r), before - 26.);
                until(r, |r| defense(r).posts[3].reload > 0.);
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
            _ => assert_eq!(defense(r).level, [2, 1, 1]),
        }
        until(r, |r| defense(r).pending == 0);
        let d = defense(r);
        assert_eq!(d.runners.len(), 2 + 2 * usize::from(wave));
        for pair in d.runners.as_chunks::<2>().0 {
            assert_eq!(pair[0].troop, pair[1].troop);
        }
        assert_eq!(d.runners[0].troop, Troop::Scout);
        assert_eq!(
            d.runners.iter().filter(|a| a.troop == Troop::Medic).count(),
            if wave >= 3 { 2 } else { 0 }
        );
        assert!(
            r.mini_frogs
                .iter()
                .all(|f| f.elite == (d.troop(f.id) == Troop::Heavy))
        );
        clear_wave(r);
        assert_eq!(run(r).packs, 0);
        let n = u32::from(wave);
        assert_eq!(run(r).value, 250 * n * (n + 1));
        if wave < WAVES {
            assert!(!r.finished());
            assert_eq!((r.bank(), defense(r).break_time), (START, BREAK));
        }
    }
    assert_eq!((r.life, r.armor, run(r).kit.meds), (100., MAX_ARMOR, 5));
    assert_eq!(WEAPONS.map(|k| r.ammo[k.index()]), [300, 60]);
    settled(g, stock, true, 7500);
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
    tick(r, Some(5));
    until(r, |r| defense(r).wave == 2 && defense(r).pending == 0);
    clear_wave(r);
    until(r, |r| defense(r).wave == 3 && defense(r).pending == 0);

    let find = |r: &Raid, id| r.mini_frogs.iter().position(|f| f.id == id).unwrap();
    let frog = |r: &Raid, id| r.mini_frogs[find(r, id)];
    let [west, east, medic] = [4usize, 5, 6].map(|i| r.mini_frogs[i].id);
    assert_eq!(defense(r).troop(medic), Troop::Medic);
    let max = frog(r, west).max_hp;
    // Remove the other medic and swap this one to the front of the actor list.
    assert!(r.damage_mini_frog(7, 500.));
    assert!(r.damage_mini_frog(0, 500.));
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
    until(r, Raid::finished);
    assert!(r.life > 0.);
    assert_eq!((defense(r).wave, defense(r).hp), (2, 0.));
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
    tick(r, None);
    tick(r, None);
    assert_eq!((run(r).packs, run(r).value, r.bank()), (1, 1000, START));
    until(r, |r| defense(r).wave == 2);
    r.life = 0.;
    tick(r, None);
    assert_eq!(defense(r).hp, 100.);
    settled(g, stock, false, 1000);
}
