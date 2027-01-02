//! Checkpoints contain only the state that survives a break. Transient attacks,
//! the arrival animation and the persistent armory never enter the snapshot.
use super::*;
use crate::armory::{Bag, CAPS, GUNS, KNIVES, slot};
use crate::wardrobe::{GLOVES, SKINS};
use serde::{Deserialize, Serialize};

const VERSION: u8 = 1;
// Bound malformed input by its encoded size, not by a limit on construction.
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedTower {
    kind: usize,
    pos: [f32; 2],
    yaw: f32,
    level: u8,
    #[serde(default, skip_serializing_if = "untouched")]
    wear: f32,
    #[serde(default, skip_serializing_if = "untouched")]
    lift: f32,
}

fn untouched(wear: &f32) -> bool {
    *wear == 0.
}

fn unspent(sunk: &u64) -> bool {
    *sunk == 0
}

// The v1 reader denies unknown keys inside a checkpoint and its towers,
// but ignores extra fields on the containing archive. Keep one atomic save:
// v1 gets the same towers on the ground, newer builds reattach this layer.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Plaza {
    revision: u64,
    field: field::Field,
    lifts: Vec<f32>,
}

fn read_field<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<field::Field>, D::Error> {
    // Missing is a legacy checkpoint. A present but null field is malformed.
    field::Field::deserialize(d).map(Some)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    version: u8,
    wave: u32,
    // Earlier saves recorded no breach history. Credit only known clean waves.
    #[serde(default)]
    flawless: u32,
    #[serde(default)]
    relaxed: bool,
    control: f32,
    grants: u32,
    #[serde(default, skip_serializing_if = "unspent")]
    sunk: u64,
    // Only the disruption earned by the player carries over. Never restore
    // an active cast, projectile or a pending sweep into a new wave.
    #[serde(default, skip_serializing_if = "untouched")]
    roof_out: f32,
    #[serde(default, skip_serializing_if = "untouched")]
    roof_stagger: f32,
    #[serde(
        default,
        deserialize_with = "read_field",
        skip_serializing_if = "Option::is_none"
    )]
    field: Option<field::Field>,
    towers: Vec<SavedTower>,
    bonuses: [u8; 9],
    surge: Option<usize>,
    choices: Option<[usize; 3]>,
    drop_index: usize,
    pos: [f32; 2],
    height: f32,
    yaw: f32,
    pitch: f32,
    head_pitch: f32,
    first_person: bool,
    life: f32,
    armor: f32,
    time: f32,
    kills: usize,
    earnings: u32,
    packs: usize,
    loot: Vec<([f32; 2], bool)>,
    meds: u32,
    blade: u8,
    glove: u8,
    skin: u8,
    equipped: usize,
    guns: [Option<usize>; 2],
    // Keep the magazine separate from the total so a reload is never free.
    loaded: [u16; 2],
    ammo: [u16; 2],
    extra: [u64; 2],
}

fn in_world(p: [f32; 2]) -> bool {
    p.into_iter().all(|v| v.abs() <= 1024.)
}

impl Checkpoint {
    fn read(data: &str) -> Option<Self> {
        if data.len() > MAX_BYTES {
            return None;
        }
        let save = serde_json::from_str::<Self>(data).ok()?;
        save.valid().then_some(save)
    }

    fn valid(&self) -> bool {
        self.version == VERSION
            && self.wave > 0
            && self.flawless < self.wave
            && self.drop_index < DROP_NAMES.len()
            && in_world(self.pos)
            && (-100. ..=250.).contains(&self.height)
            && self.yaw.is_finite()
            && self.pitch.abs() <= 1.6
            && self.head_pitch.abs() <= 1.6
            && self.life > 0.
            && self.life <= 100.
            && self.control > 0.
            && self.control <= 100.
            && (0. ..=30.).contains(&self.roof_out)
            && (0. ..=1.).contains(&self.roof_stagger)
            && (self.wave >= 5 || (self.roof_out == 0. && self.roof_stagger == 0.))
            && (0. ..=MAX_ARMOR).contains(&self.armor)
            && (0. ..=1.0e9).contains(&self.time)
            && self.valid_loadout()
            && self.valid_plan()
            && self.valid_rewards()
    }

    fn valid_loadout(&self) -> bool {
        if self.meds > CAPS[2]
            || self.blade as usize >= KNIVES.len()
            || self.glove as usize >= GLOVES.len()
            || self.skin as usize >= SKINS.len()
            || self.guns == [None; 2]
            || self.equipped > WEAPONS.len()
            || self.guns.get(self.equipped).is_some_and(Option::is_none)
        {
            return false;
        }
        self.guns.iter().enumerate().all(|(i, gun)| match *gun {
            None => self.ammo[i] == 0 && self.loaded[i] == 0 && self.extra[i] == 0,
            Some(id) => {
                id < GUNS.len()
                    && slot(id) == i
                    && self.loaded[i] <= self.ammo[i].min(GUNS[id].mag)
                    && self.extra[i].checked_add(u64::from(self.ammo[i])).is_some()
            }
        })
    }

