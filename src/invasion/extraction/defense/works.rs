//! Use the same currency for the shop and field equipment. A tower owns both its position and cooldown.
use super::*;

pub(in crate::invasion::extraction) const NAMES: [&str; 11] = [
    "武理减速带",
    "自动还书机",
    "南湖风洞",
    "广场舞音响",
    "石楠花坛",
    "单车路障",
    "创新菜摊",
    "校医院",
    "迷路校门",
    "小蛋蛋车",
    "广场门禁",
];
pub(super) const COST: [u32; 11] = [500, 1000, 1000, 750, 750, 500, 750, 750, 1000, 1250, 500];
pub(super) const GRANT: u32 = 1000;

// The turnstile's outer posts sit three metres either side of its centre.
pub(super) fn half_width(kind: usize) -> f32 {
    match kind {
        0 => 5.,
        2 | 8 => 3.,
        10 => 3.12,
        _ => 1.35,
    }
}

pub(super) const HELP: [&str; 11] = [
    "经过时减速，高级带可颠退",
    "自动发射图书，优先拦截前排",
    "朝箭头方向吹风，击退来敌",
    "范围停步，按 6 震退广场来敌",
    "周期花粉伤害，减速时加倍",
    "拦下前排，耐久每波恢复",
    "试吃后停步并打断蓄力",
    "靠近时恢复生命并抢修馆藏",
    "将前排送回上一个路段",
    "接走一只普通兵，送回主楼",
    "定期大范围减速",
];
pub(super) const PERKS: [(&str, &str); 11] = [
    ("建议再加一条", "减速持续时间 +35%"),
    ("论文连发", "还书机额外弹射一次"),
    ("科研成果转化", "风洞与音响冷却缩短"),
    ("工交车", "附近三种工事联动提速"),
    ("厚德博学", "本局武器伤害 +20%"),
    ("校门口见", "校门和校车冷却缩短"),
    ("奖金到账", "立即获得 1000 现金"),
    ("紧急修缮", "恢复 30% 图书馆控制权"),
    ("追求卓越", "所有工事等级上限 +1"),
    ("应急供电", "下波工事充能速度 +50%"),
    ("火力支援", "下波武器伤害额外 +75%"),
];

pub(in crate::invasion::extraction) struct Tower {
    pub(in crate::invasion::extraction) kind: usize,
    pub(in crate::invasion::extraction) p: Vec2,
    pub(in crate::invasion::extraction) level: u8,
    pub(super) yaw: f32,
    pub(super) flash: f32,
    pub(super) shot: Option<(u32, Vec2)>,
    pub(super) reload: f32,
    pub(super) linked: bool,
    uses: u8,
}
impl Tower {
    pub(super) fn new(kind: usize, p: Vec2, yaw: f32) -> Self {
        Self {
            kind,
            p,
            level: 1,
            yaw,
            flash: 0.,
            shot: None,
            reload: 0.,
            linked: false,
            uses: 0,
        }
    }
    pub(super) fn reset(&mut self) {
        self.flash = 0.;
        self.shot = None;
        self.reload = 0.;
        self.uses = 0;
    }
    pub(super) fn radius(&self) -> f32 {
        [5.5, 19., 19., 11., 9., 4., 10., 13., 6., 9., 13.][self.kind]
            + (self.level - 1) as f32 * if self.kind == 0 { 0. } else { 1.5 }
    }
    pub(super) fn affects(&self, p: Vec2) -> bool {
        let v = p - self.p;
        let dir = pt(self.yaw.sin(), self.yaw.cos());
        match self.kind {
            0 => v.dot(dir).abs() < 1.65 && v.dot(dir.perp()).abs() < 5.4,
            2 => v.dot(dir) > 0. && v.dot(dir) > v.length() * 0.68 && v.length() < self.radius(),
            _ => v.length_squared() < self.radius().powi(2),
        }
    }
}

