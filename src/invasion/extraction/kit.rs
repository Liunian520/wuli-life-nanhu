//! Deployment removes the actual loadout exactly once. Unused supplies
//! only return after extraction, never on pause, abort or a failed attempt.
use super::*;
#[cfg(test)]
use crate::armory::GUNS;
use crate::armory::{Bag, DEFAULT_GUNS};

#[derive(Default)]
pub(super) struct FieldKit {
    bag: Option<Bag>,
    pub(super) blade: u8,
    pub(super) meds: u32,
    timer: f32,
    inspect: f32,
}
impl FieldKit {
    pub(super) fn gun_slot(&self, k: FirearmKind) -> Option<usize> {
        self.bag?;
        WEAPONS.iter().position(|&kind| kind == k)
    }
}
impl Game {
    pub(crate) fn deploy(&mut self, index: usize) {
        self.start_extraction_at(index);
        let bag = self.store.issue();
        self.raid.apply_kit(bag);
    }
    pub(crate) fn settle_bag(&mut self) {
        if !self.raid.finished() {
            return;
        }
        let raid = &mut self.raid;
        let won = raid.won();
        let bank = raid.bank();
        let Some(s) = raid.sortie.as_mut() else {
            return;
        };
        let Some(mut bag) = s.kit.bag.take() else {
            return;
        };
        if s.defense.is_some() {
            // Taking the issued bag above makes both score and wallet settlement
            // single-use, whether the player retired or lost the defense.
            self.finish_guard(bank);
            return;
        }
        if !won {
            return;
        }
        self.extraction_bank = bank;
        bag.supplies = [
            raid.ammo[WEAPONS[0].index()] as u32,
            raid.ammo[WEAPONS[1].index()] as u32,
            s.kit.meds,
        ];
        // The two values (500, 1500) make the pack breakdown unambiguous.
        let count = s.packs as u32;
        let rare = (s.value.saturating_sub(count.saturating_mul(500)) / 1000).min(count);
        self.store.recover(bag, [count - rare, rare]);
    }

