//! Library assault and defense. The original sortie still owns aim, damage,
//! pickup reach and weapons. The only money credited is earned in this run.
use super::*;
#[cfg(not(target_arch = "wasm32"))]
mod preview;

pub(super) const WAVES: u8 = 5;
const BREAK: f32 = 14.;
const TRAVEL: f32 = 0.42;
const HEAL_INTERVAL: f32 = 2.5;
const HEAL_RADIUS: f32 = 14.;
const HEAL_FLASH: f32 = 0.55;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Troop {
    #[default]
    Regular,
    Scout,
    Heavy,
    Medic,
}

// Each rank spawns once on each approach. The last medic trails the armor.
fn formation(wave: u8) -> &'static [Troop] {
    use Troop::*;
    match wave {
        2 => &[Scout, Regular, Regular],
        3 => &[Scout, Regular, Heavy, Medic],
        4 => &[Scout, Scout, Regular, Heavy, Medic],
        5 => &[Scout, Scout, Regular, Heavy, Heavy, Medic],
        _ => &[],
    }
}

#[derive(Default)]
struct Runner {
    id: u32,
    troop: Troop,
    step: usize,
    slow: f32,
    recoil: f32,
    delay: f32,
    heal_cd: f32,
    heal_flash: f32,
}

#[derive(Default)]
struct Post {
    reload: f32,
    flash: f32,
    shot: Option<(u32, Vec2)>,
}
pub(super) struct Defense {
    pub(super) wave: u8,
    pub(super) hp: f32,
    pub(super) break_time: f32,
    pub(super) points: u8,
    pub(super) level: [u8; 3],
    pub(super) cooldown: f32,
    pub(super) pending: usize,
    pub(super) visited: bool,
    clock: f32,
    runners: Vec<Runner>,
    posts: [Post; 4],
    pulse: f32,
}

pub(super) fn site(kind: usize, lane: usize) -> Vec2 {
    let side = if lane == 0 { -1. } else { 1. };
    match kind {
        0 => approach::front(lane) + pt(0., -1.),
        1 => approach::front(lane) + pt(side * 3.5, 0.),
        _ => library::CENTER + pt(4.2, -22.),
    }
}