impl Defense {
    // Lifetime net is for the results screen only. Never reapply it to the
    // wallet: earlier waves may already have funded purchases in the shop.
    pub(in crate::invasion::extraction) fn net(&self, earnings: u32) -> i64 {
        let invested = self
            .towers
            .iter()
            .map(|b| i64::from(COST[b.kind]) * i64::from(b.level))
            .sum::<i64>();
        i64::from(earnings) + i64::from(self.grants) * i64::from(GRANT) - invested
    }
    pub(super) fn max_level(&self) -> u8 {
        3 + self.bonuses[8]
    }
    pub(super) fn record_clear(&mut self, kills: usize) {
        if self.wave <= self.cleared {
            return;
        }
        if self.wave > 1 && !self.breached {
            self.flawless += 1;
        }
        self.cleared = self.wave;
        self.kills_at_clear = kills;
    }
    pub(super) fn reward(&mut self, kills: u32) {
        self.record_clear(kills as usize);
        self.break_time = BREAK;
        self.surge = None;
        self.plan.new_break(self.wave, kills, self.bonuses, self.hp);
    }
    pub(super) fn pick(&mut self, index: usize) {
        if let Some(choices) = self.plan.choices.take() {
            let i = choices[index];
            match i {
                6 => {
                    self.grants = self.grants.saturating_add(1);
                    self.cash = self.cash.saturating_add(GRANT);
                }
                7 => self.hp = (self.hp + 30.).min(100.),
                9 | 10 => self.surge = Some(i),
                _ => self.bonuses[i] += 1,
            }
            self.plan.message(PERKS[i].0);
        }
    }
    pub(super) fn linked(&self, index: usize) -> bool {
        let b = &self.towers[index];
        let mut kinds = 0u16;
        for other in &self.towers {
            if b.p.distance_squared(other.p) < 18. * 18. {
                kinds |= 1 << other.kind;
            }
        }
        kinds.count_ones() >= 3
    }
    pub(super) fn operate(
        &mut self,
        dt: f32,
        actors: &mut [MiniFrog],
        player: Vec2,
        life: &mut f32,
    ) -> Vec<(u32, f32)> {
        let mut hits = Vec::new();
        // Apply slow fields before pollen damage regardless of purchase order.
        let count = self.towers.len();
        for (i, slow_pass) in (0..count)
            .map(|i| (i, true))
            .chain((0..count).map(|i| (i, false)))
        {
            if matches!(self.towers[i].kind, 0 | 10) != slow_pass {
                continue;
            }
            let link = if self.towers[i].linked {
                1. + self.bonuses[3] as f32 * 0.25
            } else {
                1.
            };
            let b = &mut self.towers[i];
            let lv = b.level as f32;
            let boost = match b.kind {
                2 | 3 => self.bonuses[2],
                8 | 9 => self.bonuses[5],
                _ => 0,
            } as f32;
            b.reload = (b.reload
                - dt * if self.surge == Some(9) { 1.5 } else { 1. } * link * (1. + boost * 0.24))
                .max(0.);
            b.flash = (b.flash - dt).max(0.);
            if let Some((id, pos)) = &mut b.shot {
                if let Some(target) = actors.iter().find(|f| f.id == *id) {
                    *pos = target.pos;
                }
                if b.flash <= 0. {
                    let power = 18. + 8. * lv;
                    hits.push((*id, power));
                    for f in actors
                        .iter()
                        .filter(|f| f.id != *id && f.pos.distance_squared(*pos) < 81.)
                        .take(self.bonuses[1] as usize)
                    {
                        hits.push((f.id, power * 0.65));
                    }
                    b.shot = None;
                }
            }
            // A fully upgraded or linked book launcher can recharge before
            // impact. It must not overwrite the projectile already in flight.
            if b.reload > 0. || b.shot.is_some() {
                continue;
            }
            if b.kind == 7 {
                if player.distance(b.p) < b.radius() && (*life < 100. || self.hp < 100.) {
                    *life = (*life + 5. + lv * 3.).min(100.);
                    self.hp = (self.hp + lv).min(100.);
                    b.reload = 5.;
                    b.flash = TRAVEL;
                }
                continue;
            }
            if b.kind == 1 {
                if let Some(f) = actors.iter().filter(|f| b.affects(f.pos)).min_by(|a, c| {
                    a.pos
                        .distance_squared(approach::GOAL)
                        .total_cmp(&c.pos.distance_squared(approach::GOAL))
                }) {
                    b.shot = Some((f.id, f.pos));
                    b.flash = TRAVEL;
                    b.reload = 1.46 - 0.23 * lv;
                }
                continue;
            }
            for f in actors.iter_mut() {
                if !b.affects(f.pos) {
                    continue;
                }
                let Some(r) = self.runners.iter_mut().find(|r| r.id == f.id) else {
                    continue;
                };
                let boss = r.troop == Troop::Boss;
                let resist = if boss { 0.25 } else { 1. };
                let cooldown = match b.kind {
                    0 | 10 => {
                        r.slow = r
                            .slow
                            .max((2.2 + 0.4 * lv) * (1. + 0.35 * self.bonuses[0] as f32));
                        if b.kind == 0 && lv >= 3. {
                            r.recoil = r.recoil.max(0.13 * resist);
                        }
                        if b.kind == 10 { 3. } else { 1.45 }
                    }
                    2 => {
                        r.recoil = r.recoil.max((0.43 + lv * 0.13) * resist);
                        5.
                    }
                    3 => {
                        r.delay = r.delay.max((0.82 + lv * 0.36) * resist);
                        6.5
                    }
                    4 => {
                        hits.push((f.id, (6. + lv * 3.) * if r.slow > 0. { 2. } else { 1. }));
                        1.65
                    }
                    5 => {
                        if b.uses >= 3 + b.level * 2 {
                            break;
                        }
                        b.uses += 1;
                        r.delay = r.delay.max((1.4 + lv * 0.4) * resist);
                        0.7
                    }
                    6 => {
                        r.windup = 0.;
                        r.delay = r.delay.max((1. + lv * 0.38) * resist);
                        4.5
                    }
                    8 | 9 => {
                        if r.resolve < 0.
                            || b.uses > b.level
                            || boss
                            || r.step == 0
                            || (b.kind == 9 && f.elite)
                        {
                            continue;
                        }
                        b.uses += 1;
                        r.capture = 0.;
                        r.windup = 0.;
                        r.recoil = 0.;
                        if b.kind == 9 {
                            f.pos = approach::spawn(r.lane, r.slot);
                            r.step = 0;
                        } else {
                            let back = -(17. + lv * 5.);
                            approach::advance(&mut f.pos, r.lane, r.slot, &mut r.step, back);
                        }
                        if b.kind == 9 { 30. - lv * 2. } else { 12. - lv }
                    }
                    _ => continue,
                };
                b.flash = TRAVEL;
                b.reload = cooldown;
                if matches!(b.kind, 5 | 8 | 9) {
                    break;
                }
            }
        }
        hits
    }
}

impl Raid {
    pub(in crate::invasion) fn weapon_bonus(&self) -> f32 {
        self.sortie
            .as_ref()
            .and_then(|s| s.defense.as_ref())
            .map_or(1., |d| {
                1. + d.bonuses[4] as f32 * 0.2 + if d.surge == Some(10) { 0.75 } else { 0. }
            })
    }
}
