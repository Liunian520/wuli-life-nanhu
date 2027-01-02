//! A short solo sortie. The map, animated frog hit volumes and firearms are
//! shared with Invasion. The clock, packs, extraction and rewards are independent.
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Hazard {
    Landing,
    Traffic,
    Drowning,
}

mod approach;
mod barricade_art;
mod barricades;
pub(super) use barricades::barricades;
mod blade;
mod defense;
pub(crate) use defense::Troop;
impl Raid {
    pub(in crate::invasion) fn troop(&self, id: u32) -> Troop {
        self.sortie
            .as_ref()
            .and_then(|s| s.defense.as_ref())
            .map_or(Troop::Regular, |d| d.troop(id))
    }
    pub(in crate::invasion) fn heal_flash(&self, id: u32) -> f32 {
        self.sortie
            .as_ref()
            .and_then(|s| s.defense.as_ref())
            .map_or(0., |d| d.heal_flash(id))
    }
}
mod fixtures;
pub(super) use blade::Pose as BladePose;
mod display;
mod hall;
mod helicopter;
mod insertion;
mod kit;
#[cfg(not(target_arch = "wasm32"))]
mod movement_preview;
mod pace;
mod sniper;
mod waves;
pub(super) use hall::{ACTOR_CAP, floor};
use sniper::{Impact, Sniper};
pub(super) use sniper::{WAKE_TIME, Wake};
pub(super) use waves::alert_radius;
pub(super) const SORTIE_CAP: usize = 24;
#[cfg(test)]
mod tests;

const ENTRY: Vec2 = Vec2::new(0., -162.);
const EXITS: [Vec2; 2] = [Vec2::new(-15., -73.), Vec2::new(24., -166.)];
const EXIT_RADIUS: f32 = 4.;
const HOLD: f32 = 4.;
const PICKUP_RADIUS: f32 = 2.15;
const GUARD_REACH: f32 = 4.;
const CLEAR_REACH: f32 = 10.;
const DURATION: f32 = 480.;
const WEAPONS: [FirearmKind; 2] = [FirearmKind::Smg, FirearmKind::SniperRifle];
// Both unarmed slots have no firearm. Only the borrowed invasion loadout
// can use the major attack, so the saved library slots stay 0, 1 and 2.
const BLADE_SLOT: usize = WEAPONS.len();
pub(super) const MAJOR_SLOT: usize = BLADE_SLOT + 1;
const SUPPLIES: [Vec2; 5] = [
    Vec2::new(-10., -145.),
    Vec2::new(19., -115.),
    Vec2::new(-24., -94.),
    Vec2::new(8., -184.),
    Vec2::new(17., -78.),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Supply,
    Pack,
    Rare,
}
struct Loot {
    pos: Vec2,
    kind: Kind,
}
pub(super) struct Sortie {
    previous_view: bool,
    drop_index: usize,
    landing: Option<insertion::Landing>,
    waves: waves::Waves,
    hall: Option<hall::Hall>,
    defense: Option<defense::Defense>,
    sniper: Sniper,
    kit: kit::FieldKit,
    blade: blade::Blade,
    // Stable actor ID and remaining stagger + immunity. Never saved between waves.
    blade_staggers: Vec<(u32, f32)>,
    // The live slot uses Raid::firearm_cd. Holstered slots, including the
    // blade, finish their own recovery while a different weapon is in hand.
    stowed_cd: [f32; MAJOR_SLOT + 1],
    major_selected: bool,
    impact: Option<Impact>,
    running: f32,
    remaining: f32,
    hold: f32,
    value: u32,
    bank: u32,
    packs: usize,
    loot: Vec<Loot>,
    notice: &'static str,
    notice_time: f32,
}
impl Sortie {
    fn new(bank: u32, previous_view: bool) -> Self {
        Self {
            previous_view,
            drop_index: 0,
            landing: None,
            waves: Default::default(),
            hall: None,
            defense: None,
            sniper: Default::default(),
            kit: Default::default(),
            blade: Default::default(),
            blade_staggers: Vec::new(),
            stowed_cd: [0.; MAJOR_SLOT + 1],
            major_selected: false,
            impact: None,
            running: 0.,
            remaining: DURATION,
            hold: 0.,
            value: 0,
            bank,
            packs: 0,
            loot: SUPPLIES
                .into_iter()
                .map(|pos| Loot {
                    pos,
                    kind: Kind::Supply,
                })
                .collect(),
            notice: "",
            notice_time: 0.,
        }
    }
    fn notify(&mut self, msg: &'static str) {
        self.notice = msg;
        self.notice_time = 2.1;
    }
    pub(super) fn drop_pack(&mut self, pos: Vec2, elite: bool) {
        if self.defense.is_some() && self.loot.len() >= 80 {
            self.loot.remove(0);
        }
        self.loot.push(Loot {
            pos,
            kind: if elite { Kind::Rare } else { Kind::Pack },
        });
        self.notify(if elite {
            "稀有物资掉落 · 靠近拾取"
        } else {
            "奶蛙掉落物资 · 靠近拾取"
        });
    }
}