    fn valid_plan(&self) -> bool {
        if self
            .bonuses
            .iter()
            .zip(plan::LIMITS)
            .any(|(&n, cap)| n > cap)
            || self.bonuses[6] != 0
            || self.bonuses[7] != 0
            || !matches!(self.surge, None | Some(9 | 10))
        {
            return false;
        }
        if let Some(cards) = self.choices {
            for (i, &k) in cards.iter().enumerate() {
                if self.surge.is_some()
                    || k >= works::PERKS.len()
                    || cards[..i].contains(&k)
                    || k < self.bonuses.len() && self.bonuses[k] >= plan::LIMITS[k]
                {
                    return false;
                }
            }
        }
        if self.field.as_ref().is_some_and(|f| !f.valid()) {
            return false;
        }
        for t in &self.towers {
            if t.kind >= works::COST.len()
                || !(1..=3 + self.bonuses[8]).contains(&t.level)
                || !(0. ..Tower::capacity(t.level)).contains(&t.wear)
                || !t.yaw.is_finite()
                || !t.lift.is_finite()
                || t.lift < 0.
                || !in_world(t.pos)
            {
                return false;
            }
            if t.lift > 0. {
                let mut b = Tower::new(t.kind, t.pos.into(), t.yaw);
                b.lift = t.lift;
                b.level = t.level;
                if !self.field.as_ref().is_some_and(|f| b.supported(f)) {
                    return false;
                }
            }
        }
        // Each wave offers one card. Spent grant cards count even though
        // they aren't permanent upgrades or a currently active surge.
        let grants = u64::from(self.grants);
        let chosen = self.bonuses.iter().map(|&n| u64::from(n)).sum::<u64>()
            + u64::from(self.surge.is_some())
            + u64::from(self.choices.is_some());
        grants + chosen <= u64::from(self.wave)
    }

    fn valid_rewards(&self) -> bool {
        if self.loot.len() > 80
            || self.loot.iter().any(|(p, _)| !in_world(*p))
            || self.kills > u32::MAX as usize - SORTIE_CAP
            || self.packs > self.kills
            || self.loot.len() > self.kills - self.packs
        {
            return false;
        }
        let wave = u64::from(self.wave);
        let kills = self.kills as u64;
        if kills < (wave - 1) * 12 || kills > wave * 84 {
            return false;
        }
        let n = wave.min(20);
        let waves = 250 * n * (n + 1) + 10000 * (wave - n);
        let low = waves + self.packs as u64 * 500;
        let high = waves + self.packs as u64 * 1500;
        let value = u64::from(self.earnings);
        if self.earnings == u32::MAX {
            return high >= value;
        }
        (low..=high).contains(&value) && (value - low).is_multiple_of(1000)
    }
}

impl Game {
    pub(crate) fn split_guard_checkpoint(
        data: &str,
        revision: u64,
    ) -> Option<(String, Option<String>)> {
        let mut save = Checkpoint::read(data)?;
        let Some(field) = save.field.take() else {
            return Some((data.to_owned(), None));
        };
        if field.revision == 0 {
            return Some((serde_json::to_string(&save).ok()?, None));
        }
        let plaza = Plaza {
            revision,
            field,
            lifts: save
                .towers
                .iter_mut()
                .map(|t| std::mem::take(&mut t.lift))
                .collect(),
        };
        Some((
            serde_json::to_string(&save).ok()?,
            Some(serde_json::to_string(&plaza).ok()?),
        ))
    }

    pub(crate) fn join_guard_checkpoint(
        data: &mut String,
        plaza: Option<&str>,
        revision: u64,
    ) -> Option<bool> {
        let mut save = Checkpoint::read(data)?;
        let Some(raw) = plaza else {
            // Upgrade the earlier inline format via the normal locked writer.
            return Some(save.field.is_some());
        };
        let layer: Plaza = serde_json::from_str(raw).ok()?;
        if save.field.is_some()
            || layer.revision != revision
            || layer.lifts.len() != save.towers.len()
        {
            return None;
        }
        save.field = Some(layer.field);
        for (tower, lift) in save.towers.iter_mut().zip(layer.lifts) {
            tower.lift = lift;
        }
        if !save.valid() {
            return None;
        }
        *data = serde_json::to_string(&save).ok()?;
        Some(false)
    }

    pub(crate) fn checkpoint_info(data: &str) -> Option<(u32, bool)> {
        let save = Checkpoint::read(data)?;
        Some((save.wave, save.relaxed))
    }