impl Defense {
    pub(crate) fn troop(&self, id: u32) -> Troop {
        // The original garrison has no route runners.
        self.runners
            .iter()
            .find(|r| r.id == id)
            .map_or(Troop::Regular, |r| r.troop)
    }
    pub(crate) fn heal_flash(&self, id: u32) -> f32 {
        self.runners
            .iter()
            .find(|r| r.id == id)
            .map_or(0., |r| r.heal_flash)
    }
    fn new() -> Self {
        Self {
            wave: 1,
            hp: 100.,
            break_time: 0.,
            points: 0,
            level: [0; 3],
            cooldown: 0.,
            pending: 0,
            visited: false,
            clock: 0.,
            runners: Vec::with_capacity(12),
            posts: Default::default(),
            pulse: 0.,
        }
    }
    pub(super) fn draw(&self, s: &mut Scene, t: f32) {
        for b in barricades() {
            barricade_art::draw(s, b.p, b.radius, b.top);
        }
        fixtures::objective(s, approach::GOAL, self.hp / 100., t);
        for (i, post) in self.posts.iter().enumerate() {
            let kind = i / 2;
            fixtures::tower(
                s,
                kind,
                site(kind, i % 2),
                self.level[kind],
                post.flash / TRAVEL,
                t,
                post.shot.map(|(_, p)| p),
            );
        }
        fixtures::tower(
            s,
            2,
            site(2, 0),
            self.level[2],
            self.pulse / TRAVEL,
            t,
            None,
        );
    }
    fn reinforce(&mut self, slot: usize) -> &'static str {
        if self.points == 0 {
            return "本次建设点已用完";
        }
        if self.level[slot] >= 3 {
            return "设施已满级";
        }
        self.points -= 1;
        self.level[slot] += 1;
        [
            "广场双路门禁已加固",
            "广场双路还书机已加固",
            "大厅静音广播已加固",
        ][slot]
    }
    fn broadcast(&mut self, actors: &[MiniFrog]) -> &'static str {
        if self.level[2] == 0 {
            return "整备时按 6 安装静音广播";
        }
        if self.cooldown > 0. {
            return "广播正在冷却";
        }
        let mut active = false;
        for runner in &mut self.runners {
            if actors.iter().any(|f| f.id == runner.id && f.pos.y > -160.) {
                runner.recoil = 0.58 + 0.15 * self.level[2] as f32;
                runner.delay = 1.35;
                active = true;
            }
        }
        if !active {
            return "等奶蛙进入广场再开广播";
        }
        self.pulse = TRAVEL;
        self.cooldown = 21. - 3. * self.level[2] as f32;
        "请保持安静 · 奶蛙已震退"
    }
    fn begin(&mut self) {
        self.wave += 1;
        self.pending = 2 * formation(self.wave).len();
        self.clock = 0.;
        self.runners.clear();
        self.posts = Default::default();
        self.cooldown = 0.;
        self.pulse = 0.;
    }
    fn spawn(&mut self, dt: f32, actors: &mut Vec<MiniFrog>, next: &mut u32) {
        self.clock -= dt;
        while self.pending > 0 && self.clock <= 0. {
            let i = self.runners.len();
            let troop = formation(self.wave)[i / 2];
            let hp = match troop {
                Troop::Regular => 54.,
                Troop::Scout => 36.,
                Troop::Heavy => 130.,
                Troop::Medic => 48.,
            } + 6. * (self.wave - 2) as f32;
            actors.push(MiniFrog {
                student: usize::MAX,
                id: *next,
                pos: approach::spawn(i % 2, i / 2),
                y: 0.,
                yaw: 0.,
                hp,
                max_hp: hp,
                hop_phase: i as f32 * 1.7,
                attack_cd: 0.8,
                elite: troop == Troop::Heavy,
                hit_flash: 0.,
            });
            self.runners.push(Runner {
                id: *next,
                troop,
                heal_cd: HEAL_INTERVAL,
                ..Default::default()
            });
            *next += 1;
            self.pending -= 1;
            self.clock += if i.is_multiple_of(2) { 0.46 } else { 1.10 };
        }
    }

    // Two independent lanes. Resolve a book at the end of its visible
    // flight and by entity id, even if another frog died in the meantime.
    fn towers(&mut self, dt: f32, actors: &[MiniFrog]) -> [Option<(u32, f32)>; 2] {
        let mut hits = [None; 2];
        for (i, post) in self.posts.iter_mut().enumerate() {
            let kind = i / 2;
            let level = self.level[kind] as f32;
            if level == 0. {
                continue;
            }
            let p = site(kind, i % 2);
            post.reload = (post.reload - dt).max(0.);
            post.flash = (post.flash - dt).max(0.);
            if let Some((id, pos)) = &mut post.shot {
                if let Some(f) = actors.iter().find(|f| f.id == *id) {
                    *pos = f.pos;
                }
                if post.flash <= 0. {
                    hits[i % 2] = Some((*id, 18. + 8. * level));
                    post.shot = None;
                }
            }
            if post.reload > 0. {
                continue;
            }
            if kind == 0 {
                for frog in actors
                    .iter()
                    .filter(|a| a.pos.distance(p) < 11. + 2. * level)
                {
                    if let Some(r) = self.runners.iter_mut().find(|r| r.id == frog.id) {
                        r.slow = 2.2 + 0.4 * level;
                        post.reload = 3.;
                        post.flash = TRAVEL;
                    }
                }
            } else if let Some(frog) = actors
                .iter()
                .filter(|a| a.pos.distance(p) < 19. + 2. * level)
                .max_by(|a, b| a.pos.y.total_cmp(&b.pos.y))
            {
                post.reload = 1.46 - 0.23 * level;
                post.flash = TRAVEL;
                post.shot = Some((frog.id, frog.pos));
            }
        }
        hits
    }

    fn march(
        &mut self,
        dt: f32,
        actors: &mut [MiniFrog],
        player: Vec2,
        feet: f32,
        eye: f32,
    ) -> f32 {
        let mut damage = 0.;
        // One medic per lane. Resolve both pulses after movement so swap_remove
        // and spawn order have no effect on which teammates are in range.
        let mut pulses = [None; 2];
        for f in actors.iter_mut() {
            let Some((i, r)) = self
                .runners
                .iter_mut()
                .enumerate()
                .find(|(_, r)| r.id == f.id)
            else {
                continue;
            };
            let speed = if f.pos.y < -166. {
                13.5
            } else {
                6.2 + 0.45 * self.wave as f32
            };
            let (stride, breach) = match r.troop {
                Troop::Regular => (1., 7.),
                Troop::Scout => (1.16, 4.),
                Troop::Heavy => (0.84, 16.),
                Troop::Medic => (0.86, 4.),
            };
            let pace = if r.slow > 0. {
                stride * (0.57 - 0.08 * self.level[0] as f32)
            } else {
                stride
            };
            let back = r.recoil.min(dt);
            r.recoil -= back;
            r.slow = (r.slow - dt).max(0.);
            r.delay = (r.delay - dt).max(0.);
            r.heal_flash = (r.heal_flash - dt / HEAL_FLASH).max(0.);
            f.attack_cd = (f.attack_cd - dt).max(0.);
            f.hit_flash = (f.hit_flash - dt).max(0.);
            let old = f.pos;
            let distance = if back > 0. {
                -18. * back
            } else {
                speed * pace * dt
            };
            let reached = approach::advance(&mut f.pos, i % 2, i / 2, &mut r.step, distance);
            let d = (f.pos - old) * distance.signum();
            if d.length_squared() > 0.000001 {
                let a = (-d.x).atan2(d.y) - f.yaw;
                f.yaw += a.sin().atan2(a.cos()) * (1. - (-14. * dt).exp());
            }
            f.hop_phase += dt * if reached { 3.2 } else { 8.3 * pace };
            f.y = f.hop_phase.sin().abs() * if reached { 0.14 } else { 0.46 };
            if r.troop == Troop::Medic && back == 0. && f.hp > 0. {
                r.heal_cd -= dt;
                if r.heal_cd <= 0. {
                    r.heal_cd += HEAL_INTERVAL;
                    pulses[i % 2] = Some((f.id, f.pos));
                }
            }
            if reached && r.delay <= 0. {
                self.hp = (self.hp - breach).max(0.);
                r.delay = 1.6;
            }
            if back == 0.
                && f.attack_cd <= 0.
                && f.pos.distance(player) < 1.82
                && player_overlaps_height(feet, eye, f.vertical_span())
            {
                f.attack_cd = 1.6;
                damage += if f.elite { 25. } else { 14. };
            }
        }
        for (id, center) in pulses.into_iter().flatten() {
            for f in actors.iter_mut() {
                if f.id == id
                    || f.hp <= 0.
                    || f.hp >= f.max_hp
                    || f.pos.distance_squared(center) > HEAL_RADIUS * HEAL_RADIUS
                {
                    continue;
                }
                f.hp = (f.hp + 10.).min(f.max_hp);
                if let Some(r) = self.runners.iter_mut().find(|r| r.id == f.id) {
                    r.heal_flash = 1.;
                }
            }
        }
        damage
    }
}