impl Game {
    pub(crate) fn roam_view(&self) -> bool {
        if self.race.active {
            return self.race.previous_view;
        }
        self.raid
            .sortie
            .as_ref()
            .map_or(self.first_person, |r| r.previous_view)
    }
    pub(crate) fn leave_extraction(&mut self) {
        self.mode = PlayMode::Daily;
        self.reset_round(false);
    }
    pub(crate) fn start_extraction(&mut self) {
        let previous_view = self.roam_view();
        self.setup_raid(0);
        // Both sliding doors share the same track. Only shared bikes use G
        // during a sortie. Door and pickup rules stay automatic.
        self.library.open = true;
        self.library.step(1.);
        self.first_person = true;
        self.p = ENTRY;
        self.h = traversal::surface_height(self.p, 99.);
        self.yaw = std::f32::consts::PI;
        self.face = self.yaw;
        self.head_pitch = -0.015;
        self.pitch = 0.045;
        let raid = &mut self.raid;
        raid.sortie = Some(Box::new(Sortie::new(self.extraction_bank, previous_view)));
        raid.player = self.p;
        raid.player_h = self.h;
        raid.player_eye_h = self.h + 1.64;
        raid.player_yaw = self.yaw;
        raid.player_face = self.face;
        raid.player_pitch = self.head_pitch;
        raid.player_first_person = true;
        raid.time = INTRO + 0.5;
        raid.briefing_open = false;
        raid.laser = false;
        raid.pickups.clear();
        // Keep the unused giant rig outside the shared ballistic broad phase.
        raid.frog_pos = pt(2500., 2500.);
        raid.ammo.fill(0);
        raid.unlocked.fill(false);
        for (kind, count) in WEAPONS.into_iter().zip([120, 20]) {
            raid.unlocked[kind.index()] = true;
            raid.ammo[kind.index()] = count;
            raid.magazine.set_gun(kind, raid.gun_id(kind).unwrap());
        }
        raid.equipped_firearm = Some(WEAPONS[0]);
        raid.equip_anim = 1.;
    }

