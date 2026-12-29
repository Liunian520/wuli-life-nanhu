//! Order is part of the save format. Append new designs, never reorder IDs.
//! Main material, secondary, accent and lining are shared by the models
//! and their inventory swatches. 0 always means the original equipment.
#[derive(Clone, Copy)]
pub(crate) struct Finish {
    pub line: &'static str,
    pub name: &'static str,
    pub price: u32,
    pub colors: [u32; 4],
}
const fn finish(line: &'static str, name: &'static str, price: u32, colors: [u32; 4]) -> Finish {
    Finish {
        line,
        name,
        price,
        colors,
    }
}
pub(crate) const GLOVES: [Finish; 12] = [
    finish("护垫", "夜航", 0, [0x243449, 0x394d60, 0x54dbbf, 0x101a26]),
    finish(
        "护垫",
        "流沙",
        450,
        [0xba8456, 0x795139, 0xffdd92, 0x342a2b],
    ),
    finish(
        "护垫",
        "炭火",
        550,
        [0x402932, 0xbf293e, 0xff7557, 0x170f1f],
    ),
    finish(
        "竞速",
        "橙光",
        800,
        [0xf66328, 0xffefce, 0xffd74b, 0x211d29],
    ),
    finish(
        "竞速",
        "红线",
        850,
        [0xcf1736, 0xffeee0, 0xff9b71, 0x281629],
    ),
    finish(
        "竞速",
        "冰川",
        900,
        [0x338ada, 0xccefff, 0x5ff7fe, 0x101e47],
    ),
    finish(
        "装甲",
        "黑曜",
        1450,
        [0x2b2830, 0x99703d, 0xffd069, 0x111321],
    ),
    finish(
        "装甲",
        "青瓷",
        1250,
        [0xc6ede2, 0x20867e, 0xfad68a, 0x123647],
    ),
    finish(
        "装甲",
        "星蚀",
        1350,
        [0x513794, 0x9871dd, 0xe9b7ff, 0x151333],
    ),
    finish(
        "街头",
        "霓虹",
        1050,
        [0x9232af, 0xff4280, 0x64edff, 0x281744],
    ),
    finish(
        "街头",
        "薄荷",
        1050,
        [0x1ec19f, 0x144360, 0xc9ff76, 0x132035],
    ),
    finish(
        "街头",
        "落日",
        1150,
        [0xf45453, 0x833989, 0xffbe45, 0x291f41],
    ),
];
pub(crate) const SKINS: [Finish; 12] = [
    finish("基础", "原厂", 0, [0x749db4, 0x294c6d, 0xc7ecf9, 0x142135]),
    finish(
        "极光",
        "紫霞",
        750,
        [0x6d33e8, 0xff4994, 0xffcef2, 0x251547],
    ),
    finish(
        "极光",
        "潮汐",
        750,
        [0x1469dc, 0x1ae6a7, 0xcafff7, 0x102648],
    ),
    finish(
        "极光",
        "晚霞",
        800,
        [0xfa405c, 0xffb429, 0xfff0b3, 0x4f1a38],
    ),
    finish(
        "竞速",
        "橙焰",
        900,
        [0xff621d, 0xfbf4e8, 0xffdc52, 0x171d2d],
    ),
    finish(
        "竞速",
        "疾风",
        950,
        [0xe22d3b, 0xfff6ef, 0xffcaab, 0x241628],
    ),
    finish(
        "竞速",
        "冰锋",
        900,
        [0x157dc6, 0xc5f5ff, 0x47f7ff, 0x152350],
    ),
    finish(
        "鎏金",
        "曜金",
        1600,
        [0x292636, 0xe1a33c, 0xffeb94, 0x100e1c],
    ),
    finish(
        "鎏金",
        "青玉",
        1500,
        [0x19887e, 0xc9f2dc, 0xffdf7f, 0x0c3343],
    ),
    finish(
        "鎏金",
        "朱砂",
        1500,
        [0xab163c, 0xee4d35, 0xffdc88, 0x330f1e],
    ),
    finish(
        "星轨",
        "长夜",
        1850,
        [0x492494, 0xb555ff, 0xffdfec, 0x170f3c],
    ),
    finish(
        "星轨",
        "深海",
        1850,
        [0x15377b, 0x259be8, 0x8afffa, 0x091632],
    ),
];
