use super::*;

#[test]
fn every_gun_is_bought_once_and_equipped_in_the_matching_slot() {
    for (id, gun) in GUNS.iter().enumerate() {
        let mut a = Armory::default();
        let i = slot(id);
        a.enabled[i] = false;
        a.plan[i] = 0;
        let before = a;
        let mut wallet = gun.price - 1;
        a.buy_gun(id, &mut wallet);
        assert_eq!((a, wallet), (before, gun.price - 1));
        wallet += 1;
        a.buy_gun(id, &mut wallet);
        assert_eq!(wallet, 0);
        assert_eq!(a.guns[id], before.guns[id] + 1);
        assert_eq!(a.bag().guns[i], Some(id));
        assert_eq!(a.plan[i], STEP[i]);
        assert_eq!(a.selected[1 - i], before.selected[1 - i]);
        assert_eq!(a.stock, before.stock);
    }
}

#[test]
fn supply_purchases_are_atomic_even_when_nearly_full() {
    for (i, cost) in PRICE.into_iter().enumerate() {
        let mut a = Armory::default();
        let mut wallet = cost - 1;
        let before = a;
        a.buy_supply(i, &mut wallet);
        assert_eq!((a, wallet), (before, cost - 1));
        wallet = cost;
        a.stock[i] = u32::MAX - STEP[i];
        a.buy_supply(i, &mut wallet);
        assert_eq!((wallet, a.stock[i]), (0, u32::MAX));
        let full = a;
        wallet = u32::MAX;
        a.buy_supply(i, &mut wallet);
        assert_eq!((a, wallet), (full, u32::MAX));
    }
    let mut full = Armory::default();
    full.guns[0] = u32::MAX;
    let before = full;
    let mut wallet = u32::MAX;
    full.buy_gun(0, &mut wallet);
    assert_eq!((full, wallet), (before, u32::MAX));
}

#[test]
fn preview_does_not_spend_and_extraction_returns_only_leftovers() {
    let mut a = Armory::default();
    let before = a;
    let preview = a.bag();
    assert_eq!(preview.guns, DEFAULT_GUNS.map(Some));
    assert_eq!(a, before);
    let mut deployed = a.issue();
    assert_eq!(preview, deployed);
    for id in DEFAULT_GUNS {
        assert_eq!(a.guns[id], before.guns[id] - 1);
    }
    for (i, n) in deployed.supplies.iter().enumerate() {
        assert_eq!(a.stock[i] + n, before.stock[i]);
    }
    let spent = [17, 3, 1];
    for (n, used) in deployed.supplies.iter_mut().zip(spent) {
        *n -= used;
    }
    a.recover(deployed, [2, 1]);
    let mut expected = before;
    expected.packs = [2, 1];
    for (n, used) in expected.stock.iter_mut().zip(spent) {
        *n -= used;
    }
    assert_eq!(a, expected);
    a.unpack();
    expected.packs = [0; 2];
    for (n, gain) in expected.stock.iter_mut().zip([30, 5, 3]) {
        *n += gain;
    }
    assert_eq!(a, expected);
    a.unpack();
    assert_eq!(a, expected, "the same packs must not be opened twice");
}

#[test]
fn an_empty_slot_cannot_consume_its_ammunition_or_spawn_a_free_gun() {
    let mut a = Armory {
        stock: [3, 0, 1],
        ..Default::default()
    };
    let before = a;
    a.equip(0);
    assert_eq!(a, before);
    let bag = a.issue();
    assert_eq!(bag.guns, [Some(DEFAULT_GUNS[0]), None]);
    assert_eq!(bag.supplies, [3, 0, 1]);
    assert_eq!(a.stock, [0; 3]);
    assert_eq!(a.guns[DEFAULT_GUNS[1]], before.guns[DEFAULT_GUNS[1]]);
    a.stock = [50, 10, 0];
    a.enabled[0] = false;
    a.guns[DEFAULT_GUNS[1]] = 0;
    let before = a;
    assert_eq!(a.issue(), Bag::default());
    assert_eq!(a, before);
    a.enabled[0] = true;
    a.plan[0] = 0;
    assert_eq!(a.bag().guns, [None, None]);
}