    // Native developer photo mode. Always build the same snapshots from a
    // fresh round. No game saves, key polling or leaderboard requests.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn sortie_photo(&mut self, idx: usize, scene: &Scene) -> Camera3D {
        if std::env::args().any(|a| a == "--student") {
            return self.student_photo(idx, scene);
        }
        if std::env::args().any(|a| a == "--roof-reel") {
            return self.roof_photo(idx, scene);
        }
        if std::env::args().any(|a| a == "--defense") {
            return self.defense_photo(idx, scene, None);
        }
        if std::env::args().any(|a| a == "--guard-action") {
            return self.assault_photo(idx, scene);
        }
        if std::env::args().any(|a| a == "--move-reel") {
            return self.movement_photo(idx, scene);
        }
        if std::env::args().any(|a| a == "--guard-reel") {
            let (shot, start, frame) = match idx {
                0..60 => (2, 0., idx),
                60..120 => (3, 0.5, idx - 60),
                120..240 => (8, 13.75, idx - 120),
                240..300 => (5, 26., idx - 240),
                300..360 => (11, 0., idx - 300),
                _ => (12, 0., idx - 360),
            };
            return self.defense_photo(shot, scene, Some(start + frame as f32 / 30.));
        }
        if std::env::args().any(|a| a == "--style-reel") {
            let (blade, glove, skin) = [(7, 9, 1), (1, 7, 8), (14, 3, 4), (10, 6, 7)][idx / 135];
            self.kit_photo(blade, glove, skin, (idx % 135) * 2);
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--knife-reel") {
            self.knife_photo((idx / 135) as u8, (idx % 135) * 2);
            return self.sortie_camera(scene);
        }
        if let Some(flag) = std::env::args().find(|a| a == "--butterfly" || a == "--claw") {
            self.knife_photo(if flag == "--claw" { 7 } else { 1 }, idx);
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--field-check") {
            self.gun_photo([23, 24, 12, 31][idx % 4], false);
            self.raid.advance_inspect(0., true);
            self.first_person = idx < 8;
            self.raid.ads = if (4..8).contains(&idx) { 1. } else { 0. };
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--reload-reel") {
            self.reload_reel([23, 24, 12, 31][idx / 300], idx % 300 >= 150, idx % 150);
            let pose = self.raid.equip_anim;
            let cam = self.sortie_camera(scene);
            self.raid.equip_anim = pose;
            return cam;
        }
        if std::env::args().any(|a| a == "--kit-reel") {
            self.kit_reel(idx);
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--dagger-reel") {
            self.dagger_photo(idx);
            return self.sortie_camera(scene);
        }
        let actions = std::env::args().any(|a| a == "--actions");
        if actions || std::env::args().any(|a| a == "--guns") {
            self.gun_photo(idx, actions);
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--blades") {
            self.blade_photo(idx);
            if std::env::args().any(|a| a == "--look-down") {
                self.head_pitch = 0.65;
            }
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--hall") {
            self.hall_photo(idx, scene);
            return self.sortie_camera(scene);
        }
        if std::env::args().any(|a| a == "--arrival") {
            return self.insertion_photo(idx, scene);
        }
        if std::env::args().any(|a| a == "--shot-demo") {
            return self.shot_photo(scene, (idx as i32 - 10) * 4 + 1);
        }
        if idx >= 7 {
            return self.shot_photo(scene, [9, 16, 43, 67, 87, 146][idx - 7]);
        }
        self.start_extraction();
        self.prepare_invasion_scene(scene);
        self.first_person = idx != 5;
        self.map = idx == 6;
        if idx == 1 {
            self.raid.select_sortie_weapon(Some(1), false);
            self.raid.ads = 1.;
            self.raid.ads_toggled = true;
        }
        if (2..=4).contains(&idx) {
            for i in (0..3).rev() {
                self.raid.damage_mini_frog(i, 500.);
            }
            self.raid.bursts.clear();
            self.raid.particles.clear();
            self.raid.hit_flash = 0.;
            self.raid.player = pt(0., -136.);
            self.raid.collect_sortie();
            self.p = if idx == 2 { pt(8., -127.) } else { EXITS[0] };
            self.yaw = if idx == 2 {
                std::f32::consts::PI - 0.22
            } else {
                std::f32::consts::PI + 0.43
            };
            self.head_pitch = if idx == 2 { 0.07 } else { -0.29 };
            self.face = self.yaw;
            self.raid.player = self.p;
            self.h = traversal::surface_height(self.p, 99.);
            let run = self.raid.sortie.as_mut().unwrap();
            run.remaining = 405.;
            run.notice_time = 0.;
            if idx >= 3 {
                self.raid.check_exit(if idx == 3 { 2.4 } else { 4. });
            }
        }
        self.sortie_camera(scene)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn sortie_camera(&mut self, scene: &Scene) -> Camera3D {
        let cam = self.camera(&scene.walls);
        let r = &mut self.raid;
        r.player = self.p;
        r.player_yaw = self.yaw;
        r.player_face = self.face;
        r.player_h = self.h;
        r.player_pitch = if self.first_person {
            self.head_pitch
        } else {
            self.pitch
        };
        r.player_first_person = self.first_person;
        r.equip_anim = 1.;
        r.aim_cam_pos = cam.position;
        r.aim_cam_fwd = (cam.target - cam.position).normalize();
        r.aim_cam_right = r.aim_cam_fwd.cross(cam.up).normalize();
        r.aim_cam_up = r.aim_cam_right.cross(r.aim_cam_fwd).normalize();
        r.aim_range = r.resolve_aim_point(r.aim_cam_pos, r.aim_cam_fwd).1;
        cam
    }
}

