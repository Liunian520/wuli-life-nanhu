//! Three longer sprint layouts on the same campus. Each shares the road
//! geometry of its parent where the two routes coincide, never its times.
use super::*;

const NORTH: f32 = 0.;
const SOUTH: f32 = PI;
const WEST: f32 = -PI * 0.5;
const EAST: f32 = PI * 0.5;
const fn gate(name: &'static str, x: f32, z: f32, heading: f32) -> Gate {
    Gate {
        name,
        at: v(x, z),
        heading,
        half: 4.,
    }
}
const fn v(x: f32, z: f32) -> Vec2 {
    Vec2::new(x, z)
}

// Reuse the academic arc and the island bend from the short courses.
// The two southern approaches follow campus::roads::southern_arc, radius
// 84 m. Mid-chord error below 0.11 m with 32 equal sections.
const fn join<const N: usize>(parts: &[(&[Vec2], bool)]) -> [Vec2; N] {
    let mut out = [Vec2::ZERO; N];
    let (mut k, mut n) = (0, 0);
    while k < parts.len() {
        let (path, reverse) = parts[k];
        let mut j = 0;
        while j < path.len() {
            out[n] = path[if reverse { path.len() - 1 - j } else { j }];
            j += 1;
            n += 1;
        }
        k += 1;
    }
    assert!(n == N);
    out
}
const SOUTH_LOOP: [Vec2; 40] = [
    v(-86., 106.),
    // Lateral transitions leave the full width between the two rails.
    v(-86., 175.),
    v(-84.5, 195.),
    v(-87.5, 226.),
    v(-86., 246.),
    v(-86.000, 412.000),
    v(-85.596, 420.233),
    v(-84.386, 428.388),
    v(-82.383, 436.384),
    v(-79.606, 444.145),
    v(-76.081, 451.597),
    v(-71.843, 458.668),
    v(-66.933, 465.289),
    v(-61.397, 471.397),
    v(-55.289, 476.933),
    v(-48.668, 481.843),
    v(-41.597, 486.081),
    v(-34.145, 489.606),
    v(-26.384, 492.383),
    v(-18.388, 494.386),
    v(-10.233, 495.596),
    v(-2.000, 496.000),
    v(6.233, 495.596),
    v(14.388, 494.386),
    v(22.384, 492.383),
    v(30.145, 489.606),
    v(37.597, 486.081),
    v(44.668, 481.843),
    v(51.289, 476.933),
    v(57.397, 471.397),
    v(62.933, 465.289),
    v(67.843, 458.668),
    v(72.081, 451.597),
    v(75.606, 444.145),
    v(78.383, 436.384),
    v(80.386, 428.388),
    v(81.596, 420.233),
    v(82.000, 412.000),
    v(82., 96.),
    v(84., 78.),
];
const MAIN: &[Vec2] = &[v(84., 50.), v(84., -217.)];
const A: [Vec2; 46] = join(&[
    (MAIN, false),
    (
        &[v(-80., -217.), v(-80., 78.), v(-81., 87.), v(-86., 97.)],
        false,
    ),
    (&SOUTH_LOOP, false),
]);
const B: [Vec2; 91] = join(&[
    (MAIN, false),
    // Do not follow the reverse academic bend all the way to its
    // original corner. Ease the 103 degree turn into the west straight.
    (C_PTS.split_at(2).1, true),
    (
        &[
            v(-82.9, -230.),
            v(-82., -224.),
            v(-83., -220.),
            v(-86., -218.),
            v(-91., -217.),
        ],
        false,
    ),
    (B_PTS.split_at(11).1, false),
    (&[v(-99., 87.), v(-92., 88.), v(-87., 93.)], false),
    (&SOUTH_LOOP, false),
]);
const C: [Vec2; 40] = join(&[
    (&[v(-80., -155.)], false),
    (C_PTS.split_at(1).1, false),
    (
        &[
            v(84., -217.),
            v(84., -96.),
            v(82., -72.),
            v(86., -42.),
            v(84., -18.),
            v(84., 87.),
            v(-80., 87.),
            v(-80., 18.),
            v(-82., -7.),
            v(-78., -42.),
            v(-80., -66.),
        ],
        false,
    ),
]);
static A_G: [Gate; 9] = [
    gate("起点 · 东环", 84., 40., NORTH),
    gate("北弯入口", 84., -152., NORTH),
    gate("北环", 0., -217., WEST),
    gate("西环", -80., -86., SOUTH),
    gate("南段入口", -86., 135., SOUTH),
    gate("大弯入口", -86., 348., SOUTH),
    gate("南弧顶点", -2., 496., EAST),
    gate("出弯加速", 82., 360., NORTH),
    gate("冲刺", 82., 162., NORTH),
];
static B_G: [Gate; 12] = [
    gate("起点 · 东环", 84., 40., NORTH),
    gate("北段入口", 84., -151., NORTH),
    gate("主楼北弯", 1., -364., WEST),
    gate("西折弯", -145., -217., WEST),
    gate("环岛出口", -250., -146., SOUTH),
    gate("西南弯", -250., 9., SOUTH),
    gate("校园大道", -168., 87., EAST),
    gate("南段入口", -86., 143., SOUTH),
    gate("大弯入口", -86., 345., SOUTH),
    gate("南弧顶点", -2., 496., EAST),
    gate("出弯加速", 82., 368., NORTH),
    gate("冲刺", 82., 155., NORTH),
];
static C_G: [Gate; 8] = [
    gate("起点 · 西环", -80., -165., NORTH),
    gate("上坡", -86., -266., NORTH),
    gate("主楼北弯", 1., -364., EAST),
    gate("下坡", 84., -165., SOUTH),
    gate("东段出口", 84., 24., SOUTH),
    gate("校园大道", 38., 87., WEST),
    gate("西南弯", -42., 87., WEST),
    gate("回头冲刺", -80., -98., NORTH),
];
pub(super) static LONG: [Track; 3] = [
    Track {
        key: "南湖大环",
        name: "南湖大环",
        blurb: "南弧高速长弯  /  错位路障  /  独立排名",
        grid: MAIN[0],
        heading: NORTH,
        half: 4.5,
        pts: &A,
        gates: &A_G,
        cones: &[
            v(87., -42.),
            v(81., -101.),
            v(-83., -24.),
            v(-77., 26.),
            v(-87.5, 195.),
            v(-84.5, 226.),
            v(79., 183.),
            v(85., 221.),
        ],
        barriers: &[
            v(82.2, -12.),
            v(85.8, -75.),
            v(-81.8, -7.),
            v(-90., 220.),
            v(80.2, 310.),
            v(83.8, 243.),
        ],
        crossings: &[
            (v(38., -217.), Vec2::Y, 4.),
            (v(-86., 278.), Vec2::X, 4.),
            (v(82., 123.), Vec2::X, 4.),
        ],
    },
    Track {
        key: "南北双环",
        name: "南北双环",
        blurb: "反跑主楼  /  西侧环岛  /  南弧耐力  /  独立排名",
        grid: MAIN[0],
        heading: NORTH,
        half: 4.,
        pts: &B,
        gates: &B_G,
        cones: &[
            v(81., -100.),
            v(87., -36.),
            v(89., -264.),
            v(-247., -46.),
            v(-253., 12.),
            v(-125., 84.),
            v(-87.5, 195.),
            v(-84.5, 226.),
            v(85., 263.),
            v(79., 195.),
        ],
        barriers: &[
            v(85.7, -70.),
            v(-248.3, -97.),
            v(-251.7, -36.),
            v(-84.2, 279.),
            v(83.7, 323.),
            v(80.3, 243.),
            v(83.7, 186.),
        ],
        crossings: &[
            (v(84., -13.), Vec2::X, 3.8),
            (v(-250., 34.), Vec2::X, 3.8),
            (v(-86., 312.), Vec2::X, 3.8),
            (v(82., 120.), Vec2::X, 3.8),
        ],
    },
    Track {
        key: "学府折返",
        name: "学府折返",
        blurb: "绕主楼下坡  /  连续变线  /  南段直角弯  /  独立排名",
        grid: C[0],
        heading: NORTH,
        half: 4.2,
        pts: &C,
        gates: &C_G,
        cones: &[
            v(-89., -256.),
            v(85., -72.),
            v(83., -42.),
            v(81., 43.),
            v(-5., 84.),
            v(-79., -7.),
            v(-81., -42.),
        ],
        barriers: &[v(85.6, -117.), v(82.4, -4.), v(13., 88.7), v(-81.7, -70.)],
        crossings: &[
            (v(84., -198.), Vec2::X, 4.),
            (v(-19., 87.), Vec2::Y, 4.),
            (v(-80., 43.), Vec2::X, 4.),
        ],
    },
];