    pub(crate) fn defense_snapshot(&self) -> Option<String> {
        let r = &self.raid;
        let s = r.sortie.as_ref()?;
        let d = s.defense.as_ref()?;
        if !r.planning() || d.plan.returning {
            return None;
        }
        let (glove, skin) = r.outfit();
        let save = Checkpoint {
            version: VERSION,
            wave: d.wave,
            flawless: d.flawless,
            relaxed: d.relaxed,
            control: d.hp,
            grants: d.grants,
            sunk: d.sunk,
            roof_out: d.roof.out,
            roof_stagger: d.roof.stagger,
            field: Some(d.field.clone()),
            towers: d
                .towers
                .iter()
                .map(|t| SavedTower {
                    kind: t.kind,
                    pos: t.p.into(),
                    yaw: t.yaw,
                    level: t.level,
                    wear: t.wear,
                    lift: t.lift,
                })
                .collect(),
            bonuses: d.bonuses,
            surge: d.surge,
            choices: d.plan.choices,
            drop_index: s.drop_index,
            pos: self.p.into(),
            height: self.h,
            yaw: self.yaw,
            pitch: self.pitch,
            head_pitch: self.head_pitch,
            first_person: self.first_person,
            life: r.life,
            armor: r.armor,
            time: r.time,
            kills: r.mini_frogs_defeated,
            earnings: s.value,
            packs: s.packs,
            loot: s
                .loot
                .iter()
                .map(|l| (l.pos.into(), l.kind == Kind::Rare))
                .collect(),
            meds: s.kit.meds,
            blade: s.kit.blade,
            glove,
            skin,
            equipped: r.sortie_slot(),
            guns: WEAPONS.map(|k| {
                if r.unlocked[k.index()] {
                    r.gun_id(k)
                } else {
                    None
                }
            }),
            loaded: WEAPONS.map(|k| r.round_counts(k).0),
            ammo: WEAPONS.map(|k| r.ammo[k.index()]),
            extra: d.extra,
        };
        if !save.valid() {
            return None;
        }
        serde_json::to_string(&save)
            .ok()
            .filter(|s| s.len() <= MAX_BYTES)
    }

    pub(crate) fn resume_defense(&mut self, data: &str) -> bool {
        let Some(save) = Checkpoint::read(data) else {
            return false;
        };
        // Validate everything before replacing a live game. Every completed
        // wave, purchase and grant has already reached the shop wallet.
        self.start_extraction_at(save.drop_index);
        self.p = save.pos.into();
        self.h = save.height;
        self.yaw = save.yaw;
        self.face = save.yaw;
        self.pitch = save.pitch;
        self.head_pitch = save.head_pitch;
        self.first_person = save.first_person;
        let r = &mut self.raid;
        r.player = self.p;
        r.player_h = self.h;
        r.player_eye_h = self.h + 1.64;
        r.player_face = self.face;
        r.player_yaw = self.yaw;
        r.player_pitch = if self.first_person {
            self.head_pitch
        } else {
            self.pitch
        };
        r.player_first_person = self.first_person;
        r.life = save.life;
        r.armor = save.armor;
        r.time = save.time;
        r.mini_frogs_defeated = save.kills;
        r.apply_kit(Bag {
            guns: save.guns,
            blade: save.blade,
            glove: save.glove,
            skin: save.skin,
            supplies: [save.ammo[0].into(), save.ammo[1].into(), save.meds],
        });
        for (k, loaded) in WEAPONS.into_iter().zip(save.loaded) {
            r.magazine.preserve_loaded(k, loaded);
        }
        r.select_sortie_weapon(Some(save.equipped), false);
        let s = r.sortie.as_mut().unwrap();
        s.landing = None;
        s.notice_time = 0.;
        s.value = save.earnings;
        s.packs = save.packs;
        s.loot = save
            .loot
            .into_iter()
            .map(|(pos, rare)| Loot {
                pos: pos.into(),
                kind: if rare { Kind::Rare } else { Kind::Pack },
            })
            .collect();
        let mut d = Defense::new();
        d.visited = true;
        d.wave = save.wave;
        // Only a completed wave can be saved. Its kills must never count as
        // partial progress on the next wave, even for an older checkpoint.
        d.cleared = save.wave;
        d.kills_at_clear = save.kills;
        d.flawless = save.flawless;
        d.relaxed = save.relaxed;
        d.hp = save.control;
        d.grants = save.grants;
        d.sunk = save.sunk;
        d.roof.out = save.roof_out;
        d.roof.stagger = save.roof_stagger;
        d.field = save.field.unwrap_or_default();
        d.bonuses = save.bonuses;
        d.surge = save.surge;
        d.extra = save.extra;
        d.towers = save
            .towers
            .into_iter()
            .map(|t| {
                let mut tower = Tower::new(t.kind, t.pos.into(), t.yaw);
                tower.level = t.level;
                tower.wear = t.wear;
                tower.lift = t.lift;
                tower
            })
            .collect();
        // Earnings and grants are run statistics only. Never replay them.
        d.cash = s.bank;
        d.break_time = BREAK;
        d.plan.choices = save.choices;
        // Finish the lift on the next frame so the resume tap cannot pick a card.
        d.plan.lift = 0.99;
        s.defense = Some(d);
        true
    }