impl Raid {
    pub(crate) fn extracting(&self) -> bool {
        self.sortie.is_some()
    }
    pub(crate) fn step_result(&mut self, dt: f32) {
        self.end_time += dt;
    }
    pub(crate) fn bank(&self) -> u32 {
        self.sortie.as_ref().map_or(0, |r| r.bank)
    }
    fn exit_ready(&self) -> bool {
        self.mini_frogs_defeated >= 3 && self.sortie.as_ref().is_some_and(|s| s.packs > 0)
    }
    pub(super) fn select_sortie_weapon(&mut self, slot: Option<usize>, cycle: bool) {
        let next = if cycle {
            self.next_sortie_slot(-1)
        } else {
            slot
        };
        let Some(slot) = next else { return };
        if slot > MAJOR_SLOT || (slot == MAJOR_SLOT && self.frog_kit.is_none()) {
            return;
        }
        let next = WEAPONS.get(slot).copied();
        if let Some(k) = next {
            if !self.unlocked[k.index()] {
                self.rack_mut().unwrap().notify("未携带这把枪 · 3 切刀");
                return;
            }
            if self.ammo[k.index()] == 0 {
                let id = self.gun_id(k);
                let can_change = !self.magazine.reloading();
                let run = self.rack_mut().unwrap();
                if can_change {
                    run.sniper.empty_selection = id;
                }
                run.notify("弹药耗尽 · 3 切刀");
                return;
            }
        }
        let old = self.sortie_slot();
        if old == slot {
            return;
        }
        let old_cd = self.firearm_cd;
        let run = self.rack_mut().unwrap();
        run.stowed_cd[old] = old_cd;
        let draw = if slot == BLADE_SLOT { 0.21 } else { 0.17 };
        let new_cd = std::mem::take(&mut run.stowed_cd[slot]).max(draw);
        run.blade = Default::default();
        run.major_selected = slot == MAJOR_SLOT;
        if slot == BLADE_SLOT {
            run.blade.draw(run.kit.blade);
        }
        self.firearm_cd = new_cd;
        self.equipped_firearm = next;
        self.equip_anim = 0.;
        self.cancel_weapon_actions();
        self.ads = 0.;
    }
    fn cancel_weapon_actions(&mut self) {
        if let Some(run) = self.rack_mut() {
            run.sniper.cancel_cycle();
            run.sniper.empty_selection = None;
        }
        self.advance_inspect(0., true);
        self.clear_ads();
        self.magazine.cancel();
    }
    pub(super) fn major_selected(&self) -> bool {
        self.frog_kit.as_ref().is_some_and(|kit| kit.major_selected)
    }
    fn sortie_slot(&self) -> usize {
        if self.major_selected() {
            return MAJOR_SLOT;
        }
        WEAPONS
            .iter()
            .position(|&k| Some(k) == self.equipped_firearm)
            .unwrap_or(BLADE_SLOT)
    }
    fn next_sortie_slot(&self, dir: i32) -> Option<usize> {
        // Keep the familiar three-slot cycle while loaded. After depletion
        // the player can return from a manually drawn knife even with no ammo.
        let include_major = self.major_selected()
            || (self.frog_kit.is_some()
                && WEAPONS
                    .iter()
                    .any(|k| self.unlocked[k.index()] && self.ammo[k.index()] == 0));
        let slots = MAJOR_SLOT + usize::from(include_major);
        let old = self.sortie_slot();
        let step = if dir > 0 { 1 } else { slots - 1 };
        (1..slots).map(|n| (old + n * step) % slots).find(|&i| {
            WEAPONS
                .get(i)
                .is_none_or(|k| self.unlocked[k.index()] && self.ammo[k.index()] > 0)
        })
    }
    fn collect_sortie(&mut self) {
        let run = self.sortie.as_mut().unwrap();
        let reach = match &run.defense {
            // Sweeping the plaza expands the collection area. Standing still
            // and skipping planning never cashes in distant unattended drops.
            Some(d) if d.loot_time > 0. && self.speed > 0.15 => CLEAR_REACH,
            Some(_) => GUARD_REACH,
            None => PICKUP_RADIUS,
        };
        let mut i = 0;
        while i < run.loot.len() {
            let p = run.loot[i].pos;
            let radius = if run.loot[i].kind == Kind::Supply {
                PICKUP_RADIUS
            } else {
                reach
            };
            if self.player.distance_squared(p) > radius * radius
                || (self.player_h - floor(p)).abs() > 2.
                || !run.close_path_clear(self.player, p, self.mini_walls.as_ref())
            {
                i += 1;
                continue;
            }
            // drop_pack evicts the oldest at capacity. Swapping the newest
            // into the first collected slot would evict it on the next drop.
            let item = run.loot.remove(i);
            match item.kind {
                Kind::Supply => {
                    for (kind, add) in WEAPONS.into_iter().zip([60, 6]) {
                        if !self.unlocked[kind.index()] {
                            continue;
                        }
                        let slot = &mut self.ammo[kind.index()];
                        let cap = if let Some(i) = run.kit.gun_slot(kind) {
                            crate::armory::CAPS[i] as u16
                        } else {
                            kind.max_ammo()
                        };
                        self.magazine.preserve_loaded(kind, *slot);
                        *slot = slot.saturating_add(add).min(cap);
                    }
                    self.life = (self.life + 35.).min(100.);
                    self.armor = (self.armor + 20.).min(MAX_ARMOR);
                    self.heal_flash = 0.3;
                    run.notify("已补充弹药、生命和护甲");
                }
                Kind::Pack | Kind::Rare => {
                    run.packs += 1;
                    let rare = item.kind == Kind::Rare;
                    let amount = if rare { 1500 } else { 500 };
                    run.value = run.value.saturating_add(amount);
                    if let Some(d) = &mut run.defense {
                        d.cash = d.cash.saturating_add(amount);
                        let rounds = if rare { [90, 9] } else { [30, 3] };
                        d.resupply(&mut self.ammo, &self.unlocked, &mut self.magazine, rounds);
                        run.notify(match (rare, WEAPONS.map(|k| self.unlocked[k.index()])) {
                            (true, [true, true]) => "稀有包 +1500 · 通用 +90  狙击 +9",
                            (true, [false, true]) => "稀有包 +1500 · 狙击 +9",
                            (true, _) => "稀有包 +1500 · 通用 +90",
                            (false, [true, true]) => "物资包 +500 · 通用 +30  狙击 +3",
                            (false, [false, true]) => "物资包 +500 · 狙击 +3",
                            (false, _) => "物资包 +500 · 通用 +30",
                        });
                    } else {
                        run.notify(if rare {
                            "稀有物资入包  +1500"
                        } else {
                            "奶蛙物资入包  +500"
                        });
                    }
                }
            }
        }
    }
    // Environmental damage uses the player's actual life pool. It must not
    // trigger counters, award dodge energy or depend on enemy difficulty.
    pub(crate) fn fall_impact(&mut self, damage: f32) -> bool {
        self.environment_impact(damage, false)
    }
    pub(crate) fn drowning_damage(&mut self, damage: f32) -> bool {
        self.environment_loss(damage, Hazard::Drowning)
    }
    pub(crate) fn environment_impact(&mut self, damage: f32, collision: bool) -> bool {
        self.environment_loss(
            damage,
            if collision {
                Hazard::Traffic
            } else {
                Hazard::Landing
            },
        )
    }
    fn environment_loss(&mut self, damage: f32, cause: Hazard) -> bool {
        if self.finished() || self.dropping() || self.planning() {
            return false;
        }
        let loss = self.life.min(damage);
        self.life -= loss;
        self.hurt = 0.42;
        self.push_dmg_popup(
            loss,
            DamageType::Physical,
            true,
            false,
            match cause {
                Hazard::Landing => "落地冲击",
                Hazard::Traffic => "碰撞",
                Hazard::Drowning => "缺氧",
            },
        );
        if self.life > 0. {
            if let Some(run) = &mut self.sortie {
                run.hold = 0.;
            }
            return false;
        }
        self.fatal_fall = cause == Hazard::Landing;
        self.fatal_crash = cause == Hazard::Traffic;
        self.fatal_dive = cause == Hazard::Drowning;
        if self.defending() {
            self.finish_defense(false);
        } else if self.extracting() {
            self.check_exit(0.);
        } else {
            self.outcome = Result::Lost;
        }
        true
    }
    fn check_exit(&mut self, dt: f32) {
        if self.finished() {
            return;
        }
        let ready = self.exit_ready();
        let run = self.sortie.as_mut().unwrap();
        if self.life <= 0. || run.remaining <= 0. {
            run.value = 0;
            self.outcome = Result::Lost;
            self.cancel_weapon_actions();
            return;
        }
        let inside = EXITS.iter().any(|p| {
            self.player.distance_squared(*p) <= EXIT_RADIUS.powi(2)
                && (self.player_h - ground(*p)).abs() < 1.
        });
        if ready && inside && self.hurt <= 0. {
            run.hold += dt;
            if run.hold >= HOLD {
                run.bank = run.bank.saturating_add(run.value);
                self.outcome = Result::Won;
                self.cancel_weapon_actions();
            }
        } else if run.hold > 0. {
            run.hold = 0.;
            run.notify("撤离中断 · 重新停留 4 秒");
        }
    }
    // Both paths operate on one weapon rack. The borrowed rack never enters
    // sortie-only code (currency, mission timers, AI, construction, extraction).
    fn rack(&self) -> Option<&Sortie> {
        self.sortie.as_deref().or(self.frog_kit.as_deref())
    }