#[test]
fn plans_clamp_and_step_back_from_a_partial_final_bundle() {
    for (i, cap) in CAPS.into_iter().enumerate() {
        let mut a = Armory::default();
        for _ in 0..20 {
            a.adjust(i, true);
        }
        assert_eq!(a.plan[i], cap);
        a.adjust(i, false);
        assert_eq!(a.plan[i], (cap - 1) / STEP[i] * STEP[i]);
        for _ in 0..20 {
            a.adjust(i, false);
        }
        assert_eq!(a.plan[i], 0);
        a.adjust(i, true);
        assert_eq!(a.plan[i], STEP[i]);
    }
}

#[test]
fn lost_kits_do_not_take_permanent_blades_and_equipping_twice_is_free() {
    let mut a = Armory::default();
    let mut wallet = 0;
    for id in 0..KNIVES.len() {
        if !a.owns(id) {
            wallet = blade_price(id) - 1;
            let before = a;
            a.knife(id, &mut wallet);
            assert_eq!((a, wallet), (before, blade_price(id) - 1));
            wallet += 1;
        }
        a.knife(id, &mut wallet);
        assert!(a.owns(id));
        assert_eq!((wallet, a.bag().blade), (0, id as u8));
        a.knife(0, &mut wallet);
        a.knife(id, &mut wallet);
        assert_eq!((wallet, a.issue().blade), (0, id as u8));
    }
    assert_eq!(a.bag().guns, [None; 2]);
    assert_eq!(a.bag().supplies, [0; 3]);
    assert_eq!(a.knives, (1u32 << KNIVES.len()) - 1);
}

#[test]
fn outfit_purchase_is_atomic_and_finish_ownership_is_shared_across_blades() {
    let mut a = Armory::default();
    let starter = a;
    assert_eq!(a.look_price(0, 0, 0), Some(0));
    let total = blade_price(7) + GLOVES[1].price + SKINS[1].price;
    assert_eq!(a.look_price(7, 1, 1), Some(total));
    let mut wallet = total - 1;
    a.wear(7, 1, 1, &mut wallet);
    assert_eq!((a, wallet), (starter, total - 1));
    wallet += 1;
    a.wear(7, 1, 1, &mut wallet);
    assert_eq!(wallet, 0);
    assert!(a.owns(7));
    assert_eq!((a.gloves, a.skins), (3, 3));
    assert_eq!(a.look_price(7, 1, 1), Some(0));
    assert_eq!(a.look_price(14, 1, 1), Some(blade_price(14)));
    a.knife(1, &mut wallet);
    assert_eq!((a.blade, a.glove, a.skin, wallet), (1, 1, 1, 0));
    a.wear(0, 0, 0, &mut wallet);
    a.wear(7, 1, 1, &mut wallet);
    let bag = a.issue();
    assert_eq!((bag.blade, bag.glove, bag.skin, wallet), (7, 1, 1, 0));
    a.wear(1, 0, 0, &mut wallet);
    a.recover(bag, [0, 0]);
    assert_eq!((a.blade, a.glove, a.skin), (1, 0, 0));
    assert_eq!(a.look_price(7, 1, 1), Some(0));
}

#[test]
fn independent_glove_and_finish_purchases_charge_each_item_once() {
    let mut a = Armory::default();
    let mut wallet = u32::MAX;
    for (i, glove) in GLOVES.iter().enumerate().skip(1) {
        let before = wallet;
        assert_eq!(a.look_price(1, i as u8, 0), Some(glove.price));
        a.wear(1, i as u8, 0, &mut wallet);
        assert_eq!(a.look_price(2, i as u8, 0), Some(0));
        assert_eq!((a.glove, wallet), (i as u8, before - glove.price));
    }
    for (i, skin) in SKINS.iter().enumerate().skip(1) {
        let before = wallet;
        assert_eq!(a.look_price(2, a.glove, i as u8), Some(skin.price));
        a.wear(2, a.glove, i as u8, &mut wallet);
        assert_eq!(a.look_price(1, 0, i as u8), Some(0));
        assert_eq!((a.skin, wallet), (i as u8, before - skin.price));
    }
    for (blade, glove, skin) in [
        (KNIVES.len() as u8, 0, 0),
        (1, GLOVES.len() as u8, 0),
        (1, 0, SKINS.len() as u8),
        (u8::MAX, u8::MAX, u8::MAX),
    ] {
        let before = (a, wallet);
        assert_eq!(a.look_price(blade, glove, skin), None);
        a.wear(blade, glove, skin, &mut wallet);
        assert_eq!((a, wallet), before);
    }
}