    /// Replay equipment events against an empty fixed scene without touching
    /// the player's save. This uses the live blade, inspection and reload clocks.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn kit_reel(&mut self, frame: usize) {
        self.start_extraction();
        let (n, id) = match frame {
            0..=71 => (frame, 1),
            72..=131 => (frame - 72, 2),
            _ => (frame - 132, 23),
        };
        if id == 23 {
            self.store.guns[id] = 1;
            self.store.equip(id);
        } else {
            self.store.blade = id as u8;
        }
        let mut temp = self.store;
        let r = &mut self.raid;
        r.apply_kit(temp.issue());
        if id != 23 {
            r.select_sortie_weapon(Some(2), false);
        }
        let dt = 1. / 120.;
        r.equip_anim = 1.;
        if id == 23 {
            r.inspect_gun();
        }
        for t in 0..=n * 4 {
            r.firearm_cd = (r.firearm_cd - dt).max(0.);
            if id != 23 {
                r.step_blade(
                    dt,
                    Input {
                        inspect: t == 64,
                        ads: t == 124 && id == 2,
                        ..Default::default()
                    },
                );
            } else {
                let k = WEAPONS[0];
                if t == 268 {
                    r.magazine.spent(k);
                    r.ammo[k.index()] -= 1;
                }
                r.magazine.advance(Some(k), r.ammo[k.index()], dt, t == 268);
                r.advance_inspect(dt, t == 268);
            }
        }
    }
    /// Rebuild each 30 Hz camera sample from the same loadout. Live fire and
    /// reload share the normal sortie update, without mutating the warehouse.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn reload_reel(&mut self, id: usize, empty: bool, frame: usize) {
        use crate::armory::Armory;
        self.start_extraction();
        let mut stash = Armory::default();
        stash.guns[id] = 1;
        stash.equip(id);
        let r = &mut self.raid;
        r.apply_kit(stash.issue());
        let k = WEAPONS[crate::armory::slot(id)];
        r.equipped_firearm = Some(k);
        r.equip_anim = 1.;
        let run = r.sortie.as_mut().unwrap();
        run.notice_time = 0.;
        run.landing = None;
        let idx = k.index();
        let (full, _) = r.magazine.counts(k, r.ammo[idx]);
        let spent = if empty { full - 1 } else { 1 };
        r.magazine.preserve_loaded(k, full - spent);
        r.ammo[idx] -= spent;
        let dt = 1. / 120.;
        let ready = (reload::ReloadMotion::new(id, empty).duration * 120.).round() as usize;
        let start = 36;
        for tick in 0..=frame * 4 {
            r.advance_with_player(
                dt,
                Input {
                    fire: (tick == start && empty) || tick == start + ready + 42,
                    reload: tick == start && !empty,
                    ..Default::default()
                },
                &[],
                true,
                None,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn gun_photo(&mut self, i: usize, actions: bool) {
        use crate::armory::Armory;
        self.start_extraction();
        let id = if actions { [8, 23, 31][i / 3] } else { i };
        let mut stash = Armory::default();
        stash.guns[id] = 1;
        stash.equip(id);
        let bag = stash.issue();
        let r = &mut self.raid;
        r.apply_kit(bag);
        let k = WEAPONS[crate::armory::slot(id)];
        r.equipped_firearm = Some(k);
        let s = r.sortie.as_mut().unwrap();
        s.notice_time = 0.;
        if !actions || i % 3 == 1 {
            s.kit.inspect = 1.19;
        }
        if actions && i % 3 == 2 {
            r.magazine.spent(k);
            r.ammo[k.index()] -= 1;
            r.magazine.advance(Some(k), r.ammo[k.index()], 0., true);
            r.magazine.advance(Some(k), r.ammo[k.index()], 0.4, false);
        }
    }
}
impl Raid {
    pub(super) fn apply_kit(&mut self, bag: Bag) {
        let run = self.sortie.as_mut().or(self.frog_kit.as_mut()).unwrap();
        run.kit = FieldKit {
            bag: Some(bag),
            blade: bag.blade,
            meds: bag.supplies[2],
            ..Default::default()
        };
        self.equipped_firearm = None;
        for (i, k) in WEAPONS.into_iter().enumerate() {
            self.ammo[k.index()] = bag.supplies[i] as u16;
            self.unlocked[k.index()] = bag.guns[i].is_some();
            if let Some(id) = bag.guns[i] {
                self.magazine.set_gun(k, id);
                self.equipped_firearm.get_or_insert(k);
            }
        }
        if self.equipped_firearm.is_none() {
            run.blade.draw(bag.blade);
            run.notify("轻装出发 · 仅携带近战武器");
        }
    }
    pub(crate) fn outfit(&self) -> (u8, u8) {
        self.rack()
            .and_then(|s| s.kit.bag)
            .map_or((0, 0), |bag| (bag.glove, bag.skin))
    }
    pub(crate) fn gun_id(&self, kind: FirearmKind) -> Option<usize> {
        let run = self.rack()?;
        let i = WEAPONS.iter().position(|&k| k == kind)?;
        Some(
            run.kit
                .bag
                .and_then(|b| b.guns[i])
                .unwrap_or(DEFAULT_GUNS[i]),
        )
    }
    pub(crate) fn use_med(&mut self) {
        if self.finished() || self.dropping() || self.life <= 0. {
            return;
        }
        let Some(r) = self.sortie.as_mut() else {
            return;
        };
        if self.life >= 100. {
            r.notify("生命已满");
        } else if r.kit.meds == 0 {
            r.notify("没有急救包");
        } else if r.kit.timer > 0. {
            r.notify("稍等片刻再使用");
        } else {
            r.kit.meds -= 1;
            r.kit.timer = 2.;
            self.life = (self.life + 45.).min(100.);
            self.heal_flash = 0.35;
            r.notify("已使用急救包");
        }
    }
    pub(crate) fn inspect_gun(&mut self) {
        if self.equipped_firearm.is_none()
            || self.finished()
            || self.dropping()
            || self.magazine.reloading()
            || self.cycling_bolt()
        {
            return;
        }
        if let Some(r) = self.rack_mut() {
            r.kit.inspect = if r.kit.inspect > 0. { 0. } else { 2.1 };
        }
    }
    pub(super) fn advance_inspect(&mut self, dt: f32, cancel: bool) {
        let cancel = cancel || self.ads_toggled || self.magazine.reloading();
        if let Some(r) = self.rack_mut() {
            r.kit.timer = (r.kit.timer - dt).max(0.);
            r.kit.inspect = if cancel {
                0.
            } else {
                (r.kit.inspect - dt).max(0.)
            };
        }
    }
    pub(in crate::invasion) fn inspection(&self) -> f32 {
        self.rack().map_or(0., |r| r.kit.inspect)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deployed_outfit_survives_weapon_switches_and_failed_rounds() {
        let mut g = Game::default();
        assert_eq!(g.raid.outfit(), (0, 0));
        let mut bank = u32::MAX;
        g.store.wear(1, 1, 1, &mut bank);
        g.deploy(0);
        assert_eq!(g.raid.outfit(), (1, 1));
        for slot in [1, 2, 0] {
            g.raid.select_sortie_weapon(Some(slot), false);
            assert_eq!(g.raid.outfit(), (1, 1));
        }
        g.raid.sortie.as_mut().unwrap().landing = None;
        g.raid.life = 0.;
        g.raid.check_exit(0.);
        g.settle_bag();
        assert_eq!(g.store.look_price(1, 1, 1), Some(0));
        g.store.enabled = [false; 2];
        g.deploy(1);
        assert!(g.raid.blade_active());
        assert_eq!(g.raid.outfit(), (1, 1));
        g.store.wear(0, 0, 0, &mut bank);
        assert_eq!(g.raid.outfit(), (1, 1), "deployment snapshots the loadout");
        g.leave_extraction();
        assert_eq!(g.raid.outfit(), (0, 0));
    }

    #[test]
    fn paid_round_returns_only_surviving_stock_once() {
        let mut g = Game::default();
        g.deploy(0);
        let r = &mut g.raid;
        let s = r.sortie.as_mut().unwrap();
        s.landing = None;
        s.packs = 3;
        s.value = 2500;
        r.ammo[WEAPONS[0].index()] -= 7;
        r.use_med();
        assert_eq!(r.sortie.as_ref().unwrap().kit.meds, 2);
        r.life = 18.;
        r.use_med();
        r.use_med();
        assert_eq!(r.life, 63.);
        r.mini_frogs_defeated = 3;
        r.player = EXITS[0];
        r.player_h = ground(r.player);
        r.check_exit(4.1);
        assert!(r.won());
        g.settle_bag();
        g.settle_bag();
        assert_eq!(g.store.packs, [2, 1]);
        assert_eq!(g.extraction_bank, 2500);
        assert_eq!(g.store.stock, [233, 40, 3]);
        assert_eq!(g.store.guns[12], 2);
        g.deploy(1);
        g.raid.life = 0.;
        g.raid.check_exit(0.);
        g.settle_bag();
        assert_eq!(g.store.guns[12], 1);
        assert_eq!(g.extraction_bank, 2500);
        g.deploy(0);
        g.leave_extraction();
        g.deploy(0);
        assert!(g.raid.blade_active());
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn reload_reel_begins_at_frame_nine_and_fires_after_return() {
        for (id, partial, empty_time) in [(23, 66, 78), (24, 57, 69), (12, 45, 57), (31, 78, 93)] {
            for (empty, ticks) in [(false, partial), (true, empty_time)] {
                let mut g = Game::default();
                let stock = g.store;
                g.reload_reel(id, empty, 9);
                let k = g.raid.equipped_firearm.unwrap();
                let early = g.raid.reload_motion().unwrap();
                assert_eq!((early.id, early.empty, early.elapsed), (id, empty, 0.));
                let total = g.raid.ammo[k.index()];
                g.reload_reel(id, empty, 9 + ticks - 1);
                assert!(g.raid.magazine.reloading());
                g.reload_reel(id, empty, 9 + ticks);
                assert!(!g.raid.magazine.reloading());
                assert_eq!(g.raid.ammo[k.index()], total);
                g.reload_reel(id, empty, 9 + ticks + 11);
                assert_eq!(g.raid.ammo[k.index()], total - 1);
                assert_eq!(g.store, stock);
            }
        }
    }
    #[test]
    fn all_gun_grips_stay_aligned_through_inspection_and_reload() {
        let cam = Some((Vec3::ZERO, Vec3::NEG_Z, Vec3::X, Vec3::Y));
        for id in 0..GUNS.len() {
            let mut game = Game::default();
            game.store.guns[id] = 1;
            game.store.equip(id);
            game.store.plan[0] = 160;
            game.deploy(0);
            let r = &mut game.raid;
            r.sortie.as_mut().unwrap().landing = None;
            let k = WEAPONS[crate::armory::slot(id)];
            r.equipped_firearm = Some(k);
            r.inspect_gun();
            for _ in 0..43 {
                assert!(!vfx::build_fp_arms_meshes(r, None, cam).is_empty());
                r.advance_inspect(0.05, false);
            }
            for empty in [false, true] {
                if empty && !crate::armory::FIELD_GUNS.contains(&id) {
                    continue;
                }
                let before = if empty { 0 } else { GUNS[id].mag - 1 };
                let total = before + 7;
                r.ammo[k.index()] = total;
                r.magazine.preserve_loaded(k, before);
                if empty {
                    assert!(r.magazine.after_shot(k, total));
                } else {
                    r.magazine.advance(Some(k), total, 0., true);
                }
                for _ in 0..=105 {
                    assert!(!vfx::build_fp_arms_meshes(r, None, cam).is_empty());
                    if !r.magazine.reloading() {
                        break;
                    }
                    r.magazine.advance(Some(k), total, 0.03, false);
                }
                assert!(!r.magazine.reloading(), "unfinished grip test for {id}");
            }
        }
    }

    #[test]
    fn gun_catalog_drives_live_magazines_projectiles_and_inspection() {
        for (id, g) in GUNS.iter().enumerate() {
            let mut game = Game::default();
            game.store.guns[id] = 1;
            game.store.equip(id);
            game.store.plan[0] = 160;
            game.deploy(0);
            let r = &mut game.raid;
            r.sortie.as_mut().unwrap().landing = None;
            let k = WEAPONS[crate::armory::slot(id)];
            r.equipped_firearm = Some(k);
            assert_eq!(r.gun_id(k), Some(id));
            let total = r.ammo[k.index()];
            assert_eq!(r.magazine.counts(k, total).0, g.mag);
            r.inspect_gun();
            assert!(r.inspection() > 0.);
            r.advance_inspect(0.01, true);
            assert_eq!(r.inspection(), 0.);
            r.fire_firearm(k);
            assert_eq!(r.firearm_projs.len(), g.pellets as usize);
            let (speed, range) = match id {
                0..=9 => (400., 102.),
                10..=16 => (450., 102.),
                17..=20 => (380., 59.4),
                21..=29 => (650., 177.1),
                30..=33 => (900., 371.25),
                34 => (80., 6.8),
                _ => unreachable!(),
            };
            for shot in &r.firearm_projs {
                assert!((shot.vel.length() - speed).abs() < 0.001);
                assert!((shot.vel.length() * shot.life - range).abs() < 0.001);
            }
            assert_eq!(r.firearm_cd, g.interval);
            assert_eq!(r.ammo[k.index()], total - 1);
            assert_eq!(r.cycling_bolt(), matches!(id, 30 | 31));
        }
    }
}