impl Game {
    pub(crate) fn deploy_defense(&mut self, index: usize) {
        self.start_extraction_at(index);
        let r = &mut self.raid;
        r.apply_kit(self.store.defense_bag());
        let s = r.sortie.as_mut().unwrap();
        s.loot.clear();
        s.defense = Some(Defense::new());
        s.notify("第一波 · 攻入图书馆，清除奶蛙");
    }
}

impl Raid {
    pub(crate) fn defending(&self) -> bool {
        self.sortie.as_ref().is_some_and(|s| s.defense.is_some())
    }
    pub(super) fn occupy_library(&mut self) {
        for z in [-14., 0., 14.] {
            self.try_sortie_spawn(library::CENTER + pt(0., z), false, false);
        }
        for (x, z) in [(0., -136.), (-8., -118.), (9., -112.)] {
            self.try_sortie_spawn(pt(x, z), false, false);
        }
    }
    pub(super) fn advance_defense(&mut self, dt: f32, cast: Option<usize>, cap: usize) {
        let s = self.sortie.as_mut().unwrap();
        let d = s.defense.as_mut().unwrap();
        if d.wave == 1 && d.break_time == 0. {
            d.visited |= hall::inside(self.player) && (self.player_h - library::DECK).abs() < 2.;
            self.step_minions(dt, 1., cap);
            return;
        }
        if d.break_time > 0. {
            let notice = cast
                .filter(|v| (3..6).contains(v))
                .map(|v| d.reinforce(v - 3));
            d.break_time = (d.break_time - dt).max(0.);
            if d.break_time <= 0. {
                d.begin();
                s.notify("博学主楼来袭 · 守住图书馆");
            } else if let Some(msg) = notice {
                s.notify(msg);
            }
            return;
        }
        d.cooldown = (d.cooldown - dt).max(0.);
        d.pulse = (d.pulse - dt).max(0.);
        d.spawn(dt, &mut self.mini_frogs, &mut self.next_entity_id);
        let msg = (cast == Some(5)).then(|| d.broadcast(&self.mini_frogs));
        let damage = d.march(
            dt,
            &mut self.mini_frogs,
            self.player,
            self.player_h,
            self.player_eye_h,
        );
        let hits = d.towers(dt, &self.mini_frogs);
        if let Some(msg) = msg {
            s.notify(msg);
        }
        if damage > 0. {
            self.hurt_typed(damage, DamageType::Physical, "小奶蛙");
        }
        for (id, damage) in hits.into_iter().flatten() {
            if let Some(i) = self.mini_frogs.iter().position(|f| f.id == id) {
                let previous = (self.hit_flash, self.hitmarker_crit);
                self.damage_mini_frog(i, damage);
                (self.hit_flash, self.hitmarker_crit) = previous;
            }
        }
    }
    pub(super) fn finish_defense(&mut self, won: bool) {
        if self.finished() {
            return;
        }
        let s = self.sortie.as_mut().unwrap();
        s.bank = s.bank.saturating_add(s.value);
        self.outcome = if won { Result::Won } else { Result::Lost };
        self.clear_ads();
    }
    pub(super) fn defense_progress(&mut self) {
        if self.finished() {
            return;
        }
        let s = self.sortie.as_mut().unwrap();
        let d = s.defense.as_mut().unwrap();
        if self.life <= 0. || d.hp <= 0. {
            self.finish_defense(false);
            return;
        }
        if !d.visited || d.break_time > 0. || d.pending > 0 || !self.mini_frogs.is_empty() {
            return;
        }
        s.value += 500 * d.wave as u32;
        if d.wave == WAVES {
            self.finish_defense(true);
            return;
        }
        d.points += 1;
        d.break_time = BREAK;
        self.life = (self.life + 45.).min(100.);
        self.armor = (self.armor + 35.).min(MAX_ARMOR);
        s.kit.meds = (s.kit.meds + 1).min(crate::armory::CAPS[2]);
        for (i, k) in WEAPONS.into_iter().enumerate() {
            if self.unlocked[k.index()] {
                self.ammo[k.index()] =
                    (self.ammo[k.index()] + [120, 20][i]).min(crate::armory::CAPS[i] as u16);
            }
        }
        s.notify("本波已守住 · 弹药、生命和护甲已补充");
    }
}

#[cfg(test)]
mod tests;
