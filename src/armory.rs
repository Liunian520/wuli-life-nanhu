//! Session-independent equipment. A plan reserves nothing until deployment.
//! All numbers are game balance values in this single-player mode.
use crate::wardrobe::{GLOVES, SKINS};

// These catalogue positions are also the bit indices in the save file.
const _: () = assert!(KNIVES.len() <= 32 && GLOVES.len() <= 32 && SKINS.len() <= 32);

#[derive(Clone, Copy)]
pub(crate) struct Gun {
    pub name: &'static str,
    pub price: u32,
    pub mag: u16,
    pub damage: f32,
    pub interval: f32,
    pub spread: f32,
    pub color: u32,
    pub pellets: u8,
}
macro_rules! gun {
    ($name:literal,$price:literal,$mag:literal,$damage:literal,$ms:literal,$spread:literal,$color:literal,$pellets:literal) => {
        Gun {
            name: $name,
            price: $price,
            mag: $mag,
            damage: $damage,
            interval: $ms as f32 / 1000.,
            spread: $spread as f32 / 1000.,
            color: $color,
            pellets: $pellets,
        }
    };
}
pub(crate) const GUNS: [Gun; 35] = [
    gun!("Glock-18", 360, 20, 20., 146, 23, 0x647f80, 1),
    gun!("P2000", 410, 13, 27., 168, 19, 0x677ea5, 1),
    gun!("USP-S", 520, 12, 29., 170, 16, 0x449997, 1),
    gun!("双持 92", 630, 30, 21., 109, 28, 0xd4a268, 1),
    gun!("P250", 550, 13, 33., 177, 20, 0x8b9195, 1),
    gun!("Five-SeveN", 650, 20, 25., 138, 17, 0x5673a7, 1),
    gun!("Tec-9", 720, 18, 26., 127, 24, 0x9b8c71, 1),
    gun!("CZ75-Auto", 760, 12, 21., 80, 31, 0x739267, 1),
    gun!("沙漠之鹰", 1250, 7, 68., 316, 12, 0xe8b552, 1),
    gun!("R8 左轮", 1150, 8, 77., 404, 14, 0x948dad, 1),
    gun!("MAC-10", 940, 30, 13., 61, 32, 0xb68148, 1),
    gun!("MP9", 1050, 30, 14., 59, 30, 0x5289a8, 1),
    gun!("MP7", 1200, 40, 13., 68, 26, 0x4f937e, 1),
    gun!("MP5-SD", 1490, 30, 16., 75, 20, 0x788e95, 1),
    gun!("UMP-45", 1320, 25, 22., 95, 23, 0xa09f65, 1),
    gun!("P90", 1850, 50, 13., 64, 25, 0xc67445, 1),
    gun!("PP-野牛", 1570, 64, 11., 70, 26, 0x6e7aa3, 1),
    gun!("Nova", 1200, 8, 14., 680, 93, 0xc9996b, 8),
    gun!("XM1014", 2300, 7, 11., 285, 86, 0x83916b, 7),
    gun!("MAG-7", 1650, 5, 15., 595, 80, 0x57818c, 8),
    gun!("短管霰弹枪", 1400, 7, 17., 700, 115, 0xbc7452, 8),
    gun!("M249", 3300, 100, 21., 85, 36, 0x8e9152, 1),
    gun!("内格夫", 3000, 150, 16., 69, 39, 0x9b7862, 1),
    gun!("AK-47", 2400, 30, 31., 101, 18, 0xc3845f, 1),
    gun!("M4A4", 2450, 30, 26., 89, 15, 0x598aaf, 1),
    gun!("M4A1-S", 2600, 20, 31., 99, 11, 0x6a9995, 1),
    gun!("法玛斯", 1830, 25, 24., 93, 19, 0x648b8f, 1),
    gun!("加利尔 AR", 1720, 35, 23., 97, 22, 0xb09158, 1),
    gun!("AUG", 2740, 30, 28., 98, 13, 0x7da76b, 1),
    gun!("SG 553", 2820, 30, 34., 117, 12, 0xcc8651, 1),
    gun!("SSG 08", 2000, 10, 113., 980, 3, 0x689dbc, 1),
    gun!("AWP", 3600, 5, 203., 1150, 1.5, 0x759356, 1),
    gun!("G3SG1", 4160, 20, 74., 272, 6, 0x8f9755, 1),
    gun!("SCAR-20", 4300, 20, 70., 253, 5, 0xd5a35d, 1),
    gun!("电击器", 880, 1, 220., 1200, 10, 0x65d3e4, 1),
];
/// Same reference speed as a stock MP7. Skins never affect pace.
pub(crate) const BLADE_PACE: f32 = 1.13;
pub(crate) fn gun_pace(id: usize) -> f32 {
    match id {
        3 | 8 | 9 => 1.02,
        0..=2 | 4..=7 | 34 => 1.06,
        10 | 11 => 1.03,
        12..=16 => 1.,
        17..=20 => 0.94,
        21..=22 => 0.82,
        23..=29 => 0.96,
        30 => 0.93,
        31 => 0.85,
        _ => 0.88,
    }
}
pub(crate) const KNIVES: [&str; 23] = [
    "匕首",
    "蝴蝶刀",
    "龙脊",
    "折刀",
    "刺刀",
    "锯背刺刀",
    "钩刃",
    "爪刀",
    "猎刀",
    "弯刃",
    "双匕",
    "鲍伊刀",
    "短折刀",
    "细剑",
    "鹰爪",
    "熊刃",
    "经典刀",
    "系绳刀",
    "游猎刀",
    "求生刀",
    "镂骨刀",
    "反曲刀",
    "直刀",
];
pub(crate) const DEFAULT_GUNS: [usize; 2] = [12, 31];
pub(crate) const ITEMS: [&str; 3] = ["通用弹", "狙击弹", "急救包"];
pub(crate) const STEP: [u32; 3] = [30, 5, 1];
pub(crate) const PRICE: [u32; 3] = [120, 180, 160];
pub(crate) const CAPS: [u32; 3] = [300, 60, 5];
pub(crate) fn slot(id: usize) -> usize {
    usize::from((30..34).contains(&id))
}
pub(crate) fn blade_price(id: usize) -> u32 {
    if id < 3 { 0 } else { 650 + id as u32 * 130 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Armory {
    pub guns: [u32; GUNS.len()],
    pub selected: [usize; 2],
    pub enabled: [bool; 2],
    pub knives: u32,
    pub blade: u8,
    pub glove: u8,
    pub skin: u8,
    pub gloves: u32,
    pub skins: u32,
    pub stock: [u32; 3],
    pub plan: [u32; 3],
    pub packs: [u32; 2],
}
impl Default for Armory {
    fn default() -> Self {
        let mut guns = [0; GUNS.len()];
        for id in DEFAULT_GUNS {
            guns[id] = 2;
        }
        Self {
            guns,
            selected: DEFAULT_GUNS,
            enabled: [true; 2],
            knives: 7,
            blade: 0,
            glove: 0,
            skin: 0,
            gloves: 1,
            skins: 1,
            stock: [240, 40, 4],
            plan: [120, 20, 2],
            packs: [0; 2],
        }
    }
}
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Bag {
    pub guns: [Option<usize>; 2],
    pub supplies: [u32; 3],
    pub blade: u8,
    pub glove: u8,
    pub skin: u8,
}
fn pay(wallet: &mut u32, price: u32) -> bool {
    let Some(left) = wallet.checked_sub(price) else {
        return false;
    };
    *wallet = left;
    true
}
impl Armory {
    pub fn bag(&self) -> Bag {
        let mut bag = Bag {
            blade: self.blade,
            glove: self.glove,
            skin: self.skin,
            ..Default::default()
        };
        for (i, id) in self.selected.into_iter().enumerate() {
            if self.enabled[i] && self.guns[id] > 0 && self.stock[i].min(self.plan[i]) > 0 {
                bag.guns[i] = Some(id);
                bag.supplies[i] = self.plan[i].min(self.stock[i]);
            }
        }
        bag.supplies[2] = self.stock[2].min(self.plan[2]);
        bag
    }
    /// A defense round borrows the loadout and uses its own resupplies.
    pub fn defense_bag(&self) -> Bag {
        let mut bag = self.bag();
        if bag.guns == [None, None] {
            bag.guns[0] = Some(DEFAULT_GUNS[0]);
        }
        for (i, n) in [120, 20].into_iter().enumerate() {
            if bag.guns[i].is_some() {
                bag.supplies[i] = bag.supplies[i].max(n);
            }
        }
        bag.supplies[2] = bag.supplies[2].max(2);
        bag
    }
    pub fn issue(&mut self) -> Bag {
        let bag = self.bag();
        for i in bag.guns.into_iter().flatten() {
            self.guns[i] -= 1;
        }
        for (stock, n) in self.stock.iter_mut().zip(bag.supplies) {
            *stock -= n;
        }
        bag
    }
    pub fn recover(&mut self, bag: Bag, packs: [u32; 2]) {
        for id in bag.guns.into_iter().flatten() {
            self.guns[id] = self.guns[id].saturating_add(1);
        }
        for (stock, n) in self.stock.iter_mut().zip(bag.supplies) {
            *stock = stock.saturating_add(n);
        }
        for (stock, n) in self.packs.iter_mut().zip(packs) {
            *stock = stock.saturating_add(n);
        }
    }
    pub fn unpack(&mut self) -> String {
        let [n, r] = self.packs;
        if n == 0 && r == 0 {
            return "撤离后可在这里打开带回的物资包".into();
        }
        let adds = [
            n.saturating_mul(15),
            r.saturating_mul(5),
            n.saturating_add(r),
        ];
        for (stock, plus) in self.stock.iter_mut().zip(adds) {
            *stock = stock.saturating_add(plus);
        }
        self.packs = [0; 2];
        format!(
            "已入库   通用弹 +{}   狙击弹 +{}   急救包 +{}",
            adds[0], adds[1], adds[2]
        )
    }
    pub fn buy_supply(&mut self, i: usize, wallet: &mut u32) -> String {
        if let Some(total) = self.stock[i].checked_add(STEP[i])
            && pay(wallet, PRICE[i])
        {
            self.stock[i] = total;
            format!("已入库   {} +{}    /    余额 {}", ITEMS[i], STEP[i], wallet)
        } else {
            "余额不足或仓库已满".into()
        }
    }
    pub fn adjust(&mut self, i: usize, plus: bool) {
        let old = self.plan[i];
        self.plan[i] = if plus {
            (old + STEP[i]).min(CAPS[i])
        } else if old == CAPS[i] && !old.is_multiple_of(STEP[i]) {
            old - old % STEP[i]
        } else {
            old.saturating_sub(STEP[i])
        };
    }
    pub fn buy_gun(&mut self, id: usize, wallet: &mut u32) -> String {
        let Some(n) = self.guns[id].checked_add(1) else {
            return "仓库已满".into();
        };
        if !pay(wallet, GUNS[id].price) {
            return "余额不足，撤离带回更多物资后再来".into();
        }
        self.guns[id] = n;
        self.equip(id)
    }
    pub fn equip(&mut self, id: usize) -> String {
        if self.guns[id] == 0 {
            return "暂无库存，请先购买".into();
        }
        let i = slot(id);
        self.selected[i] = id;
        self.enabled[i] = true;
        if self.plan[i] == 0 {
            self.plan[i] = STEP[i];
        }
        if self.stock[i] == 0 {
            format!("已选择 {}，出发前请补充{}", GUNS[id].name, ITEMS[i])
        } else {
            format!("已装备 {}    /    出击键 {}", GUNS[id].name, i + 1)
        }
    }
    pub fn owns(&self, id: usize) -> bool {
        id < KNIVES.len() && self.knives & (1 << id) != 0
    }
    pub fn knife(&mut self, id: usize, wallet: &mut u32) -> String {
        let Ok(blade) = u8::try_from(id) else {
            return "无法装备".into();
        };
        self.wear(blade, self.glove, self.skin, wallet)
    }
    // A finish is licensed across all blades. Changing the preview never
    // reserves funds or buys an intermediate piece of an outfit.
    pub fn look_price(&self, blade: u8, glove: u8, skin: u8) -> Option<u32> {
        let id = usize::from(blade);
        KNIVES.get(id)?;
        let hand = GLOVES.get(usize::from(glove))?;
        let finish = SKINS.get(usize::from(skin))?;
        let mut total = if self.owns(id) { 0 } else { blade_price(id) };
        if self.gloves & (1 << glove) == 0 {
            total = total.checked_add(hand.price)?;
        }
        if self.skins & (1 << skin) == 0 {
            total = total.checked_add(finish.price)?;
        }
        Some(total)
    }
    pub fn wear(&mut self, blade: u8, glove: u8, skin: u8, wallet: &mut u32) -> String {
        let Some(total) = self.look_price(blade, glove, skin) else {
            return "无法装备".into();
        };
        if !pay(wallet, total) {
            return "余额不足，未购买".into();
        }
        self.knives |= 1 << blade;
        self.gloves |= 1 << glove;
        self.skins |= 1 << skin;
        (self.blade, self.glove, self.skin) = (blade, glove, skin);
        format!("已装备 {}    /    永久保留", KNIVES[usize::from(blade)])
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn encode(&self, bank: u32) -> String {
        let mut row = vec![bank, self.knives, u32::from(self.blade)];
        row.extend(self.selected.map(|i| i as u32));
        row.extend(self.enabled.map(u32::from));
        row.extend(self.plan);
        row.extend(self.stock);
        row.extend(self.packs);
        row.extend(self.guns);
        row.extend([
            u32::from(self.glove),
            u32::from(self.skin),
            self.gloves,
            self.skins,
        ]);
        format!(
            "NANHU3 {}\n",
            row.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn decode(text: &str) -> Option<(u32, Self)> {
        let mut words = text.split_whitespace();
        let version = words.next()?;
        const BASE_FIELDS: usize = 15 + GUNS.len();
        let r = words
            .take(BASE_FIELDS + 5)
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let (r, outfit) = r.split_at_checked(BASE_FIELDS)?;
        let (glove, skin, gloves, skins) = match (version, outfit) {
            ("NANHU2", []) => (0, 0, 1, 1),
            ("NANHU3", &[glove, skin, gloves, skins]) => (glove, skin, gloves, skins),
            _ => return None,
        };
        // Check the selection before narrowing to u8 or shifting by it.
        for (choice, owned, count, starter) in [
            (r[2], r[1], KNIVES.len(), 7),
            (glove, gloves, GLOVES.len(), 1),
            (skin, skins, SKINS.len(), 1),
        ] {
            if choice >= count as u32
                || owned & starter != starter
                || owned.checked_shr(count as u32).unwrap_or(0) != 0
                || owned & (1 << choice) == 0
            {
                return None;
            }
        }
        if r[5] > 1 || r[6] > 1 {
            return None;
        }
        let a = Self {
            knives: r[1],
            blade: r[2] as u8,
            glove: glove as u8,
            skin: skin as u8,
            gloves,
            skins,
            selected: [r[3] as usize, r[4] as usize],
            enabled: [r[5] > 0, r[6] > 0],
            plan: r[7..10].try_into().ok()?,
            stock: r[10..13].try_into().ok()?,
            packs: r[13..15].try_into().ok()?,
            guns: r[15..].try_into().ok()?,
        };
        if a.selected
            .iter()
            .enumerate()
            .any(|(i, &id)| id >= GUNS.len() || slot(id) != i)
            || a.plan.iter().zip(CAPS).any(|(&n, max)| n > max)
        {
            return None;
        }
        Some((r[0], a))
    }
}

#[cfg(test)]
mod tests;