    pub(crate) fn prepare_defense_resume(&mut self, scene: &Scene) {
        if self.raid.planning() && self.raid.mini_walls.is_none() {
            // The normal landing also spawns the first-wave garrison; a
            // completed checkpoint needs just the two collision grids.
            self.raid.prepare_scene(scene);
            self.raid.prepare_hall(scene);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(g: &mut Game) -> &mut Sortie {
        g.raid.sortie.as_deref_mut().unwrap()
    }

    fn plan(g: &mut Game) -> &mut Defense {
        run(g).defense.as_mut().unwrap()
    }

    fn planning_game() -> Game {
        let mut g = Game::default();
        g.store.blade = 1;
        g.store.glove = 2;
        g.store.skin = 3;
        g.deploy_defense(2);
        g.p = approach::hub();
        g.h = floor(g.p);
        g.raid.player = g.p;
        g.raid.player_h = g.h;
        g.raid.life = 40.;
        g.raid.armor = 17.;
        g.raid.time = 126.;
        g.raid.mini_frogs_defeated = 9;
        run(&mut g).landing = None;
        g.raid.select_sortie_weapon(Some(1), false);
        g.raid.ammo[WEAPONS[1].index()] = 2;
        let p = g.p;
        run(&mut g).drop_pack(p, true);
        run(&mut g).drop_pack(p + pt(7., 0.), false);
        g.raid.collect_sortie();
        plan(&mut g).visited = true;
        g.raid.defense_progress(0., false);
        assert!(g.defense_snapshot().is_none());
        g.raid.defense_progress(0., true);
        assert!(g.raid.planning());
        g
    }

    #[test]
    fn old_loan_keeps_selected_guns_and_keeps_every_round_on_resume() {
        let first = planning_game().defense_snapshot().unwrap();
        let mut saved = Checkpoint::read(&first).unwrap();
        saved.guns = [Some(22), Some(32)];
        saved.loaded = [130, 7];
        saved.ammo = [150, 20];
        saved.extra = [555, 3];
        let mut g = Game::default();
        let store = g.store;
        assert!(g.resume_defense(&serde_json::to_string(&saved).unwrap()));
        assert_eq!(g.store, store);
        assert_eq!(g.raid.gun_id(WEAPONS[0]), Some(22));
        assert_eq!(g.raid.gun_id(WEAPONS[1]), Some(32));
        assert_eq!(g.raid.round_counts(WEAPONS[0]), (130, 575));
        assert_eq!(g.raid.round_counts(WEAPONS[1]), (7, 16));
        let replay = Checkpoint::read(&g.defense_snapshot().unwrap()).unwrap();
        assert_eq!(replay.guns, saved.guns);
        assert_eq!(replay.loaded, saved.loaded);
        assert_eq!(replay.ammo, saved.ammo);
        assert_eq!(replay.extra, saved.extra);
    }

    #[test]
    fn knife_run_funds_an_existing_defense_without_replaying_either_reward() {
        let mut g = planning_game();
        plan(&mut g).plan.choices = Some([0, 1, 6]);
        g.sync_guard(1.);
        assert_eq!(g.extraction_bank, 2000);
        plan(&mut g).pick(0);
        plan(&mut g).quick(1);
        g.guard_changed();
        g.sync_guard(2.);
        assert_eq!(g.extraction_bank, 0);
        assert_eq!(plan(&mut g).towers.len(), 2);
        g.leave_extraction();

        // Solve the encounter synthetically, but use the actual knife-only
        // deployment, pickup, exit, inventory and shop paths.
        g.store.enabled = [false, false];
        for won in [false, true] {
            g.deploy(0);
            assert!(g.raid.blade_active());
            run(&mut g).landing = None;
            let at = EXITS[0];
            g.raid.player = at;
            g.raid.player_h = ground(at);
            g.raid.mini_frogs_defeated = 3;
            run(&mut g).drop_pack(at, true);
            g.raid.collect_sortie();
            assert_eq!(run(&mut g).value, 1500);
            if !won {
                g.raid.life = 0.;
            }
            g.raid.check_exit(4.1);
            assert_eq!(g.raid.won(), won);
            g.settle_bag();
            g.settle_bag();
            g.sync_guard(3.);
            assert_eq!(g.extraction_bank, if won { 1500 } else { 0 });
            assert_eq!(g.guard.wave, Some(1));
            assert!(g.guard.history.is_empty());
            g.leave_extraction();
        }
        g.store.buy_supply(2, &mut g.extraction_bank);
        assert_eq!(g.extraction_bank, 1340);
        let stock = g.store;
        assert!(g.continue_guard());
        assert_eq!(plan(&mut g).cash, 1340);
        assert_eq!(plan(&mut g).towers.len(), 2);
        plan(&mut g).quick(0);
        g.guard_changed();
        g.sync_guard(4.);
        assert_eq!(plan(&mut g).towers.len(), 4);
        assert_eq!(g.extraction_bank, 340);
        g.raid.finish_defense(true);
        g.settle_bag();
        g.settle_bag();
        assert_eq!(g.extraction_bank, 340);
        assert_eq!(g.store, stock);
        assert_eq!(g.guard.history.len(), 1);
    }

    #[test]
    fn clear_score_survives_scavenging_and_resume_with_a_fresh_partial_count() {
        let mut g = planning_game();
        // Wave two was breached and repaired. Only the third is flawless.
        for (breached, points) in [(true, 20000), (false, 30049)] {
            let d = plan(&mut g);
            d.plan.choices = Some([6, 1, 2]);
            d.pick(0);
            d.launch();
            d.breached = breached;
            let kills = d.pending;
            d.pending = 0;
            g.raid.mini_frogs_defeated += kills;
            g.raid.defense_progress(0., false);
            assert!(g.raid.scavenging());
            assert_eq!(g.raid.defense_score().points(), points);
            g.raid.defense_progress(0., true);
            assert_eq!(g.raid.defense_score().points(), points);
        }
        let raw = g.defense_snapshot().unwrap();
        let mut old = serde_json::from_str::<serde_json::Value>(&raw).unwrap();
        assert!(old.as_object_mut().unwrap().remove("flawless").is_some());
        for (data, points) in [(raw, 30049), (old.to_string(), 30000)] {
            assert!(g.resume_defense(&data));
            assert_eq!(g.raid.cleared_waves(), 3);
            assert_eq!(g.raid.defense_score().points(), points);
            let d = plan(&mut g);
            d.pick(0);
            d.launch();
            assert_eq!(g.raid.defense_score().wave_kills, 0);
            g.raid.mini_frogs_defeated += 5;
            g.raid.life = 0.;
            g.raid.defense_progress(0., false);
            assert!(g.raid.finished());
            assert_eq!(g.raid.defense_score().points(), points + 500);
        }
    }

    #[test]
    fn guard_resume_isolated_during_planning_next_wave_and_results() {
        let scene = campus::world();
        for relaxed in [false, true] {
            let mut g = planning_game();
            plan(&mut g).relaxed = relaxed;
            // Default storage is in memory. Return to a populated campus
            // before using the same Continue action as the menu.
            g.sync_guard(0.);
            g.leave_extraction();
            let start = life::traffic::Frame::capture(&g);
            g.step_traffic(&scene, start, 0.05);
            assert!(std::cell::LazyCell::get(&g.crowd).is_some());
            assert!(g.continue_guard());
            g.prepare_defense_resume(&scene);
            assert!(g.raid.planning());
            assert_eq!(plan(&mut g).relaxed, relaxed);
            let check = |g: &mut Game| {
                let start = life::traffic::Frame::capture(g);
                g.nearby_solids(&scene);
                g.step_people(0.05, &scene);
                g.step_traffic(&scene, start, 0.05);
                assert!(!g.campus_npcs());
                assert!(g.motion.pedestrians.is_empty());
                assert!(std::cell::LazyCell::get(&g.crowd).is_none());
                assert!(g.raid.support_positions().next().is_none());
            };
            check(&mut g);
            plan(&mut g).pick(0);
            plan(&mut g).launch();
            assert!(!g.raid.planning() && !g.raid.finished());
            check(&mut g);
            g.raid.finish_defense(false);
            assert!(g.raid.finished());
            check(&mut g);
        }
    }

    #[test]
    fn difficulty_follows_the_checkpoint_and_old_runs_are_standard() {
        let mut g = planning_game();
        plan(&mut g).relaxed = false;
        let standard = g.defense_snapshot().unwrap();
        let mut old = serde_json::from_str::<serde_json::Value>(&standard).unwrap();
        assert!(old.as_object_mut().unwrap().remove("relaxed").is_some());
        let legacy = old.to_string();
        plan(&mut g).relaxed = true;
        let relaxed = g.defense_snapshot().unwrap();

        for (data, expected) in [
            (&legacy, false),
            (&relaxed, true),
            (&standard, false),
            (&relaxed, true),
        ] {
            assert_eq!(Game::checkpoint_info(data), Some((1, expected)));
            assert!(g.resume_defense(data));
            assert_eq!(plan(&mut g).relaxed, expected);
            assert!(!g.campus_npcs());
            assert!(std::cell::LazyCell::get(&g.crowd).is_none());
            let saved = g.defense_snapshot().unwrap();
            assert_eq!(Game::checkpoint_info(&saved), Some((1, expected)));
        }
    }

    #[test]
    fn resume_restores_draft_without_duplicating_a_wave_or_the_wallet() {
        let mut g = planning_game();
        plan(&mut g).plan.choices = Some([0, 2, 6]);
        let raw = g.defense_snapshot().unwrap();
        assert_eq!(Game::checkpoint_info(&raw), Some((1, false)));
        let mut next = Game {
            extraction_bank: 12345,
            ..Default::default()
        };
        next.store.enabled = [false, false];
        let stock = next.store;
        assert!(next.resume_defense(&raw));
        assert!(!next.raid.dropping());
        assert_eq!(next.raid.drop_index(), 2);
        assert_eq!(next.raid.outfit(), (2, 3));
        assert_eq!(next.raid.sortie_slot(), 1);
        assert_eq!(next.raid.round_counts(WEAPONS[1]), (2, 29));
        assert_eq!(next.raid.life, 85.);
        assert_eq!(next.raid.armor, 52.);
        assert_eq!(next.raid.bank(), 12345);
        assert_eq!(run(&mut next).value, 2000);
        assert_eq!(run(&mut next).loot.len(), 1);
        assert_eq!(next.defense_snapshot().as_deref(), Some(raw.as_str()));
        let scene = campus::world();
        next.prepare_defense_resume(&scene);
        next.prepare_invasion_scene(&scene);
        assert!(next.raid.mini_walls.is_some() && run(&mut next).hall.is_some());
        assert!(next.raid.mini_frogs.is_empty());
        next.raid.plan_input(0.016);
        assert_eq!(plan(&mut next).plan.choices, Some([0, 2, 6]));
        plan(&mut next).pick(2);
        assert_eq!(plan(&mut next).grants, 1);
        assert_eq!(plan(&mut next).cash, 13345);
        next.raid.finish_defense(true);
        assert!(next.defense_snapshot().is_none());
        next.settle_bag();
        next.settle_bag();
        assert_eq!(next.extraction_bank, 13345);
        assert_eq!(next.store, stock);
    }

    #[test]
    fn disruption_but_not_a_live_attack_carries_into_the_next_wave_after_resume() {
        let mut g = planning_game();
        run(&mut g).value = 9000;
        g.raid.mini_frogs_defeated = 100;
        for (out, stagger) in [(3.25, 0.), (0., 0.625)] {
            let d = plan(&mut g);
            d.wave = 5;
            d.roof.out = out;
            d.roof.stagger = stagger;
            let raw = g.defense_snapshot().unwrap();
            let mut bad = Checkpoint::read(&raw).unwrap();
            bad.roof_out = 31.;
            assert!(!bad.valid());
            bad.roof_out = 0.;
            bad.roof_stagger = -0.5;
            assert!(!bad.valid());
            let mut next = Game::default();
            assert!(next.resume_defense(&raw));
            let d = plan(&mut next);
            d.launch();
            assert_eq!((d.roof.out, d.roof.stagger), (out, stagger));
            assert!(!d.roof.leaping());
        }
    }

    impl Game {
        pub(crate) fn elevated_guard_fixture() -> String {
            let mut g = planning_game();
            let d = plan(&mut g);
            d.field = field::Field::layout(0);
            let p = d.field.panels().next().unwrap().1.unwrap();
            d.place(1, p, 0.);
            d.towers[0].level = 2;
            d.towers[0].wear = 12.;
            d.towers.push(Tower::new(9, pt(-22., -130.), PI));
            assert!(d.field.move_panel(1, None));
            g.defense_snapshot().unwrap()
        }
    }

    #[test]
    fn crossed_or_unsupported_plaza_layers_cannot_restore_a_checkpoint() {
        let raw = Game::elevated_guard_fixture();
        let (base, layer) = Game::split_guard_checkpoint(&raw, 22).unwrap();
        let layer = layer.unwrap();
        let mut bad = serde_json::from_str::<Plaza>(&layer).unwrap();
        bad.lifts[0] += 1.;
        let floating = serde_json::to_string(&bad).unwrap();
        bad.lifts.pop();
        let short = serde_json::to_string(&bad).unwrap();
        for (revision, ext) in [(23, &layer), (22, &floating), (22, &short)] {
            let mut unchanged = base.clone();
            assert!(Game::join_guard_checkpoint(&mut unchanged, Some(ext), revision).is_none());
            assert_eq!(unchanged, base);
        }
        let mut inline = raw.clone();
        assert!(Game::join_guard_checkpoint(&mut inline, Some(&layer), 22).is_none());
    }

    #[test]
    fn deck_height_and_removed_cover_persist_without_lifting_legacy_towers() {
        let mut g = planning_game();
        let d = plan(&mut g);
        d.field = field::Field::layout(0);
        let p = d.field.panels().next().unwrap().1.unwrap();
        let top = d.field.support(p).unwrap();
        d.place(1, p, 0.);
        assert!(d.field.move_panel(1, None));
        let raw = g.defense_snapshot().unwrap();
        let mut next = Game::default();
        assert!(next.resume_defense(&raw));
        let d = plan(&mut next);
        assert_eq!(d.towers[0].lift, top - floor(p));
        assert_eq!(d.field.panels().nth(1), Some((1, None)));
        let mut bad = Checkpoint::read(&raw).unwrap();
        bad.towers[0].lift += 1.;
        assert!(!bad.valid());
        bad.towers[0].lift -= 1.;
        assert!(bad.field.as_mut().unwrap().move_panel(0, None));
        assert!(!bad.valid());
        let mut old: serde_json::Value = serde_json::from_str(&raw).unwrap();
        old.as_object_mut().unwrap().remove("field");
        old["towers"][0].as_object_mut().unwrap().remove("lift");
        assert!(next.resume_defense(&old.to_string()));
        let d = plan(&mut next);
        assert_eq!(d.towers[0].lift, 0.);
        assert!(d.field.panels().next().is_none());
    }

    #[test]
    fn tower_damage_survives_resume_without_replaying_repairs() {
        let mut g = planning_game();
        let d = plan(&mut g);
        let p = pt(0., -140.);
        d.plan.choices = None;
        d.place(1, p, 0.);
        let old = g.defense_snapshot().unwrap();
        assert!(!old.contains("wear") && !old.contains("sunk"));
        let mut next = Game {
            extraction_bank: 1000,
            ..Default::default()
        };
        assert!(next.resume_defense(&old));
        let d = plan(&mut next);
        assert_eq!(d.towers[0].wear, 0.);
        d.damage_works(p, 1., 50.);
        d.command(plan::Action::Repair);
        d.damage_works(p, 1., 45.);
        assert_eq!(d.cash, 700);
        let raw = next.defense_snapshot().unwrap();
        let mut bad = Checkpoint::read(&raw).unwrap();
        for wear in [-1., 100., f32::NAN] {
            bad.towers[0].wear = wear;
            assert!(!bad.valid());
        }
        g.extraction_bank = 620;
        assert!(g.resume_defense(&raw));
        let d = plan(&mut g);
        assert_eq!((d.towers[0].wear, d.sunk, d.cash), (45., 300, 620));
        d.plan.selected = Some(0);
        d.command(plan::Action::Sell);
        assert_eq!((d.sunk, d.cash), (570, 1350));
        assert_eq!(d.net(2000), 1430);
    }

    #[test]
    fn retired_facilities_resume_with_their_original_ids_and_refund_once() {
        let mut g = planning_game();
        let d = plan(&mut g);
        d.plan.choices = None;
        let ids = [6, 8, 10];
        for k in ids {
            d.towers.push(Tower::new(k, pt(-22., -130.), PI));
        }
        let raw = g.defense_snapshot().unwrap();
        let mut next = Game::default();
        assert!(next.resume_defense(&raw));
        let d = plan(&mut next);
        let mut cash = d.cash;
        for k in ids {
            assert_eq!(d.towers[0].kind, k);
            d.plan.selected = Some(0);
            d.plan.kind = k;
            d.command(plan::Action::Sell);
            d.command(plan::Action::Sell);
            assert_ne!(d.plan.kind, k);
            cash += works::COST[k];
            assert_eq!(d.cash, cash);
        }
        let sold = next.defense_snapshot().unwrap();
        assert!(Checkpoint::read(&sold).unwrap().towers.is_empty());
    }

    #[test]
    fn paid_upgrades_survive_a_shopping_trip_and_refund_exactly_once() {
        let mut g = planning_game();
        assert_eq!(g.raid.defense_wallet(), Some(2000));
        let s = run(&mut g);
        // The initial 5000 and the first wave's 2000 have already been banked.
        s.bank = 7000;
        let d = s.defense.as_mut().unwrap();
        d.cash = s.bank;
        d.plan.choices = Some([6, 0, 1]);
        d.pick(0);
        d.place(9, pt(20., -150.), PI);
        d.plan.selected = Some(0);
        d.command(plan::Action::Upgrade);
        d.command(plan::Action::Upgrade);
        assert_eq!(d.cash, 4250);
        assert_eq!(g.raid.defense_wallet(), Some(4250));
        let raw = g.defense_snapshot().unwrap();
        let saved = Checkpoint::read(&raw).unwrap();
        assert_eq!((saved.earnings, saved.grants), (2000, 1));
        // Spend another 150 in the shop before continuing the same run.
        let mut next = Game {
            extraction_bank: 4100,
            ..Default::default()
        };
        assert!(next.resume_defense(&raw));
        assert_eq!(next.extraction_bank, 4100);
        assert_eq!(run(&mut next).bank, 4100);
        assert_eq!(next.raid.defense_wallet(), Some(4100));
        assert_eq!(plan(&mut next).cash, 4100);
        assert_eq!(next.defense_snapshot().as_deref(), Some(raw.as_str()));
        let d = plan(&mut next);
        d.plan.selected = Some(0);
        d.command(plan::Action::Sell);
        d.command(plan::Action::Sell);
        assert_eq!(d.cash, 7850);
        assert_eq!(next.raid.defense_wallet(), Some(7850));
        let sold = next.defense_snapshot().unwrap();
        assert!(Checkpoint::read(&sold).unwrap().towers.is_empty());
        next.extraction_bank = next.raid.defense_wallet().unwrap();
        assert!(next.resume_defense(&sold));
        assert_eq!(plan(&mut next).cash, 7850);
        next.raid.finish_defense(true);
        next.settle_bag();
        next.settle_bag();
        assert_eq!(next.extraction_bank, 7850);
    }

    #[test]
    fn large_build_and_ammo_overflow_resume_before_the_next_wave() {
        let mut g = planning_game();
        run(&mut g).value = 206500;
        let d = plan(&mut g);
        d.wave = 30;
        d.hp = 67.;
        d.plan.choices = None;
        d.bonuses[8] = 1;
        d.surge = Some(10);
        d.cash = 206500;
        for i in 0..36 {
            d.place(
                5,
                pt(-35. + (i % 6) as f32 * 6., -150. + (i / 6) as f32 * 5.),
                PI,
            );
        }
        d.plan.selected = Some(3);
        for _ in 0..3 {
            d.command(plan::Action::Upgrade);
        }
        d.towers[3].yaw = PI * 0.5;
        d.extra[0] = 70000;
        g.raid.ammo[WEAPONS[0].index()] = u16::MAX;
        g.raid.mini_frogs_defeated = 1761;
        g.raid.select_sortie_weapon(Some(2), false);
        let raw = g.defense_snapshot().unwrap();
        let mut next = Game {
            extraction_bank: g.raid.defense_wallet().unwrap(),
            ..Default::default()
        };
        assert!(next.resume_defense(&raw));
        assert_eq!(next.defense_snapshot().as_deref(), Some(raw.as_str()));
        assert_eq!(next.raid.sortie_slot(), 2);
        assert_eq!(
            next.raid.round_counts(WEAPONS[0]),
            g.raid.round_counts(WEAPONS[0])
        );
        let d = plan(&mut next);
        assert_eq!(d.towers.len(), 36);
        assert_eq!(d.towers[3].level, 4);
        assert_eq!(d.surge, Some(10));
        assert_eq!(d.cash, 187000);
        d.command(plan::Action::Start);
        assert!(next.defense_snapshot().is_none());
        plan(&mut next).launch();
        assert_eq!(plan(&mut next).wave, 31);
        assert_eq!(plan(&mut next).pending, Defense::count_for(31));
        assert!(next.defense_snapshot().is_none());
    }

    #[test]
    fn bad_checkpoint_cannot_replace_a_live_game() {
        let mut g = planning_game();
        let raw = g.defense_snapshot().unwrap();
        for (key, value) in [
            ("version", serde_json::json!(0)),
            ("wave", serde_json::json!(0)),
            ("flawless", serde_json::json!(1)),
            ("relaxed", serde_json::json!(1)),
            ("grants", serde_json::json!(1)),
            ("earnings", serde_json::json!(4294967295u32)),
            ("loaded", serde_json::json!([999, 0])),
            ("guns", serde_json::json!([999, 30])),
            ("bonuses", serde_json::json!([0, 0, 0, 0, 0, 0, 0, 0, 255])),
            ("choices", serde_json::json!([0, 0, 10])),
            ("choices", serde_json::json!([0, 1, 999])),
            (
                "towers",
                serde_json::json!([{"kind":100,"pos":[0,0],"yaw":0,"level":1}]),
            ),
        ] {
            let mut obj = serde_json::from_str::<serde_json::Value>(&raw).unwrap();
            obj[key] = value;
            let edited = obj.to_string();
            assert_eq!(Game::checkpoint_info(&edited), None, "{key}");
            assert!(!g.resume_defense(&edited), "{key}");
        }
        assert!(!g.resume_defense(&"x".repeat(MAX_BYTES + 1)));
        assert!(!g.resume_defense(&raw[..raw.len() - 1]));
        assert_eq!(g.defense_snapshot().as_deref(), Some(raw.as_str()));
    }
}