    fn rack_mut(&mut self) -> Option<&mut Sortie> {
        self.sortie.as_deref_mut().or(self.frog_kit.as_deref_mut())
    }

    pub(crate) fn field_weapons(&self) -> bool {
        self.rack().is_some()
    }

    pub(super) fn borrow_weapons(&mut self, bag: crate::armory::Bag) {
        let mut rack = Sortie::new(0, false);
        rack.loot.clear();
        self.frog_kit = Some(Box::new(rack));
        self.pickups.clear();
        self.unlocked.fill(false);
        self.ammo.fill(0);
        self.apply_kit(bag);
    }

    // Magazine, bolt, inspection, melee and stowed cooldowns have a single
    // update path. Mission objectives, loot and settlement remain independent.
    pub(super) fn step_loadout(&mut self, dt: f32, input: Input, carry: f32) {
        let run = self.rack_mut().unwrap();
        for cd in &mut run.stowed_cd {
            *cd = (*cd - dt).max(0.);
        }
        run.notice_time = (run.notice_time - dt).max(0.);
        run.blade_staggers.retain_mut(|(_, left)| {
            *left -= dt;
            *left > 0.
        });
        let requested_for = self.equipped_firearm;
        let reload = self.update_sniper(dt, input.reload);
        if input.cycle_weapon {
            self.select_sortie_weapon(self.next_sortie_slot(input.cycle_dir as i32), false);
        } else if input.cast.is_some() {
            self.select_sortie_weapon(input.cast, false);
        }
        if let Some(rack) = &mut self.frog_kit
            && rack.notice_time > 0.
        {
            let notice = rack.notice;
            rack.notice_time = 0.;
            self.tell(notice);
        }
        if self.blade_active() && !self.player_in_vehicle {
            self.step_blade(dt, input);
        }
        let kind = self.equipped_firearm;
        let total = kind.map_or(0, |k| self.ammo[k.index()]);
        let reload = reload && kind == requested_for;
        let was_reloading = self.magazine.reloading();
        let loaded = !self.cycling_bolt() && self.magazine.advance(kind, total, dt, reload);
        if let Some(m) = self.reload_motion() {
            self.equip_anim = 1. - 0.13 * (std::f32::consts::PI * m.progress()).sin().clamp(0., 1.);
        } else if was_reloading {
            self.equip_anim = 1.;
        }
        // Ballistics samples the posed muzzle. Cancel inspection before
        // that sample so the first round follows the grip shown on screen.
        self.advance_inspect(
            dt,
            input.fire || input.reload || input.cycle_weapon || input.cast.is_some(),
        );
        if let Some(k) = kind
            && loaded
            && input.fire
            && self.firearm_cd <= 0.
        {
            self.fire_firearm(k);
            if self.defending() {
                self.feed_reserve(k);
            }
            // The last round can auto-select the next weapon. Never apply
            // the outgoing burst's fractional time to its draw animation.
            if self.equipped_firearm == Some(k) {
                self.firearm_cd = (self.firearm_cd - carry).max(0.);
            }
        }
    }