#[test]
fn stacked_rewards_never_wrap_inventory() {
    let mut a = Armory {
        stock: [u32::MAX - 1; 3],
        guns: [u32::MAX; GUNS.len()],
        packs: [u32::MAX - 2; 2],
        ..Default::default()
    };
    a.recover(a.bag(), [5, 7]);
    assert_eq!(a.packs, [u32::MAX; 2]);
    assert_eq!(a.guns, [u32::MAX; GUNS.len()]);
    assert_eq!(a.stock, [u32::MAX; 3]);
    a.stock = [0; 3];
    a.unpack();
    assert_eq!(a.stock, [u32::MAX; 3]);
    assert_eq!(a.packs, [0; 2]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn save_round_trip_preserves_selection_ownership_loot_and_partial_loads() {
    let mut a = Armory {
        packs: [3, 7],
        ..Default::default()
    };
    let mut wallet = u32::MAX;
    a.buy_gun(0, &mut wallet);
    a.buy_gun(32, &mut wallet);
    a.knife(KNIVES.len() - 1, &mut wallet);
    a.wear(2, 1, 1, &mut wallet);
    a.wear(
        1,
        (GLOVES.len() - 1) as u8,
        (SKINS.len() - 1) as u8,
        &mut wallet,
    );
    a.enabled[1] = false;
    a.issue();
    a.adjust(2, true);
    a.stock[1] = u32::MAX;
    for bank in [0, wallet, u32::MAX] {
        assert_eq!(Armory::decode(&a.encode(bank)), Some((bank, a)));
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn reject_invalid_save_lengths_numbers_masks_slots_and_plans() {
    let raw = Armory::default().encode(73);
    assert!(raw.starts_with("NANHU3 "));
    for invalid in [
        "",
        "73",
        "NANHU2",
        &format!("{raw} 1"),
        &raw[..raw.rfind(' ').unwrap()],
    ] {
        assert_eq!(Armory::decode(invalid), None);
    }
    // Indices include the version tag at position zero.
    for (index, value) in [
        (0, "NANHU4"),
        (0, "NANHU2"),
        (1, "-1"),
        (1, "4294967296"),
        (2, "6"),
        (2, "4294967295"),
        (3, "3"),
        (3, "255"),
        (4, "31"),
        (5, "12"),
        (4, "4294967295"),
        (5, "999"),
        (6, "2"),
        (7, "2"),
        (8, "301"),
        (9, "61"),
        (10, "6"),
        (11, "abc"),
        (15, "-1"),
        (16, "0.5"),
        (16 + GUNS.len(), "1"),
        (17 + GUNS.len(), "1"),
        (16 + GUNS.len(), "256"),
        (17 + GUNS.len(), "4294967295"),
        (18 + GUNS.len(), "0"),
        (19 + GUNS.len(), "0"),
    ] {
        let mut fields: Vec<_> = raw.split_whitespace().collect();
        fields[index] = value;
        assert_eq!(
            Armory::decode(&fields.join(" ")),
            None,
            "field {index} = {value}"
        );
    }
    for (i, count) in [(18, GLOVES.len()), (19, SKINS.len())] {
        if let Some(bit) = 1u32.checked_shl(count as u32) {
            let mut fields: Vec<_> = raw.split_whitespace().collect();
            let mask = (bit | 1).to_string();
            fields[i + GUNS.len()] = &mask;
            assert_eq!(Armory::decode(&fields.join(" ")), None);
        }
    }
}
