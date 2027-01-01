//! Cosmetic choices belong to the local player profile, never to a particular round.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Look([u8; 12]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Part {
    Hair,
    Pigment,
    Ornament,
    Expression,
    Skin,
    Face,
    Top,
    Fabric,
    Trousers,
    Eyewear,
    Bag,
    Shoes,
}

use Part::*;
pub(crate) const PARTS: [Part; 12] = [
    Hair, Pigment, Ornament, Expression, Skin, Face, Top, Fabric, Trousers, Eyewear, Bag, Shoes,
];
// Fixed capacities, not live menu lengths. Changes to the wire format require a new slot.
const V1: [i32; 12] = [8, 8, 5, 6, 5, 4, 4, 8, 5, 3, 4, 5];
const SHOES: [u32; 5] = [0xdedbd0, 0x31323c, 0x6a8fa8, 0xae4a43, 0x427464];

const HAIR: [u32; 8] = [
    0x2b252b, 0x56352c, 0x90573b, 0xb79161, 0x753949, 0x353e60, 0x78648e, 0xb0acaa,
];
const SKIN: [u32; 5] = [0xe0aa86, 0xf4c9b0, 0xc78b68, 0xa66d50, 0x714839];
const FABRIC: [u32; 8] = [
    0xb45334, 0x2d496c, 0x4e8175, 0xe2d6bd, 0x92506e, 0x393a46, 0x739cc3, 0xc89545,
];
const PANTS: [u32; 5] = [0x2c3e50, 0x51769a, 0x323139, 0xb09774, 0x556254];

impl Part {
    pub fn label(self) -> &'static str {
        [
            "发型", "发色", "发饰", "神态", "肤色", "脸型", "上装", "衣色", "长裤", "眼镜", "背包",
            "球鞋",
        ][self as usize]
    }
    pub fn options(self) -> &'static [&'static str] {
        match self {
            Hair => &[
                "侧分短发",
                "蓬松碎发",
                "中分短发",
                "齐肩短发",
                "高马尾",
                "丸子头",
                "双辫",
            ],
            Pigment => &[
                "墨黑",
                "栗棕",
                "红茶",
                "蜂蜜金",
                "莓红",
                "靛蓝",
                "雾紫",
                "银灰",
            ],
            Ornament => &["无", "双发夹", "蝴蝶结", "雏菊", "运动发带"],
            Expression => &["自然", "浅笑", "专注", "惊讶", "眯眼笑", "俏皮"],
            Skin => &["暖杏", "象牙", "小麦", "古铜", "深棕"],
            Face => &["自然", "圆润", "清秀", "方正"],
            Shoes => &["云白", "黑曜", "浅蓝", "枫红", "青松"],
            Top => &["棒球夹克", "连帽衫", "短袖 T 恤", "学院针织衫"],
            Fabric => &[
                "砖红", "藏蓝", "松绿", "燕麦", "豆沙", "炭灰", "晴蓝", "姜黄",
            ],
            Trousers => &["深蓝", "牛仔蓝", "墨黑", "卡其", "橄榄绿"],
            Eyewear => &["无", "黑框", "金丝圆框"],
            Bag => &["海军蓝", "焦糖棕", "森林绿", "无"],
        }
    }
    pub fn palette(self) -> &'static [u32] {
        match self {
            Pigment => &HAIR,
            Skin => &SKIN,
            Fabric => &FABRIC,
            Trousers => &PANTS,
            Shoes => &SHOES,
            _ => &[],
        }
    }
}

impl Look {
    pub fn get(self, p: Part) -> usize {
        self.0[p as usize] as usize
    }
    pub fn pick(&mut self, p: Part, i: usize) {
        self.0[p as usize] = (i % p.options().len()) as u8;
    }
    pub fn cycle(&mut self, p: Part, forward: bool) {
        self.pick(
            p,
            self.get(p) + if forward { 1 } else { p.options().len() - 1 },
        );
    }
    pub fn skin(self) -> u32 {
        SKIN[self.get(Skin)]
    }
    pub fn hair(self) -> u32 {
        HAIR[self.get(Pigment)]
    }
    pub fn shirt(self) -> u32 {
        FABRIC[self.get(Fabric)]
    }
    pub fn sleeve(self) -> u32 {
        if self.get(Top) == 0 {
            0xede2c9
        } else {
            self.shirt()
        }
    }
    pub fn pants(self) -> u32 {
        PANTS[self.get(Trousers)]
    }
    pub fn bag(self) -> Option<u32> {
        [0x163955, 0x925834, 0x31524a].get(self.get(Bag)).copied()
    }

    // Fixed v1 slots, independent of translated labels. Bit 30 distinguishes a
    // deliberate all-default save from missing or inaccessible browser storage.
    fn encode(self) -> i32 {
        let code = self
            .0
            .into_iter()
            .zip(V1)
            .rev()
            .fold(0, |v, (x, capacity)| v * capacity + i32::from(x));
        (1 << 30) | code
    }
    fn decode(value: i32) -> Option<Self> {
        if value < (1 << 30) {
            return None;
        }
        let mut code = value - (1 << 30);
        let look = Self(V1.map(|base| {
            let choice = code % base;
            code /= base;
            choice as u8
        }));
        if code != 0 {
            return None;
        }
        PARTS
            .iter()
            .all(|&p| look.get(p) < p.options().len())
            .then_some(look)
    }
    pub fn load() -> Option<Self> {
        #[cfg(target_arch = "wasm32")]
        let value = nanhu_look(-1);
        #[cfg(not(target_arch = "wasm32"))]
        let value = std::fs::read_to_string(crate::persistence::data_path("look-v1.txt")?)
            .ok()?
            .trim()
            .parse()
            .ok()?;
        Self::decode(value)
    }
    pub fn save(self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            nanhu_look(self.encode()) == 1
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(path) = crate::persistence::data_path("look-v1.txt") else {
                return false;
            };
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::create_dir_all(path.parent().unwrap())
                .and_then(|_| std::fs::write(&tmp, self.encode().to_string()))
                .and_then(|_| std::fs::rename(tmp, path))
                .is_ok()
        }
    }
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    safe fn nanhu_look(value: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_options_survive_all_slots_and_reject_corrupt_data() {
        let mut a = Look::default();
        for p in PARTS {
            let n = p.options().len();
            assert!(
                n <= V1[p as usize] as usize && (p.palette().is_empty() || p.palette().len() == n)
            );
            a.cycle(p, false);
            assert_eq!(a.get(p), n - 1);
            for i in 0..n {
                a.cycle(p, true);
                assert_eq!(a.get(p), i);
                assert_eq!(Look::decode(a.encode()), Some(a));
            }
        }
        for bad in [-1, 0, 1, 1 << 30 | 7, i32::MAX] {
            assert_eq!(Look::decode(bad), None)
        }
    }
    #[test]
    fn preview_edits_are_isolated_and_equipped_look_survives_restarts() {
        let mut g = crate::Game::default();
        let mut draft = g.look;
        draft.pick(Hair, 5);
        draft.pick(Top, 2);
        assert_ne!(draft, g.look);
        g.look = draft;
        for trial in [true, false] {
            g.reset_round(trial);
            assert_eq!(draft, g.look);
        }
    }
}