    pub(super) fn step_sortie(&mut self, dt: f32, input: Input, cap: usize) {
        if self.planning() {
            return;
        }
        let run = self.sortie.as_mut().unwrap();
        let defending = run.defense.is_some();
        if !defending {
            run.remaining = (run.remaining - dt).max(0.);
        }
        self.stride += self.speed * dt * 1.5;
        if run.remaining <= 0. || self.life <= 0. {
            if defending {
                self.finish_defense(false);
            } else {
                self.check_exit(0.);
            }
            return;
        }
        if !defending {
            self.enter_hall();
        }
        // Keep fractional cooldown between shots during a held burst.
        // A fresh press should still fire immediately after an idle frame.
        let carry = if self.firearm_cd > 0. && input.fire {
            (dt - self.firearm_cd).max(0.)
        } else {
            0.
        };
        self.firearm_cd = (self.firearm_cd - dt).max(0.);
        for timer in [
            &mut self.muzzle_flash,
            &mut self.hit_flash,
            &mut self.hurt,
            &mut self.heal_flash,
            &mut self.cast_timer,
            &mut self.message,
            &mut self.hitstop,
        ] {
            *timer = (*timer - dt).max(0.);
        }
        self.step_loadout(dt, input, carry);
        self.step_running(dt, input);
        self.step_firearms(dt, cap);
        if defending {
            self.advance_defense(dt, input.cast, cap);
        } else {
            self.step_minions(dt, 1., cap);
            self.reinforce(dt);
        }
        let (origin, dir) = self.aim_ray();
        self.aim_range = self.resolve_aim_point(origin, dir).1;
        if self.life > 0. && !(input.skip_loot && self.scavenging()) {
            self.collect_sortie();
        }
        if defending {
            self.defense_progress(dt, input.skip_loot);
        } else {
            self.check_exit(dt);
        }
    }
    pub(super) fn draw_sortie(&self, s: &mut Scene) {
        let run = self.sortie.as_ref().unwrap();
        for item in &run.loot {
            let p = item.pos;
            let y = floor(p) + 0.09;
            let accent = match item.kind {
                Kind::Supply => 0x50c9ff,
                Kind::Pack => 0xffbc44,
                Kind::Rare => 0xc991ff,
            };
            s.cube(p.x, y + 0.25, p.y, 1.08, 0.50, 0.76, 0x253445);
            s.cube(p.x, y + 0.51, p.y, 1.12, 0.09, 0.80, accent);
            for a in [-0.34, 0.34] {
                s.cube(p.x + a, y + 0.29, p.y, 0.085, 0.57, 0.83, 0x627686);
            }
            for (w, d) in [(0.39, 0.105), (0.105, 0.39)] {
                s.cube(p.x, y + 0.57, p.y, w, 0.03, d, 0xeffaff);
            }
        }
        if let Some(defense) = &run.defense {
            defense.draw(s, self.time, &self.mini_frogs, self.player);
            self.roof_glow(s);
            return;
        }
        let col = if self.exit_ready() {
            0x3ff0ae
        } else {
            0x839099
        };
        for p in EXITS {
            let y = ground(p) + 0.095;
            for i in 0..48 {
                let a = i as f32 * std::f32::consts::TAU / 48.;
                let b = a + 0.113;
                let edge = |angle, r| xyz(p + dir(angle) * r, y);
                s.quad(
                    [edge(a, 3.85), edge(a, 4.), edge(b, 4.), edge(b, 3.85)],
                    c(col),
                    32.,
                );
                if i % 12 == 0 {
                    let q = p + dir(a) * EXIT_RADIUS;
                    s.cube(q.x, y + 0.48, q.y, 0.23, 0.96, 0.23, 0x2c3a49);
                    s.cube(q.x, y + 0.97, q.y, 0.235, 0.46, 0.235, col);
                }
            }
        }
    }
}
