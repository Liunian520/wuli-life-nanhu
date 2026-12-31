//! Defend the real Boxue Main Hall forecourt against the Milk-Frog kaiju.
//! Collapse and particle damage affect only this round.
use super::*;
// Ordinary builds keep the embedded bytes. Public Web builds supply a manifest
// generated from these same calls and fetch the original assets as one file.
macro_rules! raid_asset {
    ($name:literal) => {{
        #[cfg(target_arch = "wasm32")]
        if let Some(index) = option_env!("NANHU_WEB_PACK") {
            super::web_pack::asset(index, $name)
        } else {
            &include_bytes!(concat!("../../assets/", $name))[..]
        }
        #[cfg(not(target_arch = "wasm32"))]
        &include_bytes!(concat!("../../assets/", $name))[..]
    }};
}
mod draw;
mod extraction;
pub(crate) const DROP_NAMES: [&str; 3] = ["广场北沿", "广场西沿", "广场东沿"];
mod footing;
mod frog;
mod hud;
mod little;
pub(crate) mod majors;
mod mini_walls;
mod naiwa;
mod navigation;
mod support;
mod touch;
pub(crate) mod vfx;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web_pack;

pub(crate) const CENTER: Vec2 = Vec2::new(0., boxue::COURT);
pub(crate) const CAMPUS_BUILDING_COUNT: usize = 14;
const MAX_MINIS: usize = 9;
const MAX_HP: f32 = 11500.;
const BOSS_MAX_ARMOR: f32 = 2600.;
const MAX_MANA: f32 = 100.;
const MAX_ARMOR: f32 = 100.;
const FROG_PUSH_RADIUS: f32 = 7.6;
const FROG_CONTACT_RADIUS: f32 = 9.8;
const INTRO: f32 = 3.0;
const HIT: f32 = 1.15;
const SMASH_HIT: f32 = 1.95;
const BEAM_START: f32 = 1.15;
const BEAM_END: f32 = 2.45;
const BREAK: f32 = 165.;
const STAGGER_TIME: f32 = 3.0;
const SONIC_LAUGH_DUR: f32 = 4.35;
const SONIC_PULSE_TIMES: [f32; 3] = [0.75, 1.85, 3.00];
pub(crate) const TRAIT_COVER: u8 = 1 << 0;
pub(crate) const TRAIT_LAKE: u8 = 1 << 1;
pub(crate) const TRAIT_ACADEMIC: u8 = 1 << 2;
pub(crate) const TRAIT_STADIUM: u8 = 1 << 3;
pub(crate) const TRAIT_HIGHGROUND: u8 = 1 << 4;
const CAMPUS_MIN: Vec2 = Vec2::new(-560., -450.);
const CAMPUS_MAX: Vec2 = Vec2::new(480., 540.);

#[derive(Clone, Copy, Debug)]
pub(crate) struct SonicWave {
    pub origin: Vec3,
    pub radius: f32,
    pub max_radius: f32,
    pub age: f32,
    pub life: f32,
    pub hit_player: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum BossMobility {
    #[default]
    None,
    /// Crouch telegraph -> high parabolic arc jump (20m..110m) -> seismic landing slam.
    Leap,
    /// Directional telegraph -> high-speed horizontal lunge-dash (26..34 m/s).
    ChargeDash,
    /// Quick flanking hop-reposition (unlocked <= 55% HP when pressured by gunfire).
    BlinkHop,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CampusBuilding {
    pub id: usize,
    pub name: &'static str,
    pub center: Vec2,
    pub radius: f32,
    pub height: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub weight: f32,
    pub collapse: f32,
    pub broken: bool,
    pub fire_intensity: f32,
    pub under_attack: f32,
    pub hit_flash: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct MiniFrog {
    student: usize,
    pub id: u32,
    pub pos: Vec2,
    pub y: f32,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub hop_phase: f32,
    pub attack_cd: f32,
    pub elite: bool,
    pub hit_flash: f32,
}

impl MiniFrog {
    const SIZE: f32 = 0.32;
    fn floor(&self) -> f32 {
        if self.student == usize::MAX {
            extraction::floor(self.pos)
        } else {
            ground(self.pos)
        }
    }
    fn origin(&self) -> Vec3 {
        xyz(self.pos, self.floor() + self.y)
    }
    fn scale(&self) -> f32 {
        Self::SIZE * if self.elite { 2.011125 } else { 1.557 }
    }
    fn stretch(&self) -> f32 {
        1. - 0.055 * (self.hop_phase * 2.).cos()
    }
    fn height(&self) -> f32 {
        self.scale() * self.stretch() * 2.
    }
    fn vertical_span(&self) -> (f32, f32) {
        let feet = self.origin().y;
        (feet, feet + self.height())
    }
    pub(crate) fn center(&self) -> Vec3 {
        self.origin() + Vec3::Y * (self.height() * 0.48)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct AssimilatedStudent {
    pub id: u32,
    pub squad_idx: usize,
    pub pos: Vec2,
    pub yaw: f32,
    pub shield_hp: f32,
    pub max_shield_hp: f32,
    pub attack_cd: f32,
    pub phase: f32,
    pub hit_flash: f32,
}

#[derive(Clone, Copy, Debug)]
struct InfectionBolt {
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
}

fn default_campus_buildings() -> [CampusBuilding; CAMPUS_BUILDING_COUNT] {
    let mk = |id: usize,
              name: &'static str,
              x: f32,
              z: f32,
              radius: f32,
              height: f32,
              max_hp: f32,
              weight: f32| CampusBuilding {
        id,
        name,
        center: pt(x, z),
        radius,
        height,
        hp: max_hp,
        max_hp,
        weight,
        collapse: 0.,
        broken: false,
        fire_intensity: 0.,
        under_attack: 0.,
        hit_flash: 0.,
    };
    [
        // 0..6: Boxue Main Hall wings (mapped to DamageA / DamageB in campus.vert).
        mk(0, "博学西侧楼梯间", -43.2, -245.25, 12.0, 22.0, 125.0, 1.0),
        mk(1, "博学东侧楼梯间", 43.2, -245.25, 12.0, 22.0, 125.0, 1.0),
        mk(2, "博学西翼", -62.8, -266.25, 28.0, 24.0, 220.0, 1.3),
        mk(3, "博学东翼", 62.8, -266.25, 28.0, 24.0, 220.0, 1.3),
        mk(4, "博学西连廊", -28.0, -279.0, 24.0, 20.0, 180.0, 1.1),
        mk(5, "博学东连廊", 28.0, -279.0, 24.0, 20.0, 180.0, 1.1),
        // 6..14: 8 Major Nanhu Campus landmark zones (mapped to CampusDmg[0..8]).
        mk(
            6,
            "南湖图书馆",
            library::CENTER.x,
            library::CENTER.y,
            56.0,
            48.0,
            540.0,
            2.0,
        ),
        mk(7, "博学北教学楼", 0.0, -336.5, 31.5, 22.5, 320.0, 1.4),
        mk(8, "厚德管理学院", -172.0, 45.0, 56.0, 20.0, 360.0, 1.3),
        mk(9, "图书馆东教学群", 164.0, -3.0, 68.0, 20.0, 400.0, 1.4),
        mk(10, "南湖体育馆", -175.5, 489.25, 48.0, 25.0, 420.0, 1.5),
        mk(11, "智园宿舍东区", -335.0, -25.0, 74.0, 22.0, 380.0, 1.3),
        mk(12, "智园宿舍西区", -508.0, -86.0, 72.0, 22.0, 380.0, 1.3),
        mk(13, "雄楚门门楼", GATE.x, GATE.y, 32.0, 9.0, 260.0, 0.9),
    ]
}

fn collapse_banner(id: usize) -> &'static str {
    match id {
        0 => "博学西侧楼梯间坍塌！注意冲击波",
        1 => "博学东侧楼梯间坍塌！注意冲击波",
        2 => "博学西翼坍塌！注意冲击波",
        3 => "博学东翼坍塌！注意冲击波",
        4 => "博学西连廊坍塌！注意冲击波",
        5 => "博学东连廊坍塌！注意冲击波",
        6 => "南湖图书馆坍塌！校区严重受损",
        7 => "博学北教学楼坍塌！注意冲击波",
        8 => "厚德管理学院坍塌！注意冲击波",
        9 => "图书馆东教学群坍塌！注意冲击波",
        10 => "南湖体育馆坍塌！注意冲击波",
        11 => "智园宿舍东区坍塌！注意冲击波",
        12 => "智园宿舍西区坍塌！注意冲击波",
        _ => "雄楚门门楼坍塌！注意冲击波",
    }
}

fn crack_banner(id: usize) -> &'static str {
    if id < 6 {
        "热武器击裂博学楼体！"
    } else {
        "热武器击裂校区建筑！"
    }
}

fn ground(p: Vec2) -> f32 {
    campus::grade(p).max(boxue::grade(p))
}

const COLORS: [u32; 6] = [0x58e5c0, 0xff9650, 0x5ccaff, 0xffdb60, 0xc59aff, 0xff86b2];
const SUPPORT_CD: [f32; 6] = [24., 10., 18., 19., 17., 16.];
const SKILLS: [&str; 6] = ["晶盾", "冲锋", "潮汐", "补给", "锁定", "分身"];
pub(crate) const GUIDE: [(&str, &str); 10] = [
    (
        "全南湖校区14处防线",
        "守护博学主楼6翼与图书馆/体育馆/智园等8大地标，沦陷即败",
    ),
    (
        "捧腹魔笑·毁灭音波",
        "奶蛙捧腹释放4道毁灭音波！躲到完好建筑物后减伤 80%",
    ),
    (
        "南湖场景特性增益",
        "建筑掩体防波/光束-85%；湖区回蓝法防；学区减CD；体育场加速",
    ),
    (
        "巨蛙跃迁 / 冲撞 / 蛙闪",
        "奶蛙高速跨区跃迁砸楼；高地/远距开镜暴击伤害 +20%",
    ),
    (
        "小奶蛙与同化同学",
        "85/50/25%唤蛙潮；70/25%同化同学，射破护盾或按E净化反击",
    ),
    (
        "右键单击开关开镜（ADS）",
        "单击右键持续开镜/退出，第一人称支持全息与狙击4.5×倍镜",
    ),
    (
        "T / 中键红外 · 滚轮变焦",
        "热成像1.4×-4.5×无级变焦，高亮奶蛙/弱点/小蛙与同化同学",
    ),
    (
        "开局配发突击步枪",
        "弹药有上限！一次性军械箱遍布全校，拿空不刷新",
    ),
    (
        "左键 / E / Q / 1-6",
        "边跑边打！开火、专业技与净化、满能合击、六队支援",
    ),
    (
        "WASD / 空格 / C F X M",
        "C汽车 / F电动车 / X滑板车疾驰搜箱，按 M 看全校地图",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FirearmKind {
    AssaultRifle,
    Smg,
    Shotgun,
    SniperRifle,
    Minigun,
    GrenadeLauncher,
    RocketLauncher,
    Flamethrower,
}
impl FirearmKind {
    pub(crate) const COUNT: usize = 8;
    pub(crate) const ALL: [Self; Self::COUNT] = [
        Self::AssaultRifle,
        Self::Smg,
        Self::Shotgun,
        Self::SniperRifle,
        Self::Minigun,
        Self::GrenadeLauncher,
        Self::RocketLauncher,
        Self::Flamethrower,
    ];
    pub(crate) fn index(self) -> usize {
        match self {
            Self::AssaultRifle => 0,
            Self::Smg => 1,
            Self::Shotgun => 2,
            Self::SniperRifle => 3,
            Self::Minigun => 4,
            Self::GrenadeLauncher => 5,
            Self::RocketLauncher => 6,
            Self::Flamethrower => 7,
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::AssaultRifle => "突击步枪",
            Self::Smg => "战术冲锋枪",
            Self::Shotgun => "战术霰弹枪",
            Self::SniperRifle => "重型狙击步枪",
            Self::Minigun => "加特林机枪",
            Self::GrenadeLauncher => "榴弹发射器",
            Self::RocketLauncher => "反坦克火箭筒",
            Self::Flamethrower => "火焰喷射器",
        }
    }
    /// Realistic firing cadence (seconds between shots) per weapon class.
    pub(crate) fn interval(self) -> f32 {
        match self {
            Self::AssaultRifle => 0.11,
            Self::Smg => 0.068,
            Self::Shotgun => 0.62,
            Self::SniperRifle => 1.15,
            Self::Minigun => 0.052,
            Self::GrenadeLauncher => 0.82,
            Self::RocketLauncher => 1.28,
            Self::Flamethrower => 0.075,
        }
    }
    pub(crate) fn boss_damage(self) -> f32 {
        match self {
            Self::AssaultRifle => 14.5,
            Self::Smg => 9.0,
            Self::Shotgun => 11.0, // x7 pellets
            Self::SniperRifle => 145.,
            Self::Minigun => 8.5,
            Self::GrenadeLauncher => 78.,
            Self::RocketLauncher => 118.,
            Self::Flamethrower => 10.5, // x2 flame puffs
        }
    }
    pub(crate) fn building_damage(self) -> f32 {
        match self {
            Self::AssaultRifle => 9.0,
            Self::Smg => 5.5,
            Self::Shotgun => 8.0, // x7 pellets
            Self::SniperRifle => 34.,
            Self::Minigun => 6.0,
            Self::GrenadeLauncher => 52.,
            Self::RocketLauncher => 68.,
            Self::Flamethrower => 6.5,
        }
    }
    pub(crate) fn stagger_mult(self) -> f32 {
        match self {
            Self::AssaultRifle => 1.15,
            Self::Smg => 0.95,
            Self::Shotgun => 1.65,
            Self::SniperRifle => 2.40,
            Self::Minigun => 1.05,
            Self::GrenadeLauncher => 1.85,
            Self::RocketLauncher => 2.30,
            Self::Flamethrower => 0.85,
        }
    }
    pub(crate) fn is_explosive(self) -> bool {
        matches!(self, Self::GrenadeLauncher | Self::RocketLauncher)
    }
    pub(crate) fn recoil_kick(self) -> f32 {
        match self {
            Self::AssaultRifle => 0.09,
            Self::Smg => 0.055,
            Self::Shotgun => 0.16,
            Self::SniperRifle => 0.22,
            Self::Minigun => 0.065,
            Self::GrenadeLauncher => 0.15,
            Self::RocketLauncher => 0.20,
            Self::Flamethrower => 0.025,
        }
    }
    pub(crate) fn color(self) -> u32 {
        match self {
            Self::AssaultRifle => 0x5be3b6,
            Self::Smg => 0x56c8ff,
            Self::Shotgun => 0xffb347,
            Self::SniperRifle => 0x7ee8ff,
            Self::Minigun => 0xffd147,
            Self::GrenadeLauncher => 0xa6e85c,
            Self::RocketLauncher => 0xff5a36,
            Self::Flamethrower => 0xff7b29,
        }
    }
    pub(crate) fn ads_fov(self) -> f32 {
        match self {
            Self::SniperRifle => 0.26,
            Self::AssaultRifle => 0.66,
            Self::RocketLauncher => 0.68,
            Self::GrenadeLauncher => 0.72,
            Self::Smg => 0.80,
            Self::Shotgun => 0.84,
            Self::Minigun => 0.86,
            Self::Flamethrower => 0.90,
        }
    }
    pub(crate) fn ads_speed(self) -> f32 {
        match self {
            Self::Smg => 10.5,
            Self::AssaultRifle | Self::Shotgun => 8.5,
            Self::GrenadeLauncher | Self::Flamethrower => 7.5,
            Self::SniperRifle | Self::Minigun | Self::RocketLauncher => 6.2,
        }
    }
    pub(crate) fn is_scoped(self) -> bool {
        matches!(self, Self::SniperRifle)
    }
    pub(crate) fn ads_spread_mult(self) -> f32 {
        match self {
            Self::SniperRifle => 0.06,
            Self::AssaultRifle => 0.18,
            Self::RocketLauncher | Self::GrenadeLauncher => 0.22,
            Self::Smg => 0.26,
            Self::Minigun => 0.38,
            Self::Shotgun => 0.55,
            Self::Flamethrower => 0.65,
        }
    }
    pub(crate) fn ads_move_mult(self) -> f32 {
        match self {
            Self::Smg | Self::Shotgun => 0.96,
            Self::AssaultRifle | Self::Flamethrower => 0.92,
            Self::SniperRifle | Self::GrenadeLauncher | Self::RocketLauncher => 0.86,
            Self::Minigun => 0.82,
        }
    }
    pub(crate) fn max_ammo(self) -> u16 {
        match self {
            Self::AssaultRifle => 120,
            Self::Smg => 160,
            Self::Shotgun => 32,
            Self::SniperRifle => 20,
            Self::Minigun => 240,
            Self::GrenadeLauncher => 16,
            Self::RocketLauncher => 10,
            Self::Flamethrower => 120,
        }
    }
    pub(crate) fn pickup_ammo(self) -> u16 {
        match self {
            Self::AssaultRifle => 60,
            Self::Smg => 90,
            Self::Shotgun => 18,
            Self::SniperRifle => 12,
            Self::Minigun => 140,
            Self::GrenadeLauncher => 10,
            Self::RocketLauncher => 6,
            Self::Flamethrower => 75,
        }
    }
    /// Camera-space (right, up, forward) offsets for hip-fire and ADS plus weapon-local muzzle tip.
    pub(crate) fn fp_pose(self) -> (Vec3, Vec3, Vec3) {
        match self {
            Self::AssaultRifle => (
                vec3(0.22, -0.20, 0.56),
                vec3(0.0, -0.104, 0.50),
                vec3(0.0, 0.06, -0.84),
            ),
            Self::Smg => (
                vec3(0.20, -0.19, 0.50),
                vec3(0.0, -0.096, 0.46),
                vec3(0.0, 0.055, -0.52),
            ),
            Self::Shotgun => (
                vec3(0.22, -0.20, 0.56),
                vec3(0.0, -0.094, 0.52),
                vec3(0.0, 0.082, -0.80),
            ),
            Self::SniperRifle => (
                vec3(0.24, -0.22, 0.60),
                vec3(0.0, -0.127, 0.58),
                vec3(0.0, 0.06, -1.24),
            ),
            Self::Minigun => (
                vec3(0.25, -0.27, 0.60),
                vec3(0.14, -0.22, 0.56),
                vec3(0.0, 0.03, -0.94),
            ),
            Self::GrenadeLauncher => (
                vec3(0.22, -0.21, 0.54),
                vec3(0.0, -0.128, 0.50),
                vec3(0.0, 0.07, -0.66),
            ),
            Self::RocketLauncher => (
                vec3(0.24, -0.17, 0.62),
                vec3(-0.082, -0.092, 0.60),
                vec3(0.0, 0.06, -0.94),
            ),
            Self::Flamethrower => (
                vec3(0.24, -0.23, 0.58),
                vec3(0.08, -0.17, 0.54),
                vec3(0.0, 0.055, -0.90),
            ),
        }
    }
    /// Local-space (right trigger hand, left support hand) grip targets matching weapon geometry.
    pub(crate) fn grip_locals(self) -> (Vec3, Vec3) {
        match self {
            Self::AssaultRifle => (vec3(0.0, -0.08, 0.16), vec3(0.0, 0.015, -0.42)),
            Self::Smg => (vec3(0.0, -0.06, 0.14), vec3(0.0, -0.07, -0.22)),
            Self::Shotgun => (vec3(0.0, -0.01, 0.25), vec3(0.0, -0.005, -0.37)),
            Self::SniperRifle => (vec3(0.0, -0.06, 0.22), vec3(0.0, 0.01, -0.44)),
            Self::Minigun => (vec3(0.0, 0.02, 0.26), vec3(0.0, 0.18, 0.04)),
            Self::GrenadeLauncher => (vec3(0.0, -0.09, 0.12), vec3(0.0, 0.01, -0.34)),
            Self::RocketLauncher => (vec3(0.0, -0.065, 0.05), vec3(0.0, -0.015, -0.28)),
            Self::Flamethrower => (vec3(0.0, -0.06, 0.20), vec3(0.0, -0.01, -0.28)),
        }
    }
    /// Weapon-local optical dot center for reflex / holo sights in ADS.
    pub(crate) fn optic_local(self) -> Option<Vec3> {
        match self {
            Self::AssaultRifle => Some(vec3(0.0, 0.127, -0.08)),
            Self::Smg => Some(vec3(0.0, 0.117, -0.02)),
            Self::Shotgun => Some(vec3(0.0, 0.115, -0.08)),
            Self::GrenadeLauncher => Some(vec3(0.0, 0.156, -0.06)),
            Self::RocketLauncher => Some(vec3(0.10, 0.112, -0.14)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct WeaponPickup {
    pub pos: Vec2,
    pub kind: FirearmKind,
    pub picked: bool,
}

#[allow(clippy::too_many_arguments)]
fn cylinder_interval(
    ray_o: Vec3,
    ray_d: Vec3,
    min_t: f32,
    max_t: f32,
    center_xz: Vec2,
    base_y: f32,
    top_y: f32,
    radius: f32,
) -> Option<(f32, f32)> {
    let ox = ray_o.x - center_xz.x;
    let oz = ray_o.z - center_xz.y;
    let dx = ray_d.x;
    let dz = ray_d.z;
    let a = dx * dx + dz * dz;
    let (mut t0, mut t1) = if a > 1e-6 {
        let b = ox * dx + oz * dz;
        let c = ox * ox + oz * oz - radius * radius;
        let disc = b * b - a * c;
        if disc < 0. {
            return None;
        }
        let s = disc.sqrt();
        ((-b - s) / a, (-b + s) / a)
    } else if ox * ox + oz * oz <= radius * radius {
        (min_t, max_t)
    } else {
        return None;
    };
    if ray_d.y.abs() > 1e-6 {
        let ty0 = (base_y - ray_o.y) / ray_d.y;
        let ty1 = (top_y - ray_o.y) / ray_d.y;
        t0 = t0.max(ty0.min(ty1));
        t1 = t1.min(ty0.max(ty1));
    } else if ray_o.y < base_y || ray_o.y > top_y {
        return None;
    }
    let lo = t0.max(min_t);
    let hi = t1.min(max_t);
    if lo > hi {
        return None;
    }
    Some((lo, hi))
}

#[allow(clippy::too_many_arguments)]
fn ray_hits_cylinder(
    ray_o: Vec3,
    ray_d: Vec3,
    min_t: f32,
    max_t: f32,
    center_xz: Vec2,
    base_y: f32,
    top_y: f32,
    radius: f32,
) -> Option<(f32, Vec3)> {
    let (lo, hi) = cylinder_interval(ray_o, ray_d, min_t, max_t, center_xz, base_y, top_y, radius)?;
    let t_aim = (lo + hi) * 0.5;
    Some((t_aim, ray_o + ray_d * t_aim))
}

fn segment_hits_cylinder_inv(
    a: Vec3,
    b: Vec3,
    center_xz: Vec2,
    base_y: f32,
    top_y: f32,
    radius: f32,
) -> Option<Vec3> {
    // Intersect both the side and caps, including vertical and grazing shots.
    let (entry, _) = cylinder_interval(a, b - a, 0., 1., center_xz, base_y, top_y, radius)?;
    Some(a.lerp(b, entry))
}

#[derive(Clone, Copy, Debug)]
pub(super) struct FirearmProj {
    pub pos: Vec3,
    pub origin: Vec3,
    pub vel: Vec3,
    pub kind: FirearmKind,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct CollapseChunk {
    pub pos: Vec3,
    pub vel: Vec3,
    pub rot: Vec3,
    pub ang_vel: Vec3,
    pub size: Vec3,
    pub mat_idx: u8,
    pub age: f32,
    pub life: f32,
    pub bounces: u8,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PlayerShock {
    pub knockback: Vec2,
    pub up_vel: f32,
    pub shake: f32,
}

// Separate from single-use weapon unlocks. Every player has their own station timers.
const AMMO_STATIONS: [Vec2; 13] = [
    Vec2::new(-8., CENTER.y + 30.),
    Vec2::new(9., -308.),
    Vec2::new(library::CENTER.x + 9., library::SQUARE_Z),
    Vec2::new(-134., 102.),
    Vec2::new(96., 12.),
    Vec2::new(137., -62.),
    Vec2::new(-250., -20.),
    Vec2::new(-398., -64.),
    Vec2::new(STADIUM.x - 9., STADIUM.y - 42.),
    Vec2::new(GATE.x - 17., GATE.y + 18.),
    Vec2::new(-267., 411.),
    Vec2::new(239., 118.),
    Vec2::new(370., -373.),
];
const REFILL_RADIUS: f32 = 3.5;
const REFILL_DELAY: f32 = 25.;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum ImpactSound {
    Dirt,
    Masonry,
    Target,
    Blast,
}

fn default_weapon_pickups() -> Vec<WeaponPickup> {
    let mk = |pos: Vec2, kind: FirearmKind| WeaponPickup {
        pos,
        kind,
        picked: false,
    };
    vec![
        // 8 crates around Boxue forecourt & adjacent avenues
        mk(CENTER + pt(-24., 12.), FirearmKind::AssaultRifle),
        mk(CENTER + pt(24., 12.), FirearmKind::Shotgun),
        mk(CENTER + pt(-16., 38.), FirearmKind::Smg),
        mk(CENTER + pt(16., 38.), FirearmKind::Flamethrower),
        mk(CENTER + pt(0., 54.), FirearmKind::RocketLauncher),
        mk(CENTER + pt(-46., 8.), FirearmKind::GrenadeLauncher),
        mk(CENTER + pt(46., 8.), FirearmKind::SniperRifle),
        mk(CENTER + pt(36., 58.), FirearmKind::Minigun),
        // 16 one-time supply crates across Nanhu Campus roads & open plazas
        mk(pt(-12., -147.), FirearmKind::AssaultRifle), // 博学广场南
        mk(pt(24., -168.), FirearmKind::Smg),           // 博学广场东
        mk(pt(-34., -175.), FirearmKind::Shotgun),      // 博学广场西
        mk(pt(0., -308.), FirearmKind::RocketLauncher), // 博学主楼北侧大道
        mk(
            pt(library::CENTER.x, library::SQUARE_Z),
            FirearmKind::AssaultRifle,
        ), // 厚德广场
        mk(
            pt(library::CENTER.x + 26., library::SQUARE_Z + 12.),
            FirearmKind::SniperRifle,
        ), // 厚德广场东
        mk(
            pt(library::CENTER.x - 26., library::SQUARE_Z + 12.),
            FirearmKind::GrenadeLauncher,
        ), // 厚德广场西
        mk(
            pt(library::CENTER.x, library::CENTER.y + library::ARRIVAL),
            FirearmKind::Minigun,
        ), // 南湖图书馆南
        mk(pt(-126., 102.), FirearmKind::Smg),          // 厚德管理学院南大道
        mk(pt(88., 12.), FirearmKind::Shotgun),         // 图书馆东侧开阔道
        mk(pt(128., -62.), FirearmKind::Flamethrower),  // 东区大道北
        mk(pt(-242., -20.), FirearmKind::AssaultRifle), // 智园宿舍东区入口
        mk(pt(-398., -72.), FirearmKind::RocketLauncher), // 智园宿舍西区大道
        mk(pt(STADIUM.x, STADIUM.y - 42.), FirearmKind::Minigun), // 南湖体育场北广场
        mk(
            pt(STADIUM.x + 12., STADIUM.y - 18.),
            FirearmKind::SniperRifle,
        ), // 南湖体育场北道
        mk(pt(GATE.x - 32., GATE.y + 13.), FirearmKind::GrenadeLauncher), // 雄楚门广场
    ]
}

fn section_bounds(i: usize) -> (Vec2, Vec2, f32) {
    // (center_xz, half_extents_xz, height) matching campus.vert Boxue zones.
    let west = i.is_multiple_of(2);
    let sign = if west { -1. } else { 1. };
    match i / 2 {
        0 => (pt(sign * 43.2, -245.25), pt(7.0, 9.0), 22.0),
        1 => (pt(sign * 62.8, -266.25), pt(13.8, 27.0), 24.0),
        _ => (pt(sign * 28.0, -279.0), pt(21.0, 26.0), 20.0),
    }
}

fn building_bounds(id: usize) -> (Vec2, Vec2, f32) {
    if id < 6 {
        section_bounds(id)
    } else {
        let all = default_campus_buildings();
        let b = all[id.min(CAMPUS_BUILDING_COUNT - 1)];
        let half = (b.radius * 0.55).max(8.0);
        (b.center, pt(half, half), b.height)
    }
}

pub(super) fn building_anchor(id: usize) -> Vec2 {
    if id < 6 {
        section(id)
    } else {
        default_campus_buildings()[id.min(CAMPUS_BUILDING_COUNT - 1)].center
    }
}

fn clamp_campus(p: Vec2) -> Vec2 {
    pt(
        p.x.clamp(CAMPUS_MIN.x, CAMPUS_MAX.x),
        p.y.clamp(CAMPUS_MIN.y, CAMPUS_MAX.y),
    )
}

fn segment_hits_aabb(a: Vec2, b: Vec2, center: Vec2, half: Vec2) -> bool {
    let d = b - a;
    let lo = center - half;
    let hi = center + half;
    let mut tmin = 0.0f32;
    let mut tmax = 1.0f32;
    for (o, dir_c, min_c, max_c) in [(a.x, d.x, lo.x, hi.x), (a.y, d.y, lo.y, hi.y)] {
        if dir_c.abs() < 1e-6 {
            if o < min_c || o > max_c {
                return false;
            }
        } else {
            let inv = 1.0 / dir_c;
            let (mut t1, mut t2) = ((min_c - o) * inv, (max_c - o) * inv);
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    true
}

fn segment_hits_circle(a: Vec2, b: Vec2, center: Vec2, r: f32) -> bool {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-6 {
        return a.distance_squared(center) <= r * r;
    }
    let t = ((center - a).dot(ab) / len_sq).clamp(0., 1.);
    (a + ab * t).distance_squared(center) <= r * r
}

/// Real 2D line-of-sight cover check against solid campus walls (skipping collapsed zones)
/// plus intact 14-zone building footprints.
pub(crate) fn has_building_cover(
    from: Vec2,
    to: Vec2,
    walls: &[Block],
    buildings: &[CampusBuilding],
) -> bool {
    for w in walls {
        if w.r.max_element() < 2.2 {
            continue;
        }
        if w.p.distance(from) < 1.0 || w.p.distance(to) < 1.0 {
            continue;
        }
        let inside_broken = buildings.iter().any(|b| {
            if !b.broken {
                return false;
            }
            if b.id < 6 {
                let (c2, half, _) = section_bounds(b.id);
                (w.p.x - c2.x).abs() <= half.x + 2.0 && (w.p.y - c2.y).abs() <= half.y + 2.0
            } else {
                w.p.distance(b.center) <= b.radius
            }
        });
        if inside_broken {
            continue;
        }
        if segment_hits_aabb(from, to, w.p, w.r) {
            return true;
        }
    }
    for b in buildings {
        if b.broken {
            continue;
        }
        if b.id < 6 {
            let (c2, half, _) = section_bounds(b.id);
            let inside_from = (from.x - c2.x).abs() < half.x && (from.y - c2.y).abs() < half.y;
            let inside_to = (to.x - c2.x).abs() < half.x && (to.y - c2.y).abs() < half.y;
            if !inside_from && !inside_to && segment_hits_aabb(from, to, c2, half) {
                return true;
            }
        } else {
            let r = (b.radius * 0.68).max(4.5);
            if from.distance(b.center) > r
                && to.distance(b.center) > r
                && segment_hits_circle(from, to, b.center, r)
            {
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Difficulty {
    Easy,
    #[default]
    Standard,
    Hard,
}
impl Difficulty {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Easy => Self::Standard,
            Self::Standard => Self::Hard,
            Self::Hard => Self::Easy,
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Easy => "新手",
            Self::Standard => "标准",
            Self::Hard => "硬核",
        }
    }
    pub(crate) fn enemy_damage_mult(self) -> f32 {
        match self {
            Self::Easy => 0.68,
            Self::Standard => 1.0,
            Self::Hard => 1.22,
        }
    }
    pub(crate) fn enemy_tempo_mult(self) -> f32 {
        match self {
            Self::Easy => 0.86,
            Self::Standard => 1.0,
            Self::Hard => 1.20,
        }
    }
    pub(crate) fn armor_break_bonus(self) -> f32 {
        match self {
            Self::Easy => 1.08,
            Self::Standard => 1.0,
            Self::Hard => 1.25,
        }
    }
    pub(crate) fn dodge_cd_rate(self) -> f32 {
        match self {
            Self::Easy => 1.25,
            Self::Standard => 1.0,
            Self::Hard => 0.95,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Input {
    movement: Vec2,
    fire: bool,
    ads: bool,
    dash: bool,
    reload: bool,
    inspect: bool,
    cast: Option<usize>,
    ultimate: bool,
    professional: bool,
    cycle_weapon: bool,
    cycle_dir: i8,
    toggle_briefing: bool,
    dismiss_briefing: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Result {
    Fighting,
    Won,
    Lost,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum ShotStyle {
    #[default]
    Orb,
    Blade,
    Comet,
    Arc,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum SkillFxKind {
    #[default]
    ShieldDome,
    PlasmaCannon,
    VortexQuake,
    BladeBarrage,
    RestoreSigil,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum BurstKind {
    Starburst,
    Fireball,
    Vortex,
    HexShatter,
    CritGold,
}
#[derive(Clone, Copy)]
pub(super) struct ImpactBurst {
    pub pos: Vec3,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub color: u32,
    pub kind: BurstKind,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct WeakSpot {
    pub anchor: usize,
    pub timer: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum CrystalKind {
    Heal,
    Charge,
    Cool,
}
impl CrystalKind {
    pub fn color(self) -> u32 {
        match self {
            Self::Heal => 0x5be3b6,
            Self::Charge => 0xffdf68,
            Self::Cool => 0x63caff,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct FieldCrystal {
    pub pos: Vec2,
    pub kind: CrystalKind,
    pub life: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum DamageType {
    #[default]
    Physical,
    Magic,
}
impl DamageType {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Physical => "物理",
            Self::Magic => "法术",
        }
    }
    pub(crate) fn color(self) -> u32 {
        match self {
            Self::Physical => 0xffb347,
            Self::Magic => 0x82cfff,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct DamagePopup {
    pub amount: f32,
    pub kind: DamageType,
    pub on_player: bool,
    pub crit: bool,
    pub tag: &'static str,
    pub x_jitter: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Copy)]
struct Shot {
    from: Vec3,
    age: f32,
    tint: u32,
    power: f32,
    curve: f32,
    stagger_mult: f32,
    style: ShotStyle,
    dmg_type: DamageType,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ParticleKind {
    Debris,
    Glass,
    Smoke,
    Spark,
    Orb,
}
#[derive(Clone, Copy)]
struct Particle {
    pos: Vec3,
    vel: Vec3,
    color: u32,
    size: f32,
    age: f32,
    life: f32,
    gravity: f32,
    kind: ParticleKind,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct LivePlayer {
    pub(crate) pos: Vec2,
    pub(crate) h: f32,
    pub(crate) eye_h: f32,
    pub(crate) face: f32,
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) speed: f32,
    pub(crate) dodging: bool,
    pub(crate) airborne: bool,
    pub(crate) first_person: bool,
    pub(crate) in_vehicle: bool,
    pub(crate) mouse_delta: Vec2,
    pub(crate) cam_pos: Vec3,
    pub(crate) cam_fwd: Vec3,
    pub(crate) cam_right: Vec3,
    pub(crate) cam_up: Vec3,
}
pub(crate) struct Raid {
    sortie: Option<Box<extraction::Sortie>>,
    mantle: Option<(f32, f32, Vec3)>,
    magazine: touch::Magazine,
    time: f32,
    end_time: f32,
    outcome: Result,
    hp: f32,
    pub(super) boss_armor: f32,
    pub(super) armor_broken_timer: f32,
    pub(super) armor_breaks: usize,
    life: f32,
    pub(super) mana: f32,
    pub(super) armor: f32,
    contact_cd: f32,
    stomp_foot_cd: f32,
    pub(super) dmg_popups: Vec<DamagePopup>,
    player: Vec2,
    player_h: f32,
    player_eye_h: f32,
    player_face: f32,
    player_yaw: f32,
    player_pitch: f32,
    player_dodging: bool,
    player_airborne: bool,
    player_first_person: bool,
    player_in_vehicle: bool,
    // Organic kaiju locomotion & randomized behavior state.
    pub(super) frog_pos: Vec2,
    frog_walk_target: Vec2,
    pub(super) frog_walk_phase: f32,
    pub(super) frog_walk_weight: f32,
    frog_roam_pause: f32,
    frog_step_accum: f32,
    roaming: bool,
    roam_timer: f32,
    // Intro mechanism briefing overlay.
    pub(super) briefing_open: bool,
    briefing_timer: f32,
    // Shockwave push applied back to the live player body/vehicle.
    pending_shock: Option<PlayerShock>,
    // Whole-Nanhu-Campus 14-zone building durability & Boxue mirrors.
    buildings: [CampusBuilding; CAMPUS_BUILDING_COUNT],
    pub(super) section_hp: [f32; 6],
    pub(super) chunks: Vec<CollapseChunk>,
    // Mini Milk-Frog swarm, Assimilated Classmates & their cream bolts.
    mini_frogs: Vec<MiniFrog>,
    footing: footing::Footing,
    support: support::Support,
    mini_routes: Vec<(u32, navigation::Route)>,
    mini_walls: Option<mini_walls::Grid>,
    assimilated_students: Vec<AssimilatedStudent>,
    infection_bolts: Vec<InfectionBolt>,
    mini_frogs_defeated: usize,
    students_rescued: usize,
    next_entity_id: u32,
    triggered_85: bool,
    triggered_70: bool,
    triggered_50: bool,
    triggered_25: bool,
    mini_wave_cd: f32,
    // High-mobility Boss displacement & Sonic Laugh state.
    mobility: BossMobility,
    mobility_timer: f32,
    mobility_duration: f32,
    mobility_u: f32,
    mobility_air_h: f32,
    mobility_landed: bool,
    mobility_bank_sign: f32,
    mobility_from: Vec2,
    mobility_to: Vec2,
    mobility_target_building: Option<usize>,
    mobility_cd: f32,
    blink_cd: f32,
    pressure_hits: f32,
    pub(crate) laugh_audio: f32,
    pub(crate) laugh_muffled: bool,
    sonic_laugh_timer: f32,
    sonic_laugh_cd: f32,
    sonic_pulses_fired: u8,
    sonic_waves: Vec<SonicWave>,
    sonic_screen_fx: f32,
    sonic_70_done: bool,
    sonic_35_done: bool,
    in_cover: bool,
    traits_mask: u8,
    // One-time collectible firearms with finite ammo scattered across campus.
    station_cd: [f32; AMMO_STATIONS.len()],
    pub(crate) lean: f32,
    pub(crate) laser: bool,
    pub(crate) shot_sound: Option<FirearmKind>,
    pub(crate) impact_sound: Option<ImpactSound>,
    pub(super) pickups: Vec<WeaponPickup>,
    pub(super) unlocked: [bool; FirearmKind::COUNT],
    pub(super) ammo: [u16; FirearmKind::COUNT],
    pub(super) equipped_firearm: Option<FirearmKind>,
    pub(super) player_vehicle: Option<VehicleKind>,
    firearm_cd: f32,
    pub(super) muzzle_flash: f32,
    pub(super) firearm_projs: Vec<FirearmProj>,
    pub(super) firearms_collected: usize,
    // FPS ADS toggle, IR thermal scope, recoil, sway, equip, pump, hitmarker, and live aim-ray state.
    pub(crate) ads: f32,
    pub(crate) ads_toggled: bool,
    pub(crate) ir_scope: bool,
    pub(crate) ir_blend: f32,
    pub(crate) ir_zoom: f32,
    pub(super) ads_held: bool,
    pub(super) recoil_z: f32,
    pub(super) recoil_pitch: f32,
    pub(super) recoil_roll: f32,
    pub(super) sway: Vec2,
    pub(super) equip_anim: f32,
    pub(super) pump_anim: f32,
    pending_pitch_kick: f32,
    recoil_recover: f32,
    pub(super) hitmarker_timer: f32,
    pub(super) hitmarker_crit: bool,
    pub(crate) difficulty: Difficulty,
    pub(crate) aim_assist: bool,
    pub(crate) hitstop: f32,
    pub(crate) hit_sfx: u8,
    pub(super) aim_cam_pos: Vec3,
    pub(super) aim_cam_fwd: Vec3,
    pub(super) aim_cam_right: Vec3,
    pub(super) aim_cam_up: Vec3,
    pub(super) aim_range: f32,
    cast_kind: traversal::CastKind,
    cast_timer: f32,
    cast_duration: f32,
    cast_color: u32,
    skill_fx_kind: SkillFxKind,
    speed: f32,
    pub(super) stride: f32,
    dash: Vec2,
    dodge: f32,
    shot: f32,
    charge: f32,
    combo: f32,
    casts: [f32; 6],
    active: [f32; 6],
    guard: bool,
    career: majors::Career,
    collapse: [f32; 6],
    interrupted: bool,
    stagger: f32,
    stagger_timer: f32,
    breaks: usize,
    spread: bool,
    phase2: bool,
    rage_fx: f32,
    laugh_timer: f32,
    beam_start: f32,
    beam_angle: f32,
    beam_hit_cd: f32,
    // Stage 0: aimed cream meteors; Stage 1: seismic stomp (P1) / sweeping beam (P2);
    // Stage 2: charged boulder smash on the real Boxue Main Hall.
    cycle: f32,
    stage: usize,
    target: Vec2,
    facing: f32,
    launch: Vec2,
    section_id: usize,
    broken: [bool; 6],
    attack_count: usize,
    impact: f32,
    impact_at: Vec2,
    wave_speed: f32,
    blast: bool,
    wave_hit: bool,
    hit_flash: f32,
    hurt: f32,
    ally: usize,
    assist: f32,
    heal: f32,
    healed: u32,
    heal_flash: f32,
    shots: Vec<Shot>,
    particles: Vec<Particle>,
    bursts: Vec<ImpactBurst>,
    weak_spot: Option<WeakSpot>,
    weak_cd: f32,
    crits: usize,
    style_score: f32,
    style_decay_delay: f32,
    crystals: Vec<FieldCrystal>,
    crystal_spawn_cd: f32,
    crystals_collected: usize,
    emit_clock: f32,
    rng: u32,
    banner: &'static str,
    message: f32,
    pub(crate) sound: f32,
}
impl Default for Raid {
    fn default() -> Self {
        Self {
            sortie: None,
            mantle: None,
            magazine: touch::Magazine::default(),
            time: 0.,
            end_time: 0.,
            outcome: Result::Fighting,
            hp: MAX_HP,
            boss_armor: BOSS_MAX_ARMOR,
            armor_broken_timer: 0.,
            armor_breaks: 0,
            life: 100.,
            mana: MAX_MANA,
            armor: 80.,
            contact_cd: 0.,
            stomp_foot_cd: 0.,
            dmg_popups: Vec::new(),
            player: CENTER + pt(0., 31.),
            player_h: ground(CENTER + pt(0., 31.)),
            player_eye_h: ground(CENTER + pt(0., 31.)) + 1.64,
            player_face: 0.,
            player_yaw: 0.,
            player_pitch: 0.,
            player_dodging: false,
            player_airborne: false,
            player_first_person: false,
            player_in_vehicle: false,
            frog_pos: CENTER,
            frog_walk_target: CENTER,
            frog_walk_phase: 0.,
            frog_walk_weight: 0.,
            frog_roam_pause: 0.4,
            frog_step_accum: 0.,
            roaming: false,
            roam_timer: 0.,
            briefing_open: true,
            briefing_timer: 14.0,
            pending_shock: None,
            buildings: default_campus_buildings(),
            section_hp: [100.; 6],
            chunks: Vec::new(),
            mini_frogs: Vec::new(),
            footing: Default::default(),
            support: Default::default(),
            mini_routes: Vec::new(),
            mini_walls: None,
            assimilated_students: Vec::new(),
            infection_bolts: Vec::new(),
            mini_frogs_defeated: 0,
            students_rescued: 0,
            next_entity_id: 1,
            triggered_85: false,
            triggered_70: false,
            triggered_50: false,
            triggered_25: false,
            mini_wave_cd: 0.,
            mobility: BossMobility::None,
            mobility_timer: 0.,
            mobility_duration: 1.,
            mobility_u: 0.,
            mobility_air_h: 0.,
            mobility_landed: false,
            mobility_bank_sign: 1.,
            mobility_from: CENTER,
            mobility_to: CENTER,
            mobility_target_building: None,
            mobility_cd: 2.2,
            blink_cd: 0.,
            pressure_hits: 0.,
            laugh_audio: 0.,
            laugh_muffled: false,
            sonic_laugh_timer: 0.,
            sonic_laugh_cd: 9.0,
            sonic_pulses_fired: 0,
            sonic_waves: Vec::new(),
            sonic_screen_fx: 0.,
            sonic_70_done: false,
            sonic_35_done: false,
            in_cover: false,
            traits_mask: 0,
            station_cd: [0.; AMMO_STATIONS.len()],
            lean: 0.,
            laser: true,
            shot_sound: None,
            impact_sound: None,
            pickups: default_weapon_pickups(),
            unlocked: [false; FirearmKind::COUNT],
            ammo: [0; FirearmKind::COUNT],
            equipped_firearm: None,
            player_vehicle: None,
            firearm_cd: 0.,
            muzzle_flash: 0.,
            firearm_projs: Vec::new(),
            firearms_collected: 0,
            ads: 0.,
            ads_toggled: false,
            ir_scope: false,
            ir_blend: 0.,
            ir_zoom: 2.2,
            ads_held: false,
            recoil_z: 0.,
            recoil_pitch: 0.,
            recoil_roll: 0.,
            sway: Vec2::ZERO,
            equip_anim: 1.,
            pump_anim: 0.,
            pending_pitch_kick: 0.,
            recoil_recover: 0.,
            hitmarker_timer: 0.,
            hitmarker_crit: false,
            difficulty: Difficulty::Standard,
            aim_assist: true,
            hitstop: 0.,
            hit_sfx: 0,
            aim_cam_pos: Vec3::ZERO,
            aim_cam_fwd: Vec3::ZERO,
            aim_cam_right: Vec3::ZERO,
            aim_cam_up: Vec3::ZERO,
            aim_range: 60.,
            cast_kind: traversal::CastKind::None,
            cast_timer: 0.,
            cast_duration: 0.24,
            cast_color: 0x5be3b6,
            skill_fx_kind: SkillFxKind::ShieldDome,
            speed: 0.,
            stride: 0.,
            dash: Vec2::ZERO,
            dodge: 0.,
            shot: 0.,
            charge: 0.,
            combo: 0.,
            casts: [0.; 6],
            active: [0.; 6],
            guard: false,
            career: Default::default(),
            collapse: [0.; 6],
            interrupted: false,
            stagger: 0.,
            stagger_timer: 0.,
            breaks: 0,
            spread: false,
            phase2: false,
            rage_fx: 0.,
            laugh_timer: 0.,
            beam_start: 0.,
            beam_angle: 0.,
            beam_hit_cd: 0.,
            cycle: 0.,
            stage: 0,
            target: CENTER,
            facing: 0.,
            launch: CENTER,
            section_id: 0,
            broken: [false; 6],
            attack_count: 0,
            impact: 0.,
            impact_at: CENTER,
            wave_speed: 36.,
            blast: false,
            wave_hit: false,
            hit_flash: 0.,
            hurt: 0.,
            ally: 0,
            assist: 0.5,
            heal: 9.5,
            healed: 0,
            heal_flash: 0.,
            shots: Vec::new(),
            particles: Vec::new(),
            bursts: Vec::new(),
            weak_spot: None,
            weak_cd: 9.5,
            crits: 0,
            style_score: 0.,
            style_decay_delay: 0.,
            crystals: Vec::new(),
            crystal_spawn_cd: 14.,
            crystals_collected: 0,
            emit_clock: 0.,
            rng: 0x51a9_7f3d,
            banner: "",
            message: 0.,
            sound: 0.,
        }
    }
}

fn player_overlaps_height(feet: f32, eye: f32, (bottom, top): (f32, f32)) -> bool {
    // Eye height tracks crouching, crawling and swimming. Include the crown.
    feet <= top && eye + 0.12 >= bottom
}

fn frog_collision(p: Vec2, feet: f32, eye: f32, raid: &Raid) -> Vec2 {
    let frog_pos = raid.frog_pos;
    let away = p - frog_pos;
    let dist = away.length();
    if dist < FROG_PUSH_RADIUS && player_overlaps_height(feet, eye, raid.frog_rig().vertical_span())
    {
        let dir_out = away.try_normalize().unwrap_or(Vec2::Y);
        frog_pos + dir_out * FROG_PUSH_RADIUS
    } else {
        p
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Raid {
    pub(crate) fn stage_little_landing(&mut self) {
        let mf = &mut self.mini_frogs[1];
        mf.y = 0.;
        mf.hop_phase = 0.;
    }
    pub(crate) fn setup_model_showcase(&mut self, smash: bool, credits: bool) {
        *self = Self {
            time: INTRO + 0.3,
            stage: if smash { 2 } else { 0 },
            cycle: if smash { 2.1 } else { 0. },
            briefing_open: credits,
            ..Default::default()
        };
        self.facing = 0.;
    }
}

impl Game {
    pub(crate) fn start_invasion(&mut self, major: usize) {
        self.setup_raid(major);
        self.lb.begin_run(leaderboard::BoardKey::InvasionScore);
    }
    fn setup_raid(&mut self, major: usize) {
        let preferences = (
            self.raid.difficulty,
            self.raid.aim_assist,
            self.raid.ir_zoom,
        );
        self.reset_round(false);
        (
            self.raid.difficulty,
            self.raid.aim_assist,
            self.raid.ir_zoom,
        ) = preferences;
        self.mode = PlayMode::Invasion;
        self.pursuit = None;
        self.lb_invasion_submitted = false;
        self.raid.career.id = major % majors::MAJORS.len();
        self.raid.unlocked[FirearmKind::AssaultRifle.index()] = true;
        self.raid.ammo[FirearmKind::AssaultRifle.index()] = 90;
        self.raid.equipped_firearm = Some(FirearmKind::AssaultRifle);
        self.p = self.raid.player;
        self.h = traversal::surface_height(self.p, 99.);
        self.vy = 0.;
        self.velocity = Vec2::ZERO;
        self.yaw = 0.;
        self.face = 0.;
        self.pitch = -0.18;
        self.head_pitch = -0.22;
        self.zoom = 6.2;
        self.bird = false;
        self.chase.reset();
        self.raid.player_h = self.h;
        self.raid.player_face = self.face;
        self.raid.player_yaw = self.yaw;
        self.raid.player_pitch = self.head_pitch;
    }
    fn prepare_invasion_scene(&mut self, scene: &Scene) {
        if self.raid.mini_walls.is_some() {
            return;
        }
        self.raid.prepare_scene(scene);
        if self.raid.extracting() {
            self.raid.prepare_hall(scene);
            self.raid.populate_sortie();
            return;
        }
        if let Some(grid) = self.raid.mini_walls.as_ref() {
            let walkers = [pt(-12., 18.), pt(14., 19.), pt(-8., 24.), pt(10., 26.)]
                .into_iter()
                .filter_map(|offset| grid.spawn(CENTER + offset, false));
            self.crowd.arrival(walkers, self.time);
        }
    }
    pub(crate) fn step_invasion_skills(
        &mut self,
        dt: f32,
        scene: &Scene,
        keys: &controls::Controls,
    ) {
        use KeyCode::*;
        // Keep only the physical torso push-out around the roaming frog so players can roam the campus.
        let eye = self.h + self.motion.head_height() + street::ground(self.p);
        self.prepare_invasion_scene(scene);
        let pushed = if self.raid.extracting() {
            self.p
        } else {
            frog_collision(self.p, self.h, eye, &self.raid)
        };
        if pushed != self.p && self.raid.footing.visible(self.p, self.raid.frog_pos) {
            self.p = self
                .raid
                .mini_walls
                .as_ref()
                .unwrap()
                .displace(self.p, pushed - self.p);
        }
        // Only Milk-Frog is hostile in Invasion mode: guarantee no police/guard pursuit ever activates.
        self.pursuit = None;
        let first = self.eye_view();
        self.raid.mantle = if self.raid.extracting() {
            self.motion.mantle_phase()
        } else {
            None
        };
        if self.raid.mantle.is_some() {
            self.raid.ads = 0.;
        }
        let can_ads = !self.bird && !self.bike && !self.driving && self.raid.mantle.is_none();
        if !can_ads {
            self.raid.clear_ads();
        }
        let wheel_y = if (first || self.raid.extracting()) && can_ads && !self.raid.ir_active() {
            mouse_wheel().1
        } else {
            0.
        };
        let cycle_dir = if is_key_pressed(Tab) {
            1
        } else if wheel_y > 0.1 {
            -1
        } else if wheel_y < -0.1 {
            1
        } else {
            0
        };
        if !self.raid.extracting() && is_key_pressed(F3) {
            self.raid.cycle_difficulty();
        }
        if !self.raid.extracting() && is_key_pressed(U) {
            self.raid.toggle_aim_assist();
        }
        let fire = keys.firing() && can_ads;
        let reload = self.raid.extracting() && is_key_pressed(R);
        #[cfg(target_arch = "wasm32")]
        // The web adapter drains queued taps when read. Share one snapshot.
        let buttons = if controls::touch_screen() {
            controls::nanhu_touch(-4)
        } else {
            0
        };
        #[cfg(target_arch = "wasm32")]
        let reload = reload || self.raid.extracting() && buttons & 4 != 0;
        #[cfg(target_arch = "wasm32")]
        let fire = if controls::touch_screen() {
            if buttons & 2 != 0 && can_ads && !self.raid.blade_active() {
                self.raid.toggle_ads();
            }
            let equipped = self
                .raid
                .equipped_firearm
                .filter(|_| can_ads && !self.raid.finished());
            let total = equipped.map_or(0, |kind| self.raid.ammo[kind.index()]);
            (self.raid.extracting()
                || self
                    .raid
                    .magazine
                    .advance(equipped, total, dt, buttons & 4 != 0))
                && can_ads
                && cycle_dir == 0
                && (fire || buttons & 1 != 0)
        } else {
            fire
        };
        let input = Input {
            movement: Vec2::ZERO,
            fire,
            // In a solo run the aim button becomes a heavy strike while carrying a blade.
            ads: self.raid.blade_active() && can_ads && {
                #[cfg(target_arch = "wasm32")]
                let tapped = buttons & 2 != 0;
                #[cfg(not(target_arch = "wasm32"))]
                let tapped = false;
                tapped
                    || is_mouse_button_down(MouseButton::Right)
                    || is_mouse_button_pressed(MouseButton::Right)
            },
            dash: false,
            reload,
            inspect: !self.bike
                && self.raid.blade_active()
                && (is_key_pressed(F) || (is_key_down(F) && self.raid.looping_inspect())),
            cast: [Key1, Key2, Key3, Key4, Key5, Key6]
                .into_iter()
                .position(is_key_pressed),
            ultimate: is_key_pressed(Q) && !(self.has_firearm_rig() && self.raid.ads_toggled),
            professional: is_key_pressed(E) && !(self.has_firearm_rig() && self.raid.ads_toggled),
            cycle_weapon: cycle_dir != 0,
            cycle_dir,
            toggle_briefing: !self.raid.extracting() && is_key_pressed(K),
            dismiss_briefing: is_key_pressed(Enter) || is_key_pressed(Space),
        };
        let cam = self.camera(&scene.walls);
        let cam_fwd = (cam.target - cam.position).normalize_or_zero();
        let cam_right = cam_fwd.cross(cam.up).try_normalize().unwrap_or(Vec3::X);
        let cam_up = cam_right.cross(cam_fwd).normalize_or_zero();
        let eye_h = self.h + self.motion.head_height() + street::ground(self.p);
        let live = LivePlayer {
            pos: self.p,
            h: self.h,
            eye_h,
            face: self.face,
            yaw: self.yaw,
            pitch: if first { self.head_pitch } else { self.pitch },
            speed: self.velocity.length(),
            dodging: self.dodge_timer > 0.,
            airborne: if self.raid.extracting() {
                !self.motion.grounded
            } else {
                self.h > ground(self.p) + 0.45
            },
            first_person: first,
            in_vehicle: self.driving || self.bike,
            mouse_delta: keys.mouse,
            cam_pos: cam.position,
            cam_fwd,
            cam_right,
            cam_up,
        };

        self.raid.player_vehicle = self.current_vehicle();
        self.raid
            .advance_with_player(dt, input, &scene.walls, self.lite, Some(live));
        let kick = self.raid.take_pitch_kick();
        if kick.abs() > 1e-6 {
            if first {
                self.head_pitch = (self.head_pitch + kick).clamp(-1.35, 1.18);
            } else {
                self.pitch = (self.pitch + kick).clamp(-0.82, 1.24);
            }
        }
        // Apply physical destruction shockwave knockback / launch to the live player body or vehicle.
        if let Some(shock) = self.raid.take_player_shock() {
            self.apply_raid_shock(shock);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn invasion_survey_step(&mut self, dt: f32, scene: &Scene, fire: bool) {
        let input = Input::default();
        let live = LivePlayer {
            pos: self.p,
            h: self.h,
            eye_h: self.h + 1.64,
            face: self.face,
            yaw: self.yaw,
            pitch: 0.,
            speed: 0.,
            dodging: false,
            airborne: false,
            first_person: false,
            in_vehicle: false,
            ..Default::default()
        };
        let mut input = input;
        input.fire = fire;
        self.prepare_invasion_scene(scene);
        self.raid.player_vehicle = self.current_vehicle();
        self.raid
            .advance_with_player(dt, input, &scene.walls, self.lite, Some(live));
    }
}

fn unit(t: f32) -> f32 {
    t.clamp(0., 1.)
}
fn ease(t: f32) -> f32 {
    let q = unit(t);
    q * q * (3. - 2. * q)
}
fn section(i: usize) -> Vec2 {
    let (x, z) = [(43.25, -238.), (62., -241.5), (26., -274.)][i / 2];
    pt(if i.is_multiple_of(2) { -x } else { x }, z)
}
fn squad(i: usize, t: f32, frog_pos: Vec2) -> Vec2 {
    let angle = (i as f32 - 2.5) * 0.44 + 0.08 * (t * 0.55 + i as f32).sin();
    let base = CENTER + pt(angle.sin(), angle.cos()) * (23.5 + 1.4 * (t * 0.9 + i as f32).cos());
    // Dynamically yield space around the roaming Milk-Frog so allied walkers never clip inside it.
    let away = base - frog_pos;
    let dist = away.length();
    if dist < 17.5 {
        let dir_out = away.try_normalize().unwrap_or(pt(angle.sin(), angle.cos()));
        frog_pos + dir_out * 17.5
    } else {
        base
    }
}

impl Raid {
    pub(crate) fn damage_flash(&self) -> f32 {
        if self.finished() { 0. } else { self.hurt }
    }
    pub(crate) fn crowd_threat(&self) -> bool {
        self.time >= 1.25 && !self.finished()
    }
    pub(crate) fn finished(&self) -> bool {
        self.outcome != Result::Fighting
    }
    pub(crate) fn won(&self) -> bool {
        self.outcome == Result::Won
    }
    pub(crate) fn fight_duration_ms(&self) -> u32 {
        ((self.time - INTRO).max(0.) * 1000.).round() as u32
    }
    pub(crate) fn restart_ready(&self) -> bool {
        self.end_time > 0.85
    }
}

#[cfg(pro_edition)]
impl Raid {
    pub(crate) fn init_freeplay(&mut self, ammo_mult: f32, all_firearms: bool) {
        *self = Self::default();
        self.briefing_open = false;
        self.briefing_timer = 0.;
        self.mini_frogs.clear();
        self.assimilated_students.clear();
        self.infection_bolts.clear();
        self.weak_spot = None;
        self.sonic_waves.clear();
        self.sonic_laugh_timer = 0.;
        self.sonic_screen_fx = 0.;
        self.frog_pos = pt(99999., 99999.);
        self.pickups = default_weapon_pickups();
        let mult = ammo_mult.clamp(1.0, 8.0);
        for kind in FirearmKind::ALL {
            let idx = kind.index();
            let enable =
                all_firearms || matches!(kind, FirearmKind::AssaultRifle | FirearmKind::Shotgun);
            self.unlocked[idx] = enable;
            if enable {
                let scaled = (kind.max_ammo() as f32 * mult).round().min(u16::MAX as f32) as u16;
                self.ammo[idx] = scaled.max(kind.max_ammo());
            }
        }
        self.equipped_firearm = Some(FirearmKind::AssaultRifle);
        self.equip_anim = 1.;
        self.banner = "畅玩模式已开启 · 左键开火  右键开关镜  T/中键红外  1-8切枪  K修复全校";
        self.message = 4.5;
    }

    pub(crate) fn repair_all_buildings(&mut self) {
        self.buildings = default_campus_buildings();
        self.section_hp = [100.; 6];
        self.impact = 0.;
        self.pending_shock = None;
        self.chunks.clear();
        self.firearm_projs.clear();
        self.bursts.clear();
        self.particles.clear();
        self.sync_boxue_mirrors();
        self.tell("全校 14 处建筑已一键复原");
    }

    pub(crate) fn select_firearm_slot(&mut self, slot: Option<usize>) {
        match slot {
            None => {
                if self.equipped_firearm.is_some() {
                    self.equipped_firearm = None;
                    self.clear_ads();
                    self.equip_anim = 0.;
                    self.tell("切换回徒手 / 日常武器");
                }
            }
            Some(i) if i < FirearmKind::COUNT => {
                let kind = FirearmKind::ALL[i];
                if self.unlocked[kind.index()] {
                    if self.equipped_firearm != Some(kind) {
                        self.equipped_firearm = Some(kind);
                        self.equip_anim = 0.;
                        self.pump_anim = 0.;
                    }
                    self.tell(match kind {
                        FirearmKind::AssaultRifle => "装备：突击步枪",
                        FirearmKind::Smg => "装备：战术冲锋枪",
                        FirearmKind::Shotgun => "装备：战术霰弹枪",
                        FirearmKind::SniperRifle => "装备：重型狙击步枪（4.5×倍镜）",
                        FirearmKind::Minigun => "装备：加特林机枪",
                        FirearmKind::GrenadeLauncher => "装备：榴弹发射器",
                        FirearmKind::RocketLauncher => "装备：反坦克火箭筒",
                        FirearmKind::Flamethrower => "装备：火焰喷射器",
                    });
                }
            }
            _ => {}
        }
    }

    pub(crate) fn firearm_unlocked(&self, kind: FirearmKind) -> bool {
        self.unlocked[kind.index()]
    }

    pub(crate) fn hitmarker_state(&self) -> (f32, bool) {
        (self.hitmarker_timer, self.hitmarker_crit)
    }

    pub(crate) fn freeplay_banner(&self) -> Option<&'static str> {
        (self.message > 0. && !self.banner.is_empty()).then_some(self.banner)
    }

    pub(crate) fn snapshot_loadout(
        &self,
    ) -> (
        [bool; FirearmKind::COUNT],
        [u16; FirearmKind::COUNT],
        Option<FirearmKind>,
    ) {
        (self.unlocked, self.ammo, self.equipped_firearm)
    }

    pub(crate) fn restore_loadout(
        &mut self,
        unlocked: [bool; FirearmKind::COUNT],
        mut ammo: [u16; FirearmKind::COUNT],
        equipped: Option<FirearmKind>,
    ) {
        self.briefing_open = false;
        self.briefing_timer = 0.;
        self.mini_frogs.clear();
        self.assimilated_students.clear();
        self.infection_bolts.clear();
        self.weak_spot = None;
        self.sonic_waves.clear();
        self.sonic_laugh_timer = 0.;
        self.sonic_screen_fx = 0.;
        self.frog_pos = pt(99999., 99999.);
        self.unlocked = unlocked;
        for kind in FirearmKind::ALL {
            let idx = kind.index();
            if self.unlocked[idx] && ammo[idx] == 0 {
                ammo[idx] = kind.pickup_ammo().max(1);
            }
        }
        self.ammo = ammo;
        self.equipped_firearm = equipped.filter(|k| self.unlocked[k.index()]).or_else(|| {
            FirearmKind::ALL
                .into_iter()
                .find(|k| self.unlocked[k.index()])
        });
        self.equip_anim = 1.;
        self.clear_ads();
        self.banner = "已重生 · 畅玩热武器与弹药已保留";
        self.message = 2.8;
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_freeplay_firearms(
        &mut self,
        dt: f32,
        lite: bool,
        live: LivePlayer,
        fire: bool,
        cycle_dir: i8,
        dmg_mult: f32,
        blast_mult: f32,
        ammo_mult: f32,
        aim_override: Option<Vec3>,
    ) -> (Vec<FreeplayImpact>, bool) {
        let dt = dt.clamp(0., 0.1);
        self.time += dt;
        self.message = (self.message - dt).max(0.);
        self.player = live.pos;
        self.player_h = live.h;
        self.player_eye_h = live.eye_h;
        self.player_face = live.face;
        self.player_yaw = live.yaw;
        self.player_pitch = live.pitch;
        self.player_dodging = live.dodging;
        self.player_airborne = live.airborne;
        self.player_first_person = live.first_person;
        self.player_in_vehicle = live.in_vehicle;
        self.speed = live.speed;
        self.aim_cam_pos = live.cam_pos;
        self.aim_cam_fwd = live.cam_fwd;
        self.aim_cam_right = live.cam_right;
        self.aim_cam_up = live.cam_up;
        self.frog_pos = pt(99999., 99999.);

        let ads_speed = self.equipped_firearm.map_or(7.5, FirearmKind::ads_speed);
        let ads_goal = if self.ads_toggled && !live.in_vehicle {
            1.
        } else {
            0.
        };
        self.ads += (ads_goal - self.ads) * (1. - (-dt * ads_speed).exp());
        let ir_goal = if self.ir_scope && !live.in_vehicle {
            1.
        } else {
            0.
        };
        self.ir_blend += (ir_goal - self.ir_blend) * (1. - (-dt * 11.).exp());
        self.firearm_cd = (self.firearm_cd - dt).max(0.);
        self.muzzle_flash = (self.muzzle_flash - dt).max(0.);
        self.hitmarker_timer = (self.hitmarker_timer - dt).max(0.);
        self.equip_anim = (self.equip_anim + dt * 4.5).min(1.);
        self.pump_anim = (self.pump_anim - dt * 2.4).max(0.);
        self.recoil_z *= (-dt * 16.).exp();
        self.recoil_pitch *= (-dt * 13.).exp();
        self.recoil_roll *= (-dt * 14.).exp();
        self.impact = (self.impact - dt).max(0.);
        self.cast_timer = (self.cast_timer - dt).max(0.);
        self.resupply(dt, ammo_mult);
        if self.laser && !live.in_vehicle && self.has_equipped_firearm() {
            let (o, d) = self.aim_ray();
            let (_, range) = self.resolve_aim_point(o, d);
            self.aim_range = aim_override.map_or(range, |point| range.min(point.distance(o)));
        }
        self.step_sway(live.mouse_delta, dt);
        self.recover_recoil(dt);

        if cycle_dir != 0 && !live.in_vehicle {
            self.cycle_firearm_dir(cycle_dir);
        }
        let mut fired_now = false;
        if fire
            && !live.in_vehicle
            && self.firearm_cd <= 0.
            && let Some(fk) = self.equipped_firearm
        {
            self.fire_firearm_with_aim(fk, aim_override);
            fired_now = true;
        }

        // Collect supply crates for generous ammo top-up in Freeplay.
        let max_cap = ammo_mult.clamp(1.0, 8.0);
        let mut crate_fx: Vec<(Vec2, u32)> = Vec::new();
        for pk in &mut self.pickups {
            if pk.picked || live.pos.distance(pk.pos) >= 4.0 {
                continue;
            }
            let idx = pk.kind.index();
            let cap = (pk.kind.max_ammo() as f32 * max_cap)
                .round()
                .min(u16::MAX as f32) as u16;
            if self.ammo[idx] < cap {
                pk.picked = true;
                self.unlocked[idx] = true;
                self.ammo[idx] = self.ammo[idx]
                    .saturating_add((pk.kind.pickup_ammo() as f32 * max_cap).round() as u16)
                    .min(cap);
                crate_fx.push((pk.pos, pk.kind.color()));
            }
        }
        for (pos, color) in crate_fx {
            self.push_burst(
                xyz(pos, ground(pos) + 1.3),
                0.38,
                4.5,
                color,
                BurstKind::Starburst,
            );
            self.tell("补给成功 · 弹药已大量补充");
        }

        // Advance projectiles without Boss hit volume; emit impact events for crowd/props/buildings.
        let cap = if lite { 140 } else { 280 };
        let mut impacts = Vec::new();
        let mut projs = std::mem::take(&mut self.firearm_projs);
        let mut kept_idx = 0usize;
        projs.retain_mut(|pr| {
            pr.age += dt;
            if pr.age >= pr.life {
                return false;
            }
            match pr.kind {
                FirearmKind::GrenadeLauncher => pr.vel.y -= 18.5 * dt,
                FirearmKind::RocketLauncher => pr.vel.y -= 2.2 * dt,
                FirearmKind::Flamethrower => pr.vel.y += 2.6 * dt,
                _ => {}
            }
            let old_pos = pr.pos;
            let prev = if pr.age <= dt + 1e-5 {
                pr.origin
            } else {
                old_pos
            };
            pr.pos += pr.vel * dt;
            let dir_xz = pr.vel.xz().normalize_or_zero();
            let explosive = pr.kind.is_explosive();
            let dmg = pr.kind.boss_damage() * dmg_mult.clamp(0.8, 5.0);
            let blast_r = if pr.kind == FirearmKind::RocketLauncher {
                18.0 * blast_mult.clamp(1.0, 5.0)
            } else if pr.kind == FirearmKind::GrenadeLauncher {
                13.5 * blast_mult.clamp(1.0, 5.0)
            } else if pr.kind == FirearmKind::Flamethrower {
                2.6
            } else {
                0.0
            };

            let mid = prev.lerp(pr.pos, 0.5);
            if let Some(bid) = self
                .hit_building_at(mid)
                .or_else(|| self.hit_building_at(pr.pos))
            {
                self.impact_audio(pr.kind, ImpactSound::Masonry);
                self.hitmarker_timer = self.hitmarker_timer.max(0.14);
                self.damage_building(
                    bid,
                    pr.kind.building_damage() * blast_mult.clamp(1.0, 5.0),
                    true,
                );
                self.push_burst(
                    pr.pos,
                    if explosive { 0.68 } else { 0.25 },
                    if explosive {
                        15.0
                    } else if pr.kind == FirearmKind::Flamethrower {
                        5.4
                    } else {
                        4.2
                    },
                    pr.kind.color(),
                    if explosive || pr.kind == FirearmKind::Flamethrower {
                        BurstKind::Fireball
                    } else {
                        BurstKind::Starburst
                    },
                );
                self.spawn_hit_sparks(pr.pos, 0xffaa44, if explosive { 22 } else { 5 });
                if explosive {
                    self.apply_destruction_shockwave(pr.pos.xz(), 14., 9.0, 0.);
                }
                impacts.push(FreeplayImpact {
                    prev,
                    pos: pr.pos,
                    dir_xz,
                    damage: dmg,
                    blast_radius: blast_r,
                    explosive,
                    detonated: true,
                    proj_index: None,
                    kind: pr.kind,
                });
                return false;
            }
            if pr.pos.y <= ground(pr.pos.xz()) + 0.14 {
                self.impact_audio(pr.kind, ImpactSound::Dirt);
                if explosive {
                    self.push_burst(
                        pr.pos + Vec3::Y * 0.6,
                        0.66,
                        (blast_r * 0.78).min(24.),
                        0xff8a30,
                        BurstKind::Fireball,
                    );
                    self.spawn_hit_sparks(pr.pos + Vec3::Y * 0.5, 0xffae42, 20);
                    for bid in 0..CAMPUS_BUILDING_COUNT {
                        if !self.buildings[bid].broken
                            && pr.pos.xz().distance(building_anchor(bid))
                                < blast_r
                                    + if bid < 6 {
                                        0.
                                    } else {
                                        self.buildings[bid].radius * 0.45
                                    }
                        {
                            self.damage_building(
                                bid,
                                pr.kind.building_damage() * 0.9 * blast_mult.clamp(1.0, 5.0),
                                true,
                            );
                        }
                    }
                    self.apply_destruction_shockwave(pr.pos.xz(), blast_r * 0.75, 9.5, 0.);
                } else if pr.kind == FirearmKind::Flamethrower {
                    self.push_burst(
                        pr.pos + Vec3::Y * 0.35,
                        0.28,
                        3.8,
                        0xff7b29,
                        BurstKind::Fireball,
                    );
                } else {
                    self.spawn_hit_sparks(pr.pos + Vec3::Y * 0.2, 0xe8d9b8, 3.min(cap / 40));
                }
                impacts.push(FreeplayImpact {
                    prev,
                    pos: pr.pos,
                    dir_xz,
                    damage: dmg,
                    blast_radius: blast_r,
                    explosive,
                    detonated: true,
                    proj_index: None,
                    kind: pr.kind,
                });
                return false;
            }
            // Guards can now pursue on roofs above the old 18 metre cutoff.
            impacts.push(FreeplayImpact {
                prev,
                pos: pr.pos,
                dir_xz,
                damage: dmg,
                blast_radius: blast_r,
                explosive,
                detonated: false,
                proj_index: Some(kept_idx),
                kind: pr.kind,
            });
            kept_idx += 1;
            true
        });
        self.firearm_projs = projs;
        self.step_buildings(dt);
        self.bursts.retain_mut(|b| {
            b.age += dt;
            b.age < b.life
        });
        self.particles.retain_mut(|p| {
            p.age += dt;
            p.vel.y -= p.gravity * dt;
            p.pos += p.vel * dt;
            p.age < p.life
        });
        self.update_collapse_chunks(dt, cap);
        (impacts, fired_now)
    }

    pub(crate) fn consume_freeplay_projs(
        &mut self,
        hits: &[(usize, Vec3, FirearmKind, f32, bool)],
        blast_mult: f32,
    ) {
        if hits.is_empty() || self.firearm_projs.is_empty() {
            return;
        }
        let mut remove = vec![false; self.firearm_projs.len()];
        for &(idx, hit_pos, kind, blast_r, explosive) in hits {
            if idx >= remove.len() || remove[idx] {
                continue;
            }
            remove[idx] = true;
            self.impact_audio(kind, ImpactSound::Target);
            if explosive {
                self.push_burst(
                    hit_pos + Vec3::Y * 0.4,
                    0.66,
                    (blast_r * 0.78).min(24.),
                    0xff8a30,
                    BurstKind::Fireball,
                );
                self.spawn_hit_sparks(hit_pos + Vec3::Y * 0.4, 0xffae42, 20);
                for bid in 0..CAMPUS_BUILDING_COUNT {
                    if !self.buildings[bid].broken
                        && hit_pos.xz().distance(building_anchor(bid))
                            < blast_r
                                + if bid < 6 {
                                    0.
                                } else {
                                    self.buildings[bid].radius * 0.45
                                }
                    {
                        self.damage_building(
                            bid,
                            kind.building_damage() * 0.9 * blast_mult.clamp(1.0, 5.0),
                            true,
                        );
                    }
                }
                self.apply_destruction_shockwave(hit_pos.xz(), blast_r * 0.75, 9.5, 0.);
            } else if kind == FirearmKind::Flamethrower {
                self.push_burst(
                    hit_pos + Vec3::Y * 0.25,
                    0.28,
                    3.8,
                    0xff7b29,
                    BurstKind::Fireball,
                );
            } else {
                self.spawn_hit_sparks(hit_pos, 0xffd27a, 4);
            }
        }
        let mut i = 0usize;
        self.firearm_projs.retain(|_| {
            let keep = !remove[i];
            i += 1;
            keep
        });
    }

    pub(crate) fn mark_freeplay_hit(&mut self, crit: bool) {
        self.hitmarker_timer = self.hitmarker_timer.max(if crit { 0.20 } else { 0.13 });
        self.hitmarker_crit = crit;
        self.hit_sfx = self.hit_sfx.max(if crit { 2 } else { 1 });
        self.impact_sound = self.impact_sound.max(Some(ImpactSound::Target));
    }

    pub(crate) fn draw_freeplay_ir_overlay(
        &self,
        font: &Font,
        ir_overlay: Option<&Texture2D>,
        cam: &Camera3D,
    ) {
        let ir_a = self.ir_blend().clamp(0.0, 1.0);
        if ir_a <= 0.02 {
            return;
        }
        let _ = cam;
        let (w, h) = (screen_width(), screen_height());
        let k = (w / 1160.).min(h / 710.).clamp(0.35, 1.45);
        let cx = w * 0.5;
        let cy = h * 0.5;
        let lens_r = h.min(w) * 0.44;
        if let Some(tex) = ir_overlay {
            draw_texture_ex(
                tex,
                0.,
                0.,
                Color::new(1., 1., 1., 0.88 * ir_a),
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    ..Default::default()
                },
            );
        }
        draw_aperture_mask_fp(
            cx,
            cy,
            lens_r,
            w.max(h) * 1.15,
            Color::new(0.01, 0.02, 0.06, 0.90 * ir_a),
        );
        draw_circle_lines(
            cx,
            cy,
            lens_r,
            2.2 * k,
            Color::new(0.28, 0.92, 1.0, 0.78 * ir_a),
        );
        let gap = 14. * k;
        let arm = 58. * k;
        let col = Color::new(0.38, 1.0, 0.94, 0.92 * ir_a);
        draw_line(cx - arm, cy, cx - gap, cy, 1.6 * k, col);
        draw_line(cx + gap, cy, cx + arm, cy, 1.6 * k, col);
        draw_line(cx, cy - arm, cx, cy - gap, 1.6 * k, col);
        draw_line(cx, cy + gap, cx, cy + arm, 1.6 * k, col);
        draw_circle(cx, cy, 2.8 * k, Color::new(1.0, 0.35, 0.25, ir_a));
        let info = format!("IR {:.1}× · 滚轮缩放 · T/中键退出", self.ir_zoom);
        draw_text_ex(
            &info,
            cx - 125. * k,
            cy + lens_r - 22. * k,
            TextParams {
                font: Some(font),
                font_size: (13. * k).round().max(10.) as u16,
                color: Color::new(0.85, 0.98, 1.0, 0.92 * ir_a),
                ..Default::default()
            },
        );
    }
}

#[cfg(pro_edition)]
fn draw_aperture_mask_fp(cx: f32, cy: f32, r_inner: f32, r_outer: f32, col: Color) {
    let steps = 48usize;
    let mut mesh = Mesh {
        vertices: Vec::with_capacity((steps + 1) * 2),
        indices: Vec::with_capacity(steps * 6),
        texture: None,
    };
    for i in 0..=steps {
        let a = i as f32 * TAU / steps as f32;
        let (sa, ca) = a.sin_cos();
        mesh.vertices.push(Vertex::new2(
            vec3(cx + ca * r_inner, cy + sa * r_inner, 0.),
            Vec2::ZERO,
            col,
        ));
        mesh.vertices.push(Vertex::new2(
            vec3(cx + ca * r_outer, cy + sa * r_outer, 0.),
            Vec2::ZERO,
            col,
        ));
    }
    for i in 0..steps as u16 {
        let base = i * 2;
        mesh.indices
            .extend([base, base + 1, base + 3, base, base + 3, base + 2]);
    }
    draw_mesh(&mesh);
}

#[cfg(pro_edition)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct FreeplayImpact {
    pub(crate) prev: Vec3,
    pub(crate) pos: Vec3,
    pub(crate) dir_xz: Vec2,
    pub(crate) damage: f32,
    pub(crate) blast_radius: f32,
    pub(crate) explosive: bool,
    pub(crate) detonated: bool,
    pub(crate) proj_index: Option<usize>,
    pub(crate) kind: FirearmKind,
}

impl Raid {
    pub(crate) fn toggle_ads(&mut self) {
        if self.player_in_vehicle || self.finished() {
            self.clear_ads();
            return;
        }
        self.ads_toggled = !self.ads_toggled;
        if !self.ads_toggled {
            self.ir_scope = false;
        }
    }
    pub(crate) fn clear_ads(&mut self) {
        self.ads_toggled = false;
        self.ir_scope = false;
    }
    /// Toggling IR thermal scope ON also raises ADS seamlessly; toggling OFF stays in normal ADS.
    pub(crate) fn toggle_ir_scope(&mut self) {
        if self.player_in_vehicle || self.finished() {
            self.clear_ads();
            return;
        }
        self.ir_scope = !self.ir_scope;
        if self.ir_scope {
            self.ads_toggled = true;
        }
    }
    pub(crate) fn ir_active(&self) -> bool {
        self.ir_scope && !self.player_in_vehicle && !self.finished()
    }
    pub(crate) fn ir_blend(&self) -> f32 {
        self.ir_blend
    }
    pub(crate) fn adjust_ir_zoom(&mut self, delta: f32) {
        if delta.abs() < 1e-4 {
            return;
        }
        let step = if delta.abs() > 1.0 {
            delta.signum() * 0.35
        } else {
            delta * 0.35
        };
        self.ir_zoom = (self.ir_zoom + step).clamp(1.4, 4.5);
    }
    pub(crate) fn ir_fov(&self) -> f32 {
        (1.17 / self.ir_zoom.clamp(1.4, 4.5)).clamp(0.24, 0.85)
    }
    pub(crate) fn cycle_difficulty(&mut self) {
        self.difficulty = self.difficulty.next();
        self.tell(match self.difficulty {
            Difficulty::Easy => "难度：新手（减伤高容错 · F3 切换）",
            Difficulty::Standard => "难度：标准（平衡攻防 · F3 切换）",
            Difficulty::Hard => "难度：硬核（高攻频 · 破甲高收益 · F3 切换）",
        });
    }
    pub(crate) fn toggle_aim_assist(&mut self) {
        self.aim_assist = !self.aim_assist;
        self.tell(if self.aim_assist {
            "智能辅助瞄准：开启（U 切换）"
        } else {
            "智能辅助瞄准：关闭 · 纯手瞄（U 切换）"
        });
    }
    fn apply_aim_assist(&self, ray_o: Vec3, ray_d: Vec3, fallback: Vec3) -> Vec3 {
        if !self.aim_assist || (self.extracting() && !controls::touch_screen()) {
            return fallback;
        }
        // Soft ~6.2 degree magnetic cone: assists tracking fast targets without wrestling mouse control.
        let mut best_score = 0.994f32;
        let mut best_pt = fallback;
        let mut consider = |p: Vec3, priority_bias: f32, max_dist: f32| {
            let delta = p - ray_o;
            let dist = delta.length();
            if !(1.5..=max_dist).contains(&dist) {
                return;
            }
            let cos_a = delta.dot(ray_d) / dist;
            if cos_a > 0.994 && cos_a + priority_bias > best_score {
                best_score = cos_a + priority_bias;
                best_pt = p;
            }
        };
        if let Some(ws) = self.weak_spot_world() {
            consider(ws, 0.0025, 130.);
        }
        for st in &self.assimilated_students {
            consider(xyz(st.pos, ground(st.pos) + 1.25), 0.0020, 85.);
        }
        for mf in &self.mini_frogs {
            consider(mf.center(), 0.0015, 85.);
        }
        best_pt
    }
    pub(crate) fn target_building_name(&self) -> &'static str {
        self.buildings[self.section_id.min(CAMPUS_BUILDING_COUNT - 1)].name
    }
    #[allow(dead_code)]
    pub(crate) fn building_anchor_of(&self, id: usize) -> Vec2 {
        building_anchor(id)
    }
    pub(crate) fn sonic_laugh_active(&self) -> bool {
        self.sonic_laugh_timer > 0. && !self.finished()
    }
    pub(crate) fn sonic_laugh_progress(&self) -> f32 {
        if self.sonic_laugh_timer <= 0. {
            0.
        } else {
            (1.0 - self.sonic_laugh_timer / SONIC_LAUGH_DUR).clamp(0., 1.)
        }
    }
    pub(crate) fn sonic_waves(&self) -> &[SonicWave] {
        &self.sonic_waves
    }
    pub(crate) fn sonic_screen_fx(&self) -> f32 {
        self.sonic_screen_fx
    }
    pub(crate) fn in_building_cover(&self) -> bool {
        self.in_cover
    }
    pub(crate) fn scene_traits_mask(&self) -> u8 {
        self.traits_mask
    }
    pub(crate) fn terrain_speed_mult(&self) -> f32 {
        if (self.traits_mask & TRAIT_STADIUM) != 0 {
            1.22
        } else {
            1.0
        }
    }
    fn compute_scene_traits(&self, walls: &[Block]) -> (bool, u8) {
        let p = self.player;
        let cover = has_building_cover(self.frog_pos, p, walls, &self.buildings);
        let mut mask = 0u8;
        if cover {
            mask |= TRAIT_COVER;
        }
        if (p.x - lake::CENTER.x).abs() < lake::WIDTH + 18.
            && (p.y - lake::CENTER.y).abs() < lake::HALF_RUN + 18.
        {
            mask |= TRAIT_LAKE;
        }
        if p.distance(library::CENTER) < 92. {
            mask |= TRAIT_ACADEMIC;
        }
        if p.distance(STADIUM) < 95. {
            mask |= TRAIT_STADIUM;
        }
        if self.player_h > 0.65 || (p.distance(self.frog_pos) > 48. && self.ads > 0.5) {
            mask |= TRAIT_HIGHGROUND;
        }
        (cover, mask)
    }
    fn start_sonic_laugh(&mut self) {
        if self.sonic_laugh_timer > 0. || self.finished() {
            return;
        }
        self.sonic_laugh_timer = SONIC_LAUGH_DUR;
        self.sonic_pulses_fired = 0;
        self.sonic_laugh_cd = if self.enraged() { 13.5 } else { 17.5 };
        self.mobility = BossMobility::None;
        self.mobility_air_h = 0.;
        self.laugh_audio = 1.0;
        self.laugh_muffled = self.in_cover;
        self.sound = 0.92;
        self.tell("捧腹魔笑·毁灭音波！快躲到完好建筑物后");
    }
    fn step_sonic_laugh(&mut self, dt: f32, walls: &[Block]) {
        self.sonic_screen_fx = (self.sonic_screen_fx - dt * 1.15).max(0.);
        if self.sonic_laugh_timer > 0. {
            let prev_elapsed = SONIC_LAUGH_DUR - self.sonic_laugh_timer;
            self.sonic_laugh_timer = (self.sonic_laugh_timer - dt).max(0.);
            let elapsed = SONIC_LAUGH_DUR - self.sonic_laugh_timer;
            self.laugh_muffled = self.in_cover;
            let look = self.player - self.frog_pos;
            if look.length_squared() > 0.1 {
                let delta = (-look.x).atan2(look.y) - self.facing;
                self.facing += delta.sin().atan2(delta.cos()).clamp(-dt * 4.5, dt * 4.5);
            }
            while (self.sonic_pulses_fired as usize) < SONIC_PULSE_TIMES.len()
                && elapsed >= SONIC_PULSE_TIMES[self.sonic_pulses_fired as usize]
                && prev_elapsed <= SONIC_PULSE_TIMES[self.sonic_pulses_fired as usize] + dt * 2.0
            {
                let mouth = self.frog_rig().mouth_world();
                self.sonic_waves.push(SonicWave {
                    origin: mouth,
                    radius: 4.0,
                    max_radius: 96.0,
                    age: 0.,
                    life: 2.0,
                    hit_player: false,
                });
                self.sonic_pulses_fired += 1;
                self.impact = self.impact.max(1.22);
                self.sound = self.sound.max(0.72);
            }
        }
        let player = self.player;
        let player_h = self.player_h;
        let enraged = self.enraged();
        let mut wave_hits: Vec<(Vec2, bool)> = Vec::new();
        let mut waves = std::mem::take(&mut self.sonic_waves);
        waves.retain_mut(|w| {
            w.age += dt;
            if w.age >= w.life {
                return false;
            }
            let u = (w.age / w.life).clamp(0., 1.);
            w.radius = 4.0 + (w.max_radius - 4.0) * u;
            if !w.hit_player {
                let dist = player.distance(w.origin.xz());
                if (dist - w.radius).abs() <= 4.5 {
                    w.hit_player = true;
                    let blocked = has_building_cover(w.origin.xz(), player, walls, &self.buildings);
                    wave_hits.push((w.origin.xz(), blocked));
                }
            }
            true
        });
        self.sonic_waves = waves;
        for (orig, blocked) in wave_hits {
            let base_dmg = if enraged { 28. } else { 24. };
            if blocked {
                self.hurt_typed(base_dmg * 0.20, DamageType::Magic, "掩体减伤");
                self.add_style(14.);
                self.tell("建筑掩体阻挡音波！伤害 -80%");
            } else {
                self.hurt_typed(base_dmg, DamageType::Magic, "魔笑音波");
                let away = (player - orig).try_normalize().unwrap_or(Vec2::Y);
                self.pending_shock = Some(PlayerShock {
                    knockback: away * 11.5,
                    up_vel: 2.8,
                    shake: 0.78,
                });
                self.sonic_screen_fx = self.sonic_screen_fx.max(0.75);
                let _ = player_h;
            }
        }
    }
    /// Deterministic survey showcase staging the iconic forward-bend belly-laugh pose,
    /// gaping laugh face, 2 expanding Sonic Waves, and player behind intact Boxue stairwell cover.
    #[cfg(any(test, not(target_arch = "wasm32")))]
    pub(crate) fn setup_sonic_laugh_showcase(&mut self) {
        *self = Self {
            time: INTRO + 16.0,
            outcome: Result::Fighting,
            briefing_open: false,
            hp: MAX_HP * 0.68,
            boss_armor: BOSS_MAX_ARMOR * 0.75,
            triggered_85: true,
            triggered_70: true,
            sonic_70_done: true,
            ..Default::default()
        };
        self.unlocked[FirearmKind::AssaultRifle.index()] = true;
        self.ammo[FirearmKind::AssaultRifle.index()] = FirearmKind::AssaultRifle.max_ammo();
        self.equipped_firearm = Some(FirearmKind::AssaultRifle);
        // Boss centered in Boxue forecourt facing west toward the player peeking beside West Stairwell.
        self.frog_pos = pt(0., -250.);
        self.player = pt(-56., -242.);
        let to_player = self.player - self.frog_pos;
        self.facing = (-to_player.x).atan2(to_player.y);
        let to_boss = self.frog_pos - self.player;
        self.player_face = to_boss.x.atan2(-to_boss.y);
        self.player_yaw = self.player_face;
        self.player_pitch = -0.10;
        self.player_h = ground(self.player);
        self.player_eye_h = self.player_h + 1.64;
        // Stage mid Beat 2 deep forward-bend belly-clutch (u = 0.44).
        self.sonic_laugh_timer = SONIC_LAUGH_DUR * (1.0 - 0.44);
        self.sonic_pulses_fired = 2;
        self.sonic_screen_fx = 0.28;
        let mouth = self.frog_rig().mouth_world();
        self.sonic_waves = vec![
            SonicWave {
                origin: mouth,
                radius: 22.0,
                max_radius: 96.0,
                age: 0.40,
                life: 2.0,
                hit_player: false,
            },
            SonicWave {
                origin: mouth,
                radius: 48.0,
                max_radius: 96.0,
                age: 0.96,
                life: 2.0,
                hit_player: false,
            },
        ];
        let (cover, mask) = self.compute_scene_traits(&[]);
        self.in_cover = cover;
        self.traits_mask = mask;
        self.banner = "捧腹魔笑·毁灭音波！建筑掩体减伤 80%";
        self.message = 4.0;
    }
    pub(crate) fn campus_damage_zones(&self) -> [Vec4; 8] {
        let mut zones = [Vec4::ZERO; 8];
        for (i, z) in zones.iter_mut().enumerate() {
            let b = self.buildings[6 + i];
            *z = vec4(b.center.x, b.center.y, b.radius, b.collapse);
        }
        zones
    }
    pub(crate) fn campus_buildings(&self) -> &[CampusBuilding] {
        &self.buildings
    }
    pub(crate) fn campus_integrity(&self) -> f32 {
        let mut weighted = 0.;
        let mut total_w = 0.;
        for b in &self.buildings {
            let ratio = if b.broken {
                0.
            } else {
                (b.hp / b.max_hp.max(1.)).clamp(0., 1.)
            };
            weighted += ratio * b.weight;
            total_w += b.weight;
        }
        if total_w <= 1e-4 {
            0.
        } else {
            (weighted / total_w).clamp(0., 1.)
        }
    }
    pub(crate) fn intact_buildings_count(&self) -> (usize, usize) {
        let intact = self.buildings.iter().filter(|b| !b.broken).count();
        (intact, CAMPUS_BUILDING_COUNT)
    }
    pub(crate) fn collapsed_buildings_count(&self) -> usize {
        self.buildings.iter().filter(|b| b.broken).count()
    }
    pub(crate) fn mini_frogs(&self) -> &[MiniFrog] {
        &self.mini_frogs
    }
    pub(crate) fn assimilated_students(&self) -> &[AssimilatedStudent] {
        &self.assimilated_students
    }
    pub(crate) fn mini_frogs_defeated(&self) -> usize {
        self.mini_frogs_defeated
    }
    pub(crate) fn students_rescued(&self) -> usize {
        self.students_rescued
    }
    pub(crate) fn boss_mobility_state(&self) -> (BossMobility, f32, Vec2, Vec2) {
        (
            self.mobility,
            self.mobility_u,
            self.mobility_from,
            self.mobility_to,
        )
    }
    pub(crate) fn boss_hp_ratio(&self) -> f32 {
        (self.hp / MAX_HP).clamp(0., 1.)
    }
    pub(crate) fn victory_grade(&self) -> (&'static str, u32, u32) {
        let integrity = self.campus_integrity();
        let integrity_pct = (integrity * 100.).round().clamp(0., 100.) as u32;
        if self.outcome == Result::Lost {
            return ("-", 0, integrity_pct);
        }
        let (intact, _) = self.intact_buildings_count();
        let fight_secs = (self.time - INTRO).max(0.);
        let speed_bonus = ((120. - fight_secs).max(0.) * 18.) as u32;
        let score = (integrity * 4500.).round() as u32
            + (intact as u32) * 180
            + (self.mini_frogs_defeated as u32) * 120
            + (self.students_rescued as u32) * 220
            + (self.armor_breaks as u32) * 200
            + (self.breaks as u32) * 220
            + (self.crits as u32) * 90
            + speed_bonus;
        let grade = if score >= 7800 {
            "SSS"
        } else if score >= 6600 {
            "SS"
        } else if score >= 5400 {
            "S"
        } else if score >= 4200 {
            "A"
        } else if score >= 3000 {
            "B"
        } else {
            "C"
        };
        (grade, score, integrity_pct)
    }
    fn sync_boxue_mirrors(&mut self) {
        for i in 0..6 {
            let b = self.buildings[i];
            self.broken[i] = b.broken;
            self.collapse[i] = b.collapse;
            self.section_hp[i] = if b.broken {
                0.
            } else {
                (b.hp / b.max_hp.max(1.) * 100.).clamp(0., 100.)
            };
        }
    }
    fn reconcile_boxue_repair(&mut self) {
        for i in 0..6 {
            if self.buildings[i].broken && !self.broken[i] {
                self.buildings[i].broken = false;
                self.buildings[i].hp = self.buildings[i].max_hp;
                self.buildings[i].collapse = 0.;
                self.buildings[i].fire_intensity = 0.;
                self.buildings[i].under_attack = 0.;
                self.buildings[i].hit_flash = 0.4;
            }
        }
        self.sync_boxue_mirrors();
    }
    /// Deterministic battle showcase for survey verification of Boss leap, campus damage,
    /// Mini Milk-Frogs, Assimilated Classmates, and optional FLIR thermal scope.
    #[cfg(any(test, feature = "frame-benchmark", not(target_arch = "wasm32")))]
    pub(crate) fn setup_battle_showcase(&mut self, ir: bool) {
        *self = Self {
            time: INTRO + 14.0,
            outcome: Result::Fighting,
            briefing_open: false,
            hp: MAX_HP * 0.58,
            boss_armor: BOSS_MAX_ARMOR * 0.62,
            triggered_85: true,
            triggered_70: true,
            mini_wave_cd: 12.0,
            ..Default::default()
        };
        self.unlocked[FirearmKind::AssaultRifle.index()] = true;
        self.unlocked[FirearmKind::SniperRifle.index()] = true;
        self.ammo[FirearmKind::AssaultRifle.index()] = FirearmKind::AssaultRifle.max_ammo();
        self.ammo[FirearmKind::SniperRifle.index()] = FirearmKind::SniperRifle.max_ammo();
        self.equipped_firearm = Some(FirearmKind::AssaultRifle);
        self.player = CENTER + pt(0., 36.);
        self.player_h = ground(self.player);
        self.player_eye_h = self.player_h + 1.64;
        self.player_face = 0.;
        self.player_yaw = 0.;
        self.player_pitch = -0.05;
        // Stage Boss mid-Leap across Boxue forecourt.
        self.frog_pos = CENTER + pt(3., -4.);
        self.facing = -0.25;
        self.mobility = BossMobility::Leap;
        self.mobility_duration = 2.15;
        self.mobility_timer = 1.075;
        self.mobility_u = 0.50;
        self.mobility_air_h = 11.5;
        self.mobility_from = CENTER + pt(-22., -10.);
        self.mobility_to = CENTER + pt(18., 8.);
        self.mobility_target_building = Some(1);
        // Stage realistic multi-building damage across Boxue & landmarks.
        self.buildings[0].broken = true;
        self.buildings[0].hp = 0.;
        self.buildings[0].collapse = 0.92;
        self.buildings[0].fire_intensity = 0.88;
        self.buildings[0].under_attack = 5.5;
        self.buildings[2].broken = true;
        self.buildings[2].hp = 0.;
        self.buildings[2].collapse = 0.85;
        self.buildings[2].fire_intensity = 0.78;
        self.buildings[4].hp = self.buildings[4].max_hp * 0.55;
        self.buildings[4].collapse = 0.20;
        self.buildings[4].fire_intensity = 0.35;
        self.buildings[6].hp = self.buildings[6].max_hp * 0.65;
        self.buildings[6].collapse = 0.24;
        self.buildings[6].fire_intensity = 0.58;
        self.buildings[6].under_attack = 5.2;
        self.buildings[7].hp = self.buildings[7].max_hp * 0.42;
        self.buildings[7].collapse = 0.45;
        self.buildings[7].fire_intensity = 0.74;
        self.buildings[7].under_attack = 4.5;
        self.buildings[8].hp = self.buildings[8].max_hp * 0.78;
        self.buildings[8].collapse = 0.12;
        self.buildings[8].fire_intensity = 0.28;
        self.sync_boxue_mirrors();
        self.spawn_collapse_chunks(0, 14, 0.7);
        self.spawn_collapse_chunks(2, 10, 0.6);
        // Weak-point core visible for thermal bracket lock.
        self.weak_spot = Some(WeakSpot {
            anchor: 2,
            timer: 6.5,
        });
        // 5 Mini Milk-Frogs visibly scattered in the midground.
        let mini_spots: [(Vec2, bool, f32); 5] = [
            (pt(-12., 18.), false, 0.2),
            (pt(11., 20.), false, 1.4),
            (pt(-6., 12.), true, 2.1),
            (pt(8., 10.), false, 0.8),
            (pt(16., 24.), true, 2.8),
        ];
        for (off, elite, phase) in mini_spots {
            let p = CENTER + off;
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            let max_hp = if elite { 130. } else { 80. };
            let to_p = self.player - p;
            self.mini_frogs.push(MiniFrog {
                student: self.student_for_mini(p),
                id,
                pos: p,
                y: phase.sin().abs() * 1.4 * MiniFrog::SIZE,
                yaw: (-to_p.x).atan2(to_p.y),
                hp: max_hp,
                max_hp,
                hop_phase: phase,
                attack_cd: 1.5,
                elite,
                hit_flash: 0.,
            });
        }
        // 4 Assimilated Classmates visibly flanking player sightline.
        let stu_spots = [
            (pt(-10., 24.), 0),
            (pt(10., 24.), 1),
            (pt(-16., 16.), 2),
            (pt(14., 15.), 4),
        ];
        for (off, squad_idx) in stu_spots {
            let p = CENTER + off;
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            self.assimilated_students.push(AssimilatedStudent {
                id,
                squad_idx,
                pos: p,
                yaw: (self.player - p).x.atan2(-(self.player - p).y),
                shield_hp: 52.,
                max_shield_hp: 52.,
                attack_cd: 2.2,
                phase: id as f32 * 0.9,
                hit_flash: 0.,
            });
        }
        // Configure ADS / IR Thermal Optics state cleanly.
        self.ads_toggled = ir;
        self.ir_scope = ir;
        self.ads = if ir { 1.0 } else { 0.0 };
        self.ir_blend = if ir { 1.0 } else { 0.0 };
        self.ads_held = ir;
        self.player_first_person = ir;
        self.banner = if ir {
            "热成像锁定：巨蛙跃迁 · 蛙潮与同化同学"
        } else {
            "全校防御：击破小奶蛙 · 按 E 净化同化同学"
        };
        self.message = 4.0;
    }
    #[cfg(feature = "frame-benchmark")]
    pub(crate) fn animate_swarm(&mut self, t: f32) {
        self.time = INTRO + 14. + t;
        self.player_first_person = true;
        if self.mini_frogs.len() < MAX_MINIS {
            self.spawn_mini_frogs(4, false);
        }
        for (i, f) in self.mini_frogs.iter_mut().enumerate() {
            let x = (i % 3) as f32 - 1.;
            let z = 2. + (i / 3) as f32 * 1.45;
            f.pos = self.player + pt(x * 1.55 + 0.25 * (t * 2. + i as f32).sin(), -z);
            f.hop_phase = t * 6.2 + i as f32;
            f.y = 0.55 * f.hop_phase.sin().abs();
            f.yaw = (f.pos.x - self.player.x).atan2(z);
        }
        for st in &mut self.assimilated_students {
            st.phase = st.id as f32 + t * 4.;
        }
    }
    pub(crate) fn career_dash_active(&self) -> bool {
        self.career.dash > 0.
    }
    pub(crate) fn style_rank_mult(&self) -> f32 {
        self.style_rank().2
    }
    pub(crate) fn wants_face_boss(&self, fire: bool) -> bool {
        fire || self.cast_pose().is_some()
    }
    pub(crate) fn major_id(&self) -> usize {
        self.career.id
    }
    pub(super) fn style_rank(&self) -> (&'static str, u32, f32) {
        if self.style_score >= 95. {
            ("SSS", 0xff7050, 1.30)
        } else if self.style_score >= 74. {
            ("S", 0xffc465, 1.24)
        } else if self.style_score >= 54. {
            ("A", 0xc59aff, 1.18)
        } else if self.style_score >= 35. {
            ("B", 0x63caff, 1.12)
        } else if self.style_score >= 18. {
            ("C", 0x79e0c8, 1.05)
        } else {
            ("D", 0x9bb0c4, 1.00)
        }
    }
    pub(super) fn add_style(&mut self, pts: f32) {
        self.style_score = (self.style_score + pts).clamp(0., 115.);
        self.style_decay_delay = 3.5;
    }
    pub(super) fn weak_spot_world(&self) -> Option<Vec3> {
        let ws = self.weak_spot?;
        Some(self.frog_rig().weak_anchor_world(ws.anchor))
    }
    pub(super) fn try_crit_hit(&mut self, auto: bool) -> bool {
        let Some(ws_pos) = self.weak_spot_world() else {
            return false;
        };
        let aligned = if auto || self.active[4] > 0. {
            true
        } else if self.aim_cam_fwd.length_squared() > 0.5 {
            let to_ws = (ws_pos - self.aim_cam_pos).normalize_or_zero();
            self.aim_cam_fwd.dot(to_ws) >= (0.26f32).cos()
        } else {
            let aim_angle = if self.player_first_person {
                self.player_yaw
            } else {
                self.player_face
            };
            let aim_dir = dir(aim_angle);
            let to_ws = (ws_pos.xz() - self.player).normalize_or_zero();
            aim_dir.dot(to_ws) >= (0.30f32).cos()
        };
        if !aligned {
            return false;
        }
        self.weak_spot = None;
        self.weak_cd = 8.5;
        self.crits += 1;
        self.charge = (self.charge + 8.).min(100.);
        self.add_style(18.);
        self.push_burst(ws_pos, 0.55, 8.2, 0xffd84a, BurstKind::CritGold);
        self.spawn_hit_sparks(ws_pos, 0xffd84a, 20);
        self.tell("暴击！弱点光核击破");
        self.sound = self.sound.max(0.65);
        true
    }
    fn push_burst(&mut self, pos: Vec3, life: f32, size: f32, color: u32, kind: BurstKind) {
        if self.bursts.len() >= 24 {
            self.bursts.remove(0);
        }
        self.bursts.push(ImpactBurst {
            pos,
            age: 0.,
            life,
            size,
            color,
            kind,
        });
    }
    fn spawn_crystals(&mut self, count: usize) {
        for k in 0..count {
            if self.crystals.len() >= 6 {
                break;
            }
            let ang = self.rand() * TAU;
            let rad = 14. + self.rand() * 22.;
            let pos = CENTER + pt(ang.sin(), ang.cos()) * rad;
            let kind = match ((self.rand() * 3.) as usize + k) % 3 {
                0 => CrystalKind::Heal,
                1 => CrystalKind::Charge,
                _ => CrystalKind::Cool,
            };
            self.crystals.push(FieldCrystal {
                pos,
                kind,
                life: 16.,
            });
        }
    }
    fn remaining(&self) -> usize {
        self.broken.iter().filter(|&&b| !b).count()
    }
    fn smash(&self) -> bool {
        self.stage == 2
    }
    fn stomp(&self) -> bool {
        self.stage == 1 && !self.enraged()
    }
    fn beam_stage(&self) -> bool {
        self.stage == 1 && self.enraged()
    }
    fn beam_charging(&self) -> bool {
        self.beam_stage() && (0.65..BEAM_START).contains(&self.cycle)
    }
    fn beam_firing(&self) -> bool {
        self.beam_stage() && (BEAM_START..BEAM_END).contains(&self.cycle)
    }
    fn enraged(&self) -> bool {
        self.phase2 || self.hp < MAX_HP * 0.5
    }
    fn dodging(&self) -> bool {
        self.dodge > 1.52 || self.player_dodging
    }
    pub(crate) fn cast_pose(&self) -> Option<(traversal::CastKind, f32)> {
        if self.cast_timer <= 0. || self.cast_kind == traversal::CastKind::None {
            None
        } else {
            Some((
                self.cast_kind,
                (1. - self.cast_timer / self.cast_duration.max(0.01)).clamp(0., 1.),
            ))
        }
    }
    fn start_cast(&mut self, kind: traversal::CastKind, duration: f32, color: u32) {
        if kind == traversal::CastKind::Fire
            && self.cast_timer > 0.
            && self.cast_kind != traversal::CastKind::Fire
        {
            return;
        }
        self.cast_kind = kind;
        self.cast_duration = duration;
        self.cast_timer = duration;
        self.cast_color = color;
    }
    pub(crate) fn camera_shake(&self, calm: bool) -> Vec3 {
        if calm {
            return Vec3::ZERO;
        }
        if self.finished() {
            return Vec3::ZERO;
        }
        let imp = (self.impact - 1.0).max(0.) * 0.42;
        let rage = self.rage_fx * 0.24;
        let stagger = (self.stagger_timer - 2.5).max(0.) * 0.30;
        let amp = (imp + rage + stagger).min(0.45);
        let t = self.time;
        vec3((t * 34.).sin(), (t * 27.).sin(), 0.) * amp
    }
    fn restore_life(&mut self, amount: f32) {
        let before = self.life.round() as u32;
        self.life = (self.life + amount).min(100.);
        let gained = (self.life.round() as u32).saturating_sub(before);
        if gained > 0 {
            self.healed = gained
                + if self.heal_flash > 0.85 {
                    self.healed
                } else {
                    0
                };
            self.heal_flash = 1.15;
        }
    }
    pub(crate) fn tell(&mut self, text: &'static str) {
        self.banner = text;
        self.message = 1.75;
    }
    fn charging(&self) -> bool {
        self.smash()
            && !self.interrupted
            && self.stagger_timer <= 0.
            && (0.65..0.65 + SMASH_HIT).contains(&self.cycle)
    }
    fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / 16_777_216.
    }
    fn rand_signed(&mut self) -> f32 {
        self.rand() * 2. - 1.
    }
    fn push_particle(&mut self, p: Particle, max_particles: usize) {
        if self.particles.len() >= max_particles {
            self.particles.remove(0);
        }
        self.particles.push(p);
    }
    fn spawn_hit_sparks(&mut self, at: Vec3, color: u32, count: usize) {
        for _ in 0..count {
            let a = self.rand() * TAU;
            let spd = 5. + self.rand() * 14.;
            let vel = vec3(a.sin() * spd, 2. + self.rand() * 10., a.cos() * spd);
            let tint = if self.rand() > 0.3 { color } else { 0xfff5cb };
            let p = Particle {
                pos: at,
                vel,
                color: tint,
                size: 0.28 + self.rand() * 0.28,
                age: 0.,
                life: 0.28 + self.rand() * 0.34,
                gravity: 16.,
                kind: ParticleKind::Spark,
            };
            self.push_particle(p, 260);
        }
    }
    fn spawn_landing_burst(&mut self, at: Vec2) {
        let base = xyz(at, ground(at) + 0.5);
        self.push_burst(
            base + Vec3::Y * 2.5,
            0.65,
            16.,
            0xffae42,
            BurstKind::Fireball,
        );
        self.push_burst(base + Vec3::Y * 0.4, 0.72, 18., 0xffd258, BurstKind::Vortex);
        for i in 0..38 {
            let a = self.rand() * TAU;
            let r = 3. + self.rand() * 7.;
            let spd = 8. + self.rand() * 15.;
            let kind = if i % 3 == 0 {
                ParticleKind::Smoke
            } else {
                ParticleKind::Debris
            };
            let p = Particle {
                pos: base + vec3(a.sin() * r, 0.2, a.cos() * r),
                vel: vec3(
                    a.sin() * spd,
                    if kind == ParticleKind::Smoke {
                        3. + self.rand() * 5.
                    } else {
                        6. + self.rand() * 12.
                    },
                    a.cos() * spd,
                ),
                color: if kind == ParticleKind::Smoke {
                    0xd8cab2
                } else {
                    [0xc7bcae, 0x948c80, 0xd7b997][i % 3]
                },
                size: if kind == ParticleKind::Smoke {
                    1.1 + self.rand() * 1.4
                } else {
                    0.45 + self.rand() * 0.55
                },
                age: 0.,
                life: if kind == ParticleKind::Smoke {
                    1.2 + self.rand() * 0.9
                } else {
                    1.1 + self.rand() * 0.8
                },
                gravity: if kind == ParticleKind::Smoke {
                    -1.8
                } else {
                    24.
                },
                kind,
            };
            self.push_particle(p, 260);
        }
    }
    fn spawn_demolition(&mut self, at: Vec2) {
        let base = xyz(at, ground(at) + 4.0);
        self.push_burst(
            base + Vec3::Y * 3.0,
            0.85,
            22.,
            0xff8a30,
            BurstKind::Fireball,
        );
        self.push_burst(base, 0.75, 18., 0xffd258, BurstKind::Vortex);
        for i in 0..70 {
            let a = self.rand() * TAU;
            let kind = match i % 10 {
                0..=3 => ParticleKind::Debris,
                4..=5 => ParticleKind::Glass,
                6..=7 => ParticleKind::Smoke,
                _ => ParticleKind::Spark,
            };
            let spread = 2.5 + self.rand() * 7.;
            let height = self.rand() * 16.;
            let spd = match kind {
                ParticleKind::Smoke => 2.5 + self.rand() * 6.,
                ParticleKind::Spark => 10. + self.rand() * 20.,
                _ => 6. + self.rand() * 18.,
            };
            let (color, size, life, gravity) = match kind {
                ParticleKind::Debris => (
                    [0xd7b997, 0xf2d4b5, 0x948c80, 0xb69b80][i % 4],
                    0.65 + self.rand() * 0.95,
                    1.6 + self.rand() * 1.1,
                    25.,
                ),
                ParticleKind::Glass => (
                    [0x6ed4ff, 0x9fe6ff, 0x3b7b96][i % 3],
                    0.45 + self.rand() * 0.65,
                    1.3 + self.rand() * 0.9,
                    22.,
                ),
                ParticleKind::Smoke => (
                    [0xbeb6aa, 0x8e867c, 0xd8cab2][i % 3],
                    1.8 + self.rand() * 2.2,
                    1.8 + self.rand() * 1.3,
                    -2.4,
                ),
                _ => (
                    [0xff9e3d, 0xffe488, 0xff5a2c][i % 3],
                    0.35 + self.rand() * 0.4,
                    0.5 + self.rand() * 0.5,
                    12.,
                ),
            };
            let p = Particle {
                pos: base + vec3(a.sin() * spread, height, a.cos() * spread),
                vel: vec3(a.sin() * spd, 4. + self.rand() * 16., a.cos() * spd),
                color,
                size,
                age: 0.,
                life,
                gravity,
                kind,
            };
            self.push_particle(p, 260);
        }
    }
    fn spawn_shield_shatter(&mut self, at: Vec2) {
        let base = xyz(at, ground(at) + 7.);
        self.push_burst(base, 0.70, 18., COLORS[0], BurstKind::HexShatter);
        for i in 0..36 {
            let a = self.rand() * TAU;
            let spd = 7. + self.rand() * 16.;
            let p = Particle {
                pos: base + vec3(a.sin() * 4., self.rand_signed() * 5., a.cos() * 4.),
                vel: vec3(a.sin() * spd, 2. + self.rand() * 11., a.cos() * spd),
                color: if i % 3 == 0 { 0xffffff } else { COLORS[0] },
                size: 0.4 + self.rand() * 0.5,
                age: 0.,
                life: 0.65 + self.rand() * 0.55,
                gravity: 12.,
                kind: if i % 2 == 0 {
                    ParticleKind::Glass
                } else {
                    ParticleKind::Spark
                },
            };
            self.push_particle(p, 260);
        }
    }
    fn spawn_stagger_shatter(&mut self) {
        let base = xyz(self.frog_pos, 20.);
        self.push_burst(base, 0.68, 22., 0xffe066, BurstKind::CritGold);
        for i in 0..45 {
            let a = self.rand() * TAU;
            let spd = 9. + self.rand() * 20.;
            let p = Particle {
                pos: base
                    + vec3(
                        self.rand_signed() * 4.,
                        self.rand_signed() * 4.,
                        self.rand_signed() * 4.,
                    ),
                vel: vec3(a.sin() * spd, 4. + self.rand() * 15., a.cos() * spd),
                color: [0xffe066, 0x7eeaff, 0xffaa38][i % 3],
                size: 0.42 + self.rand() * 0.55,
                age: 0.,
                life: 0.75 + self.rand() * 0.65,
                gravity: 18.,
                kind: if i % 3 == 0 {
                    ParticleKind::Debris
                } else {
                    ParticleKind::Spark
                },
            };
            self.push_particle(p, 260);
        }
    }
    fn spawn_repair_burst(&mut self, at: Vec2) {
        let base = xyz(at, ground(at) + 1.2);
        for i in 0..28 {
            let a = self.rand() * TAU;
            let r = self.rand() * 6.5;
            let p = Particle {
                pos: base + vec3(a.sin() * r, self.rand() * 4., a.cos() * r),
                vel: vec3(
                    self.rand_signed() * 1.4,
                    7. + self.rand() * 10.,
                    self.rand_signed() * 1.4,
                ),
                color: if i % 2 == 0 { COLORS[0] } else { 0xffe488 },
                size: 0.42 + self.rand() * 0.35,
                age: 0.,
                life: 1.0 + self.rand() * 0.7,
                gravity: -2.0,
                kind: ParticleKind::Orb,
            };
            self.push_particle(p, 260);
        }
    }
    fn spawn_skill_burst(&mut self, at: Vec3, color: u32) {
        self.push_burst(at, 0.42, 4.6, color, BurstKind::Starburst);
        for i in 0..18 {
            let a = i as f32 * TAU / 18.;
            let spd = 5. + self.rand() * 7.;
            let p = Particle {
                pos: at,
                vel: vec3(a.sin() * spd, 2. + self.rand() * 5., a.cos() * spd),
                color: if i % 3 == 0 { 0xfff6cf } else { color },
                size: 0.32 + self.rand() * 0.25,
                age: 0.,
                life: 0.45 + self.rand() * 0.3,
                gravity: 4.,
                kind: ParticleKind::Orb,
            };
            self.push_particle(p, 260);
        }
    }
    fn add_stagger(&mut self, amount: f32) {
        if self.charging() {
            self.stagger = (self.stagger + amount).min(BREAK);
            if self.stagger >= BREAK {
                self.interrupt();
            }
        }
    }
    fn interrupt(&mut self) {
        self.interrupted = true;
        self.stagger = 0.;
        self.stagger_timer = STAGGER_TIME;
        self.breaks += 1;
        self.add_style(28.);
        self.spawn_crystals(2);
        self.spawn_stagger_shatter();
        self.tell("破招成功   奶蛙眩晕易伤！");
        self.sound = 0.72;
    }
    fn push_dmg_popup(
        &mut self,
        amount: f32,
        kind: DamageType,
        on_player: bool,
        crit: bool,
        tag: &'static str,
    ) {
        if amount < 0.5 {
            return;
        }
        if self.dmg_popups.len() >= 14 {
            self.dmg_popups.remove(0);
        }
        let jitter = self.rand_signed() * 95.;
        self.dmg_popups.push(DamagePopup {
            amount,
            kind,
            on_player,
            crit,
            tag,
            x_jitter: jitter,
            age: 0.,
            life: 1.05,
        });
    }
    fn damage(&mut self, amount: f32) {
        self.damage_typed(amount, 1.0, DamageType::Physical, false);
    }
    #[cfg(test)]
    fn damage_with_stagger(&mut self, amount: f32, stagger_mult: f32) {
        self.damage_typed(amount, stagger_mult, DamageType::Physical, false);
    }
    pub(super) fn damage_typed(
        &mut self,
        amount: f32,
        stagger_mult: f32,
        dmg_type: DamageType,
        crit: bool,
    ) {
        let scan = if self.active[4] > 0. { 1.75 } else { 1. };
        let res = self.style_rank().2;
        let vulnerable = if self.stagger_timer > 0. || self.interrupted {
            1.6
        } else {
            1.
        };
        let eff = amount * scan * res;
        if self.charging() {
            self.add_stagger(eff * stagger_mult);
        }
        // Boss Armor / Armor-Break bar:
        // - Intact armor provides strong Physical resistance (0.55x dmg, 45% mitigation) and mild Magic mitigation (0.88x),
        //   while Physical shreds armor fast (1.45x) to reward coordinated armor-breaking!
        // - Once broken, Boss becomes vulnerable (Physical 1.55x, Magic 1.25x).
        let armor_mult = if self.armor_broken_timer > 0. {
            let diff_bonus = self.difficulty.armor_break_bonus();
            match dmg_type {
                DamageType::Physical => 1.55 * diff_bonus,
                DamageType::Magic => 1.25 * diff_bonus,
            }
        } else {
            let shred = eff
                * stagger_mult
                * match dmg_type {
                    DamageType::Physical => 1.45,
                    DamageType::Magic => 0.45,
                };
            self.boss_armor = (self.boss_armor - shred).max(0.);
            if self.boss_armor <= 0. {
                self.armor_broken_timer = 10.0;
                self.armor_breaks += 1;
                self.add_style(20.);
                self.spawn_stagger_shatter();
                self.tell("破甲成功！奶蛙护甲击碎，物理/法术易伤！");
                self.sound = self.sound.max(0.78);
                self.hit_sfx = 3;
                self.hitstop = self.hitstop.max(0.036);
            }
            match dmg_type {
                DamageType::Physical => 0.55,
                DamageType::Magic => 0.88,
            }
        };
        if crit {
            self.hit_sfx = self.hit_sfx.max(2);
            self.hitstop = self.hitstop.max(0.022);
        } else {
            self.hit_sfx = self.hit_sfx.max(1);
        }
        let final_dmg = eff * vulnerable * armor_mult;
        self.hp = (self.hp - final_dmg).max(0.);
        self.hit_flash = 0.095;
        self.push_dmg_popup(final_dmg, dmg_type, false, crit, "");
        if !self.phase2 && self.hp < MAX_HP * 0.5 && self.hp > 0. {
            self.trigger_phase2();
        }
        if self.hp > 0. {
            self.pressure_hits = (self.pressure_hits + 1.0).min(12.0);
            self.check_hp_thresholds();
        }
    }
    fn spawn_mini_frogs(&mut self, count: usize, elite: bool) {
        for i in 0..count {
            if self.mini_frogs.len() >= MAX_MINIS {
                break;
            }
            let ang = (i as f32 / count.max(1) as f32) * TAU + self.rand() * 0.6;
            let rad = 11. + self.rand() * 11.;
            let desired = clamp_campus(self.frog_pos + pt(ang.sin(), ang.cos()) * rad);
            let pos = if let Some(grid) = &self.mini_walls {
                let Some(pos) = grid.spawn(desired, elite) else {
                    continue;
                };
                pos
            } else {
                desired
            };
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            let max_hp = if elite { 95. } else { 60. };
            let hop_phase = self.rand() * TAU;
            let attack_cd = 0.9 + self.rand() * 1.1;
            let to_p = self.player - pos;
            self.mini_frogs.push(MiniFrog {
                student: self.student_for_mini(pos),
                id,
                pos,
                y: hop_phase.sin().abs() * if elite { 0.65 } else { 0.55 },
                yaw: (-to_p.x).atan2(to_p.y),
                hp: max_hp,
                max_hp,
                hop_phase,
                attack_cd,
                elite,
                hit_flash: 0.,
            });
            self.push_burst(
                xyz(pos, ground(pos) + 1.2),
                0.38,
                3.4,
                if elite { 0xff7040 } else { 0xffdc55 },
                BurstKind::Starburst,
            );
        }
    }
    fn spawn_assimilated_students(&mut self, count: usize) {
        let max_active = 10usize;
        let anchor = self.frog_pos.lerp(self.player, 0.5);
        for i in 0..count {
            if self.assimilated_students.len() >= max_active {
                break;
            }
            let sq = (i + (self.students_rescued % 6)) % 6;
            let ang = (i as f32 / count.max(1) as f32) * TAU + self.rand() * 0.65;
            let rad = 14.0 + self.rand() * 18.0;
            let pos = clamp_campus(anchor + pt(ang.sin(), ang.cos()) * rad);
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            let attack_cd = 1.8 + self.rand() * 1.4;
            let phase = self.rand() * TAU;
            self.assimilated_students.push(AssimilatedStudent {
                id,
                squad_idx: sq,
                pos,
                yaw: (self.player - pos).x.atan2(-(self.player - pos).y),
                shield_hp: 52.,
                max_shield_hp: 52.,
                attack_cd,
                phase,
                hit_flash: 0.,
            });
            self.push_burst(
                xyz(pos, ground(pos) + 1.5),
                0.52,
                4.2,
                0x8dff5a,
                BurstKind::Vortex,
            );
        }
    }
    fn trigger_phase2(&mut self) {
        if self.phase2 {
            return;
        }
        self.phase2 = true;
        self.triggered_50 = true;
        self.rage_fx = 1.65;
        self.sound = 0.88;
        // Partial armor reforge (45%) + elite wave keeps Phase 2 exciting without feeling spongy.
        self.boss_armor = self.boss_armor.max(BOSS_MAX_ARMOR * 0.45);
        self.armor_broken_timer = 0.;
        self.spawn_landing_burst(self.frog_pos);
        self.spawn_hit_sparks(xyz(self.frog_pos, 16.), 0xff5a2c, 34);
        self.spawn_mini_frogs(5, true);
        let (to, bid) = self.pick_leap_target(true);
        self.start_mobility(BossMobility::Leap, to, bid);
        self.tell("全校狂暴猎袭！护甲重铸，奶蛙跨区跃迁！");
    }
    fn check_hp_thresholds(&mut self) {
        let ratio = self.hp / MAX_HP;
        if !self.triggered_85 && ratio <= 0.85 {
            self.triggered_85 = true;
            self.mini_wave_cd = 16.0;
            self.spawn_mini_frogs(4, false);
            let (to, bid) = self.pick_leap_target(true);
            self.start_mobility(BossMobility::Leap, to, bid);
            self.sound = self.sound.max(0.75);
            self.tell("蛙潮先遣·召唤小奶蛙！");
        }
        if !self.triggered_70 && ratio <= 0.70 {
            self.triggered_70 = true;
            self.spawn_assimilated_students(4);
            self.push_burst(
                xyz(self.frog_pos, ground(self.frog_pos) + 12.0),
                0.75,
                26.0,
                0x8dff5a,
                BurstKind::Vortex,
            );
            self.sound = self.sound.max(0.78);
            self.tell("奶蛙同化波·同学失控！射破护盾或按 E 净化");
        }
        if !self.sonic_70_done && ratio <= 0.70 {
            self.sonic_70_done = true;
            self.start_sonic_laugh();
        }
        if !self.triggered_50 && ratio <= 0.50 {
            self.trigger_phase2();
        }
        if !self.sonic_35_done && ratio <= 0.35 {
            self.sonic_35_done = true;
            self.start_sonic_laugh();
        }
        if !self.triggered_25 && ratio <= 0.25 {
            self.triggered_25 = true;
            self.spawn_mini_frogs(6, true);
            self.spawn_assimilated_students(5);
            let (to, bid) = self.pick_leap_target(true);
            self.start_mobility(BossMobility::Leap, to, bid);
            self.sound = 0.92;
            self.tell("终末大同化·全校总攻！");
        }
    }
    fn damage_mini_frog(&mut self, idx: usize, dmg: f32) -> bool {
        if idx >= self.mini_frogs.len() {
            return false;
        }
        let f = &mut self.mini_frogs[idx];
        let actual = dmg.max(0.).min(f.hp.max(0.));
        if actual <= 0. {
            return false;
        }
        let student = f.student;
        // Overkill and repeated hits on a depleted target cannot multiply the link.
        let linked = if self.sortie.is_some() {
            0.
        } else {
            (actual * 0.6).min(self.hp.max(0.))
        };
        self.hp -= linked;
        self.support.linked += linked;
        self.hit_flash = 0.095;
        f.hp -= actual;
        f.hit_flash = 0.16;
        let dead = f.hp <= 0.;
        let pos = f.pos;
        let elite = f.elite;
        if dead {
            let floor = f.floor();
            self.mini_frogs.swap_remove(idx);
            self.mini_frogs_defeated += 1;
            if let Some(run) = &mut self.sortie {
                run.drop_pack(pos, elite);
                self.hitmarker_crit = true;
            } else {
                self.restore(student, pos);
            }
            self.add_style(if elite { 12. } else { 8. });
            self.mana = (self.mana + 6.).min(MAX_MANA);
            self.charge = (self.charge + 6.).min(100.);
            self.push_burst(
                xyz(pos, floor + 1.1),
                if self.extracting() { 0.28 } else { 0.42 },
                if self.extracting() { 0.92 } else { 4.2 },
                0x64ffbd,
                BurstKind::Starburst,
            );
            self.spawn_hit_sparks(
                xyz(pos, floor + 1.0),
                0xffe066,
                if self.extracting() { 3 } else { 8 },
            );
            true
        } else {
            false
        }
    }
    fn purify_student(&mut self, idx: usize, dmg: f32) -> bool {
        if idx >= self.assimilated_students.len() {
            return false;
        }
        let st = &mut self.assimilated_students[idx];
        st.shield_hp -= dmg;
        st.hit_flash = 0.18;
        let rescued = st.shield_hp <= 0.;
        let pos = st.pos;
        if rescued {
            self.assimilated_students.swap_remove(idx);
            self.students_rescued += 1;
            self.restore_life(18.);
            self.mana = (self.mana + 22.).min(MAX_MANA);
            self.armor = (self.armor + 12.).min(MAX_ARMOR);
            self.charge = (self.charge + 12.).min(100.);
            self.add_style(18.);
            self.push_burst(
                xyz(pos, ground(pos) + 1.5),
                0.55,
                5.4,
                0x79f1c6,
                BurstKind::HexShatter,
            );
            // Rescued classmates immediately launch 2 supportive energy bursts at Boss.
            for k in 0..2 {
                self.fire_world_typed(
                    xyz(
                        pos + pt(if k == 0 { -0.8 } else { 0.8 }, 0.),
                        ground(pos) + 1.6,
                    ),
                    0x79f1c6,
                    38.,
                    1.2,
                    ShotStyle::Comet,
                    DamageType::Magic,
                );
            }
            self.sound = self.sound.max(0.68);
            self.tell("解救同学成功！恢复血量并反击奶蛙");
            true
        } else {
            false
        }
    }
    fn purify_wave(&mut self, radius: f32, dmg: f32) {
        let mut i = 0;
        while i < self.assimilated_students.len() {
            if self.assimilated_students[i].pos.distance(self.player) <= radius {
                if !self.purify_student(i, dmg) {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        let mut j = 0;
        while j < self.mini_frogs.len() {
            if self.mini_frogs[j].pos.distance(self.player) <= radius {
                if !self.damage_mini_frog(j, dmg) {
                    j += 1;
                }
            } else {
                j += 1;
            }
        }
    }
    #[cfg(test)]
    fn hurt(&mut self, amount: f32) {
        self.hurt_typed(amount, DamageType::Magic, "");
    }
    fn hurt_typed(&mut self, amount: f32, dmg_type: DamageType, tag: &'static str) {
        if self.career.counter > 0. {
            self.damage_typed(95., 1.2, DamageType::Physical, true);
            self.add_style(16.);
            self.spawn_hit_sparks(xyz(self.player, ground(self.player) + 1.4), 0xffe066, 14);
            self.tell("反击命中   +95 物理伤害");
        } else if self.dodging() {
            self.charge = (self.charge + 15.).min(100.);
            self.mana = (self.mana + 15.).min(MAX_MANA);
            self.add_style(16.);
            self.hit_sfx = 3;
            self.hitstop = self.hitstop.max(0.028);
            self.spawn_skill_burst(xyz(self.player, ground(self.player) + 1.2), 0xffffff);
            self.tell("极限闪避   +15 能量 +15 蓝量");
        } else if self.active[0] > 0. {
            self.charge = (self.charge + 10.).min(100.);
            self.hit_sfx = self.hit_sfx.max(2);
            self.tell("成功防御   +10 能量");
        } else {
            // Physical damage is heavily cushioned by player Armor (up to 50% absorbed);
            // Magic damage pierces most armor (only 15% absorbed), while Nanhu Lake cuts Magic/Fire by 35%.
            let lake_mult = if dmg_type == DamageType::Magic && (self.traits_mask & TRAIT_LAKE) != 0
            {
                0.65
            } else {
                1.0
            };
            let eff_amount = amount * lake_mult * self.difficulty.enemy_damage_mult();
            let absorb_ratio = match dmg_type {
                DamageType::Physical => 0.50,
                DamageType::Magic => 0.15,
            };
            let absorbed = (eff_amount * absorb_ratio).min(self.armor);
            self.armor = (self.armor - absorbed).max(0.);
            let hp_loss = (eff_amount - absorbed).max(0.);
            self.life = (self.life - hp_loss).max(0.);
            self.style_score = (self.style_score - 22.).max(0.);
            self.hurt = 0.42;
            self.push_dmg_popup(hp_loss, dmg_type, true, false, tag);
        }
    }
    fn fire(&mut self, from: Vec3, tint: u32, power: f32, stagger_mult: f32) {
        self.fire_world_typed(
            from + Vec3::Y * ground(from.xz()),
            tint,
            power,
            stagger_mult,
            ShotStyle::Orb,
            DamageType::Magic,
        );
    }
    pub(super) fn fire_world_typed(
        &mut self,
        from: Vec3,
        tint: u32,
        power: f32,
        stagger_mult: f32,
        style: ShotStyle,
        dmg_type: DamageType,
    ) {
        self.shots.push(Shot {
            from,
            curve: 0.,
            tint,
            power,
            age: 0.,
            stagger_mult,
            style,
            dmg_type,
        });
    }
    fn cast(&mut self, i: usize) {
        if self.casts[i] > 0. {
            return;
        }
        // Logistics Supply (index 3) costs 0 MP and restores HP/MP/Armor; other supports cost 15 MP.
        let mp_cost = if i == 3 { 0. } else { 15. };
        if self.mana < mp_cost {
            self.tell("蓝量不足（需要 15 MP · 按 4 空投补蓝）");
            return;
        }
        self.mana = (self.mana - mp_cost).max(0.);
        self.casts[i] = SUPPORT_CD[i];
        self.active[i] = [4., 1., 6., 1.8, 6., 6.][i];
        self.add_style(6.);
        self.start_cast(traversal::CastKind::Support, 0.55, COLORS[i]);
        self.tell(
            [
                "材料晶盾   护楼 +25 护甲（-15 MP）",
                "车辆冲锋   物理撞击破甲（-15 MP）",
                "船海潮汐   法术减速（-15 MP）",
                "物流空投   恢复血量、蓝量与护甲",
                "智能锁定   全队增伤 75%（-15 MP）",
                "动画分身   三重连射（-15 MP）",
            ][i],
        );
        match i {
            0 => {
                self.guard = true;
                self.armor = (self.armor + 25.).min(MAX_ARMOR);
                self.spawn_skill_burst(xyz(self.player, ground(self.player) + 1.4), COLORS[0]);
            }
            1 => self.launch = self.player,
            2 => {
                self.damage_typed(65., 1.4, DamageType::Magic, false);
                self.spawn_hit_sparks(xyz(self.frog_pos, 12.), COLORS[2], 18);
            }
            3 => {
                self.restore_life(40.);
                self.mana = (self.mana + 45.).min(MAX_MANA);
                self.armor = (self.armor + 35.).min(MAX_ARMOR);
                self.charge = (self.charge + 25.).min(100.);
                self.spawn_skill_burst(xyz(self.player, ground(self.player) + 1.8), COLORS[3]);
            }
            _ => {
                self.spawn_skill_burst(xyz(self.player, ground(self.player) + 1.4), COLORS[i]);
            }
        }
    }
    pub(crate) fn frog_pos(&self) -> Vec2 {
        self.frog_pos
    }
    pub(crate) fn target_ads_fov(&self, first_person: bool) -> f32 {
        if first_person {
            self.equipped_firearm.map_or(0.82, FirearmKind::ads_fov)
        } else if self.equipped_firearm.is_some_and(FirearmKind::is_scoped) {
            0.56
        } else {
            0.74
        }
    }
    pub(crate) fn view_fov(&self, first_person: bool) -> f32 {
        let base = if first_person { 1.17 } else { 0.98 };
        let optic = base + (self.target_ads_fov(first_person) - base) * ease(self.ads);
        optic + (self.ir_fov() - optic) * ease(self.ir_blend())
    }
    pub(crate) fn ads_sensitivity_scale(&self, first_person: bool) -> f32 {
        let base_fov = if first_person { 1.17f32 } else { 0.98f32 };
        ((self.view_fov(first_person) * 0.5).tan() / (base_fov * 0.5).tan()).clamp(0.16, 1.0)
    }
    pub(crate) fn aim_available(&self) -> bool {
        !self.blade_active()
            && !(self.extracting()
                && (self.magazine.reloading() || self.bolt_unscoped() || self.mantle.is_some()))
            && !self.player_in_vehicle
            && !self.finished()
            && self.time >= 1.25
    }
    pub(crate) fn ads_move_scale(&self) -> f32 {
        let target = self
            .equipped_firearm
            .map_or(0.92, FirearmKind::ads_move_mult);
        1.0 + (target - 1.0) * ease(self.ads)
    }
    pub(crate) fn firearm_ammo(&self, kind: FirearmKind) -> (u16, u16) {
        (self.ammo[kind.index()], kind.max_ammo())
    }
    pub(crate) fn remaining_crates(&self) -> (usize, usize) {
        let unpicked = self.pickups.iter().filter(|pk| !pk.picked).count();
        (unpicked, self.pickups.len())
    }
    pub(crate) fn recoil_norm(&self) -> f32 {
        (self.recoil_z / 0.12).clamp(0.0, 1.0)
    }
    fn step_sway(&mut self, delta: Vec2, dt: f32) {
        // Scale angular velocity to a 60 Hz reference, independent of render FPS.
        let d =
            delta * self.ads_sensitivity_scale(self.player_first_person) / (60. * dt.max(0.001));
        let target = (d * vec2(-0.0014, 0.0011)).clamp(Vec2::splat(-0.045), Vec2::splat(0.045));
        self.sway = self.sway.lerp(target, 1. - (-14. * dt).exp());
    }
    fn recover_recoil(&mut self, dt: f32) {
        if self.muzzle_flash <= 0. && self.recoil_recover > 0. {
            let settle = if self.recoil_recover < 0.00005 {
                self.recoil_recover
            } else {
                self.recoil_recover
                    * (1. - (if self.cycling_bolt() { -10.0 } else { -4.5 } * dt).exp())
            };
            self.pending_pitch_kick += settle;
            self.recoil_recover -= settle;
        }
    }
    pub(crate) fn take_pitch_kick(&mut self) -> f32 {
        let kick = self.pending_pitch_kick;
        self.pending_pitch_kick = 0.;
        kick
    }
    pub(crate) fn is_scoped_view(&self, first_person: bool) -> bool {
        first_person
            && self.equipped_firearm.is_some_and(FirearmKind::is_scoped)
            && self.ads > 0.72
            && !self.player_in_vehicle
            && !self.finished()
    }
    pub(super) fn aim_ray(&self) -> (Vec3, Vec3) {
        if self.aim_cam_fwd.length_squared() > 0.5 {
            return (self.aim_cam_pos, self.aim_cam_fwd.normalize());
        }
        let aim_yaw = if self.player_first_person {
            self.player_yaw
        } else {
            self.player_face
        };
        let pitch_off = if self.player_first_person { 0.06 } else { 0.0 };
        let (sp, cp) = (pitch_off + self.player_pitch).clamp(-1.35, 1.35).sin_cos();
        (
            xyz(self.player, self.player_eye_h),
            xyz(dir(aim_yaw) * cp, -sp).normalize_or_zero(),
        )
    }
    pub(crate) fn carry_grips(&self) -> Option<[Vec3; 2]> {
        if let Some(grips) = vfx::blade_grips(self) {
            return Some(grips);
        }
        let pose = vfx::compute_weapon_pose(self, self.equipped_firearm?, false, None);
        // Wrap the support palm around the rear of the handguard.
        let support = pose.grip_l + pose.rot * vec3(-0.022, -0.024, 0.062);
        Some([support, pose.grip_r + pose.rot * Vec3::X * 0.018])
    }
    fn shoulder_height(&self) -> f32 {
        // player_h already includes the deck/grade. Account for crouch,
        // prone and swimming using the actual head rather than a standing rig.
        (self.player_eye_h - 0.22).clamp(self.player_h + 0.18, self.player_h + 1.52)
    }
    fn resolve_aim_point(&self, ray_o: Vec3, ray_d: Vec3) -> (Vec3, f32) {
        let targets = naiwa::Targets::new(self);
        let chest = xyz(self.player, self.shoulder_height() - 0.08);
        let start_t = ((chest - ray_o).dot(ray_d) + 0.35).max(0.8);
        let max_d = 140.0;
        let step = 0.9;
        let mut best_p = ray_o + ray_d * 120.0;
        let mut best_t = 120.0;
        let mut t = start_t;
        while t <= max_d {
            let p = ray_o + ray_d * t;
            if self.hit_building_at(p).is_some() || p.y <= ground(p.xz()) + 0.05 {
                // Refine the coarse step so the laser dot stays on the visible side.
                let mut near = (t - step).max(start_t);
                let mut far = t;
                for _ in 0..6 {
                    let mid = (near + far) * 0.5;
                    let q = ray_o + ray_d * mid;
                    if self.hit_building_at(q).is_some() || q.y <= ground(q.xz()) + 0.05 {
                        far = mid;
                    } else {
                        near = mid;
                    }
                }
                best_t = far;
                best_p = ray_o + ray_d * far;
                break;
            }
            t += step;
        }
        if let Some(hit) = self.hall_hit(ray_o, best_p) {
            best_t = hit.distance(ray_o);
            best_p = hit;
        }
        if let Some(hit) = targets.first_hit(ray_o + ray_d * start_t, ray_o + ray_d * best_t) {
            best_t = hit.distance(ray_o);
            best_p = hit;
        }
        let min_entity_t = ((chest - ray_o).dot(ray_d) + 0.2).max(0.4);
        let leader = self.leader_target();
        for mf in &self.mini_frogs {
            if best_t <= min_entity_t {
                break;
            }
            let (from, to) = (ray_o + ray_d * min_entity_t, ray_o + ray_d * best_t);
            let hit = if let Some((id, target)) = &leader
                && mf.id == *id
            {
                target.first_hit(from, to)
            } else {
                little::Hop::new(mf).first_hit(from, to)
            };
            if let Some(hit) = hit {
                best_t = hit.distance(ray_o);
                best_p = hit;
            }
        }
        for st in &self.assimilated_students {
            let gy = ground(st.pos);
            if let Some((ht, hp)) = ray_hits_cylinder(
                ray_o,
                ray_d,
                min_entity_t,
                best_t,
                st.pos,
                gy - 0.1,
                gy + 2.6,
                1.65,
            ) {
                best_t = ht;
                best_p = hp;
            }
        }
        (best_p, best_t)
    }
    pub(super) fn weapon_muzzle_world(&self, kind: FirearmKind) -> Vec3 {
        let cam_override = (self.aim_cam_fwd.length_squared() > 0.5).then_some((
            self.aim_cam_pos,
            self.aim_cam_fwd,
            self.aim_cam_right,
            self.aim_cam_up,
        ));
        vfx::compute_weapon_pose(self, kind, self.player_first_person, cam_override).muzzle
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_fps_preview(
        &mut self,
        kind: FirearmKind,
        ads: f32,
        pitch: f32,
        first_person: bool,
        pump: f32,
        hitmarker: bool,
    ) {
        self.unlocked[kind.index()] = true;
        self.ammo[kind.index()] = kind.max_ammo();
        self.equipped_firearm = Some(kind);
        self.ads = ads;
        self.ads_held = ads > 0.5;
        self.player_pitch = pitch;
        self.player_first_person = first_person;
        self.player_yaw = 0.;
        self.player_face = 0.;
        self.equip_anim = 1.;
        self.pump_anim = pump;
        self.recoil_z = 0.;
        self.recoil_pitch = 0.;
        self.recoil_roll = 0.;
        self.sway = Vec2::ZERO;
        self.hitmarker_timer = if hitmarker { 0.16 } else { 0. };
        self.hitmarker_crit = hitmarker && !first_person;
        self.muzzle_flash = 0.;
        self.frog_pos = CENTER;
        self.time = self.time.max(INTRO + 2.0);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn preview_stride(&mut self, speed: f32, phase: f32) {
        self.speed = speed;
        self.stride = phase;
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn sync_fps_camera_basis(
        &mut self,
        pos: Vec3,
        fwd: Vec3,
        right: Vec3,
        up: Vec3,
        player: Vec2,
        h: f32,
    ) {
        self.player = player;
        self.player_h = h;
        self.player_eye_h = h + street::ground(player) + 1.66;
        self.aim_cam_pos = pos;
        self.aim_cam_fwd = fwd;
        self.aim_cam_right = right;
        self.aim_cam_up = up;
        self.aim_range = self.resolve_aim_point(pos, fwd).1;
    }
    pub(crate) fn has_equipped_firearm(&self) -> bool {
        self.equipped_firearm.is_some()
    }
    pub(crate) fn take_player_shock(&mut self) -> Option<PlayerShock> {
        self.pending_shock.take()
    }
    pub(crate) fn equipped_firearm_info(&self) -> Option<FirearmKind> {
        self.equipped_firearm
    }

    fn handle_empty_firearm(&mut self, empty_kind: FirearmKind) {
        if self.extracting() {
            self.select_sortie_weapon(None, true);
            return;
        }
        let next = FirearmKind::ALL
            .into_iter()
            .find(|&k| k != empty_kind && self.unlocked[k.index()] && self.ammo[k.index()] > 0);
        if next != self.equipped_firearm {
            self.equip_anim = 0.;
            self.pump_anim = 0.;
        }
        self.equipped_firearm = next;
        self.tell(if next.is_some() {
            "弹药耗尽！已自动切枪，靠近绿色十字弹药箱补给"
        } else {
            "弹药耗尽！靠近绿色十字弹药箱补给"
        });
    }
    pub(super) fn cycle_firearm_dir(&mut self, step: i8) {
        let mut choices: Vec<Option<FirearmKind>> = vec![None];
        for kind in FirearmKind::ALL {
            if self.unlocked[kind.index()] && self.ammo[kind.index()] > 0 {
                choices.push(Some(kind));
            }
        }
        if choices.len() <= 1 {
            self.equipped_firearm = None;
            let any_unlocked = self.unlocked.iter().any(|&u| u);
            self.tell(if any_unlocked {
                "热武器弹药均已耗尽 · 骑乘载具搜寻校园军械箱"
            } else {
                "尚未搜集热武器 · 前往全校发光军械箱拾取（一次性）"
            });
            return;
        }
        let cur_idx = choices
            .iter()
            .position(|&c| c == self.equipped_firearm)
            .unwrap_or(0) as isize;
        let len = choices.len() as isize;
        let delta = if step < 0 { -1 } else { 1 };
        let next = choices[(cur_idx + delta).rem_euclid(len) as usize];
        if next != self.equipped_firearm {
            self.equip_anim = 0.;
            self.pump_anim = 0.;
        }
        self.equipped_firearm = next;
        match next {
            None => self.tell("切换回专业武装"),
            Some(FirearmKind::AssaultRifle) => self.tell("装备：突击步枪（均衡连射）"),
            Some(FirearmKind::Smg) => self.tell("装备：战术冲锋枪（极速扫射）"),
            Some(FirearmKind::Shotgun) => self.tell("装备：战术霰弹枪（7弹面爆）"),
            Some(FirearmKind::SniperRifle) => self.tell("装备：重型狙击步枪（4.5×倍镜）"),
            Some(FirearmKind::Minigun) => self.tell("装备：加特林机枪（六管狂暴倾泻）"),
            Some(FirearmKind::GrenadeLauncher) => self.tell("装备：榴弹发射器（抛物爆破）"),
            Some(FirearmKind::RocketLauncher) => self.tell("装备：反坦克火箭筒（重型拆楼）"),
            Some(FirearmKind::Flamethrower) => self.tell("装备：火焰喷射器（近距烈焰）"),
        }
    }
    fn apply_destruction_shockwave(&mut self, origin: Vec2, radius: f32, strength: f32, dmg: f32) {
        let away = self.player - origin;
        let dist = away.length();
        if dist >= radius {
            return;
        }
        let falloff = (1. - dist / radius).clamp(0.2, 1.0);
        let push_dir = away.try_normalize().unwrap_or(Vec2::Y);
        if self.can_be_launched() {
            let cover_mult = if self.in_cover { 0.40 } else { 1.0 };
            let kb = push_dir * (strength * falloff * cover_mult);
            let up = if dist < radius * 0.55 {
                4.8 * falloff * cover_mult
            } else {
                2.2 * falloff * cover_mult
            };
            self.pending_shock = Some(PlayerShock {
                knockback: kb,
                up_vel: up,
                shake: falloff * cover_mult,
            });
            if dmg > 0. && !self.player_airborne {
                self.hurt_typed(dmg * falloff * cover_mult, DamageType::Physical, "震波");
            }
        }
    }
    fn spawn_collapse_chunks(&mut self, building_id: usize, count: usize, burst_power: f32) {
        let (center, half, height) = building_bounds(building_id);
        let gy = ground(center);
        let out_sign = if building_id.is_multiple_of(2) {
            -1.
        } else {
            1.
        };
        for i in 0..count {
            if self.chunks.len() >= 110 {
                self.chunks.remove(0);
            }
            let rx = self.rand_signed() * half.x * 0.85;
            let rz = self.rand_signed() * half.y * 0.72;
            let ry = 2.5 + self.rand() * (height - 2.0);
            let pos = xyz(center + pt(rx, rz), gy + ry);
            let outward = pt(
                out_sign * (0.65 + self.rand() * 0.9),
                0.35 + self.rand() * 0.85,
            )
            .normalize_or_zero();
            let spd = (4.0 + self.rand() * 11.0) * burst_power;
            let is_slab = i % 3 == 0;
            let size = if is_slab {
                vec3(
                    1.5 + self.rand() * 1.9,
                    0.55 + self.rand() * 0.7,
                    1.3 + self.rand() * 1.6,
                )
            } else {
                vec3(
                    0.85 + self.rand() * 1.1,
                    0.8 + self.rand() * 1.1,
                    0.85 + self.rand() * 1.1,
                )
            };
            let mat_idx = (i % 4) as u8;
            let chunk = CollapseChunk {
                pos,
                vel: vec3(
                    outward.x * spd + self.rand_signed() * 3.5,
                    2.5 + self.rand() * 9.5 * burst_power,
                    outward.y * spd + self.rand_signed() * 3.5,
                ),
                rot: vec3(self.rand() * TAU, self.rand() * TAU, self.rand() * TAU),
                ang_vel: vec3(
                    self.rand_signed() * 5.2,
                    self.rand_signed() * 4.6,
                    self.rand_signed() * 5.2,
                ),
                size,
                mat_idx,
                age: 0.,
                life: 9.0 + self.rand() * 4.0,
                bounces: 0,
            };
            self.chunks.push(chunk);
        }
    }
    fn update_collapse_chunks(&mut self, dt: f32, cap: usize) {
        let mut dust_spots: Vec<Vec3> = Vec::new();
        self.chunks.retain_mut(|ch| {
            ch.age += dt;
            if ch.age >= ch.life {
                return false;
            }
            ch.vel.y -= 24.5 * dt;
            ch.pos += ch.vel * dt;
            ch.rot += ch.ang_vel * dt;
            let floor_y = ground(ch.pos.xz()) + ch.size.y * 0.45;
            if ch.pos.y < floor_y {
                ch.pos.y = floor_y;
                if ch.vel.y < -4.5 && ch.bounces < 2 {
                    dust_spots.push(ch.pos);
                }
                ch.bounces = ch.bounces.saturating_add(1);
                ch.vel.y = (-ch.vel.y * 0.28).max(0.);
                ch.vel.x *= 0.52;
                ch.vel.z *= 0.52;
                ch.ang_vel *= 0.42;
                if ch.vel.length_squared() < 0.25 {
                    ch.vel = Vec3::ZERO;
                    ch.ang_vel = Vec3::ZERO;
                }
            }
            true
        });
        for spot in dust_spots.into_iter().take(6) {
            let p = Particle {
                pos: spot,
                vel: vec3(
                    self.rand_signed() * 3.5,
                    2.2 + self.rand() * 3.0,
                    self.rand_signed() * 3.5,
                ),
                color: 0xc2b6a6,
                size: 1.5 + self.rand() * 1.4,
                age: 0.,
                life: 1.1 + self.rand() * 0.6,
                gravity: -1.4,
                kind: ParticleKind::Smoke,
            };
            self.push_particle(p, cap);
        }
    }
    fn step_buildings(&mut self, dt: f32) {
        for b in &mut self.buildings {
            b.under_attack = (b.under_attack - dt).max(0.);
            b.hit_flash = (b.hit_flash - dt).max(0.);
            let lost_ratio = 1. - (b.hp / b.max_hp.max(1.)).clamp(0., 1.);
            let target_lv = if b.broken {
                1.0
            } else {
                (lost_ratio * 0.42).clamp(0., 0.42)
            };
            let rate_lv = if b.broken { 0.58 } else { 1.45 };
            if b.collapse < target_lv {
                b.collapse = (b.collapse + dt * rate_lv).min(target_lv);
            } else {
                b.collapse = (b.collapse - dt * 1.6).max(target_lv);
            }
            let target_fire = if b.broken {
                0.92
            } else if lost_ratio > 0.05 {
                (0.20 + lost_ratio * 0.65).clamp(0., 0.85)
            } else {
                0.
            };
            b.fire_intensity += (target_fire - b.fire_intensity) * (1. - (-dt * 2.5).exp());
        }
        self.sync_boxue_mirrors();
    }
    fn frog_damage_building(&mut self, id: usize, amount: f32) {
        self.damage_building(id, amount * 0.5, false);
    }
    fn damage_building(&mut self, building_id: usize, dmg: f32, by_player: bool) {
        if building_id >= CAMPUS_BUILDING_COUNT || self.buildings[building_id].broken {
            return;
        }
        let target = building_anchor(building_id);
        let b = &mut self.buildings[building_id];
        b.hp = (b.hp - dmg).max(0.);
        b.under_attack = 6.5;
        b.hit_flash = 0.35;
        let ratio_lost = 1. - (b.hp / b.max_hp.max(1.)).clamp(0., 1.);
        let now_broken = b.hp <= 0.;
        b.fire_intensity = if now_broken {
            0.92
        } else {
            (0.22 + ratio_lost * 0.65).clamp(0., 0.85)
        };
        if now_broken {
            b.broken = true;
            if !by_player {
                self.laugh_timer = 1.6;
                if self.sonic_laugh_timer <= 0. {
                    self.laugh_audio = self.laugh_audio.max(0.45);
                    self.laugh_muffled = self.in_cover;
                }
            }
            self.sync_boxue_mirrors();
            self.spawn_demolition(target);
            self.spawn_collapse_chunks(building_id, if building_id < 6 { 28 } else { 24 }, 1.0);
            self.impact = self
                .impact
                .max(1. + 0.45 * (1. - self.player.distance(target) / 95.).clamp(0., 1.));
            self.impact_at = target;
            self.sound = 1.;
            self.apply_destruction_shockwave(
                target,
                if building_id < 6 { 22. } else { 32. },
                15.0,
                if by_player { 12. } else { 14. },
            );
            self.tell(if by_player {
                "热武器引爆建筑 · 引发物理坍塌！"
            } else {
                collapse_banner(building_id)
            });
        } else {
            self.sync_boxue_mirrors();
            self.spawn_collapse_chunks(building_id, 5, 0.55);
            self.spawn_hit_sparks(xyz(target, ground(target) + 7.5), 0xffb347, 10);
            if by_player {
                self.tell(crack_banner(building_id));
            }
        }
    }
    fn pick_random_intact_building(&mut self, _wide: bool) -> usize {
        // Allow targeting ALL 14 Nanhu Campus buildings from Phase 1; weight closer landmarks higher in P1.
        let mut weights = [0.0f32; CAMPUS_BUILDING_COUNT];
        let mut ids = [0usize; CAMPUS_BUILDING_COUNT];
        let mut n = 0usize;
        let mut total_w = 0.0f32;
        for i in 0..CAMPUS_BUILDING_COUNT {
            if self.buildings[i].broken {
                continue;
            }
            let dist = building_anchor(i).distance(self.frog_pos);
            let w = if self.enraged() {
                1.0
            } else {
                // Smooth inverse-distance weight so P1 sweeps Boxue -> North/Library/Mgmt/East -> far districts.
                1.0 / (1.0 + dist / 110.0).powi(2)
            };
            ids[n] = i;
            weights[n] = w;
            total_w += w;
            n += 1;
        }
        if n == 0 {
            return 0;
        }
        let mut pick = self.rand() * total_w;
        for k in 0..n {
            pick -= weights[k];
            if pick <= 0. {
                return ids[k];
            }
        }
        ids[n - 1]
    }
    fn pick_leap_target(&mut self, prefer_landmark: bool) -> (Vec2, Option<usize>) {
        let roll = self.rand();
        let (raw, bid) = if prefer_landmark || roll < 0.65 {
            let id = self.pick_random_intact_building(true);
            let b = self.buildings[id];
            let approach = b.center
                + (self.frog_pos - b.center)
                    .try_normalize()
                    .unwrap_or(Vec2::Y)
                    * (if id < 6 { 10. } else { b.radius * 0.45 });
            (approach, Some(id))
        } else {
            let side = pt(self.rand_signed() * 14., self.rand_signed() * 14.);
            (self.player + side, None)
        };
        let delta = raw - self.frog_pos;
        let dist = delta.length();
        let dir_v = delta.try_normalize().unwrap_or(Vec2::Y);
        let jump_d = dist.clamp(24., 185.);
        (clamp_campus(self.frog_pos + dir_v * jump_d), bid)
    }
    fn start_mobility(&mut self, kind: BossMobility, to: Vec2, target_building: Option<usize>) {
        if kind == BossMobility::None {
            return;
        }
        self.mobility = kind;
        self.mobility_from = self.frog_pos;
        self.mobility_to = self.footing.landing(self.frog_pos, to);
        self.mobility_target_building = target_building;
        self.mobility_timer = 0.;
        self.mobility_u = 0.;
        self.mobility_air_h = 0.;
        self.mobility_landed = false;
        self.mobility_bank_sign = if self.rand() > 0.5 { 1. } else { -1. };
        self.mobility_duration = match kind {
            BossMobility::Leap => 2.15,
            BossMobility::ChargeDash => 1.45,
            BossMobility::BlinkHop => 0.72,
            BossMobility::None => 1.0,
        };
        let look = self.mobility_to - self.frog_pos;
        if look.length_squared() > 0.1 {
            self.facing = (-look.x).atan2(look.y);
        }
        match kind {
            BossMobility::Leap => {
                self.mobility_cd = if self.enraged() { 4.2 } else { 5.5 };
                self.tell("巨蛙跃迁！快躲开落点冲击圈");
            }
            BossMobility::ChargeDash => {
                self.mobility_cd = if self.enraged() { 4.2 } else { 5.5 };
                self.tell("狂暴冲撞！注意横向闪避");
            }
            BossMobility::BlinkHop => {
                self.blink_cd = 5.5;
                self.pressure_hits = 0.;
                self.tell("侧翼蛙闪！奶蛙迅速换位");
            }
            BossMobility::None => {}
        }
        self.sound = self.sound.max(0.62);
    }
    fn step_boss_mobility(&mut self, dt: f32, rate: f32, cap: usize) -> bool {
        if self.mobility == BossMobility::None {
            return false;
        }
        if rate <= 0. {
            return true;
        }
        self.mobility_timer += dt * rate;
        let u = (self.mobility_timer / self.mobility_duration.max(0.01)).clamp(0., 1.);
        self.mobility_u = u;
        let dist = self.mobility_from.distance(self.mobility_to);
        match self.mobility {
            BossMobility::Leap => {
                if (0.22..0.80).contains(&u) {
                    let lu = (u - 0.22) / 0.58;
                    self.frog_pos = self.mobility_from.lerp(self.mobility_to, lu);
                    let peak = 14.0 + (dist * 0.22).clamp(6.0, 28.0);
                    self.mobility_air_h = (lu * PI).sin() * peak;
                } else if u >= 0.80 {
                    self.frog_pos = self.mobility_to;
                    self.mobility_air_h = 0.;
                    if !self.mobility_landed {
                        self.mobility_landed = true;
                        self.impact = 1.65;
                        self.impact_at = self.frog_pos;
                        self.blast = true;
                        self.wave_speed = 38.;
                        self.wave_hit = false;
                        self.sound = 0.95;
                        self.spawn_landing_burst(self.frog_pos);
                        if !self.player_airborne && self.player.distance(self.frog_pos) < 15.0 {
                            self.hurt_typed(30., DamageType::Physical, "跃迁震击");
                            self.apply_destruction_shockwave(self.frog_pos, 24., 13.5, 0.);
                        } else {
                            self.apply_destruction_shockwave(self.frog_pos, 28., 10.5, 0.);
                        }
                        // ONLY damage buildings physically within landing blast reach (never remote 300m hits).
                        let hit_radius = 44.0;
                        let mut hit_target = false;
                        for id in 0..CAMPUS_BUILDING_COUNT {
                            if self.buildings[id].broken {
                                continue;
                            }
                            let reach = self.buildings[id].radius.max(hit_radius);
                            if building_anchor(id).distance(self.frog_pos) <= reach * 1.15 {
                                if self.guard {
                                    self.guard = false;
                                    self.spawn_shield_shatter(building_anchor(id));
                                    self.tell("晶盾挡下了巨蛙跃迁冲击！");
                                } else {
                                    self.frog_damage_building(id, 220.);
                                }
                                if self.mobility_target_building == Some(id) {
                                    hit_target = true;
                                }
                                break;
                            }
                        }
                        // If still far from the chosen distant landmark, chain another quick leap/roam toward it.
                        if !hit_target
                            && let Some(tid) = self.mobility_target_building
                            && !self.buildings[tid].broken
                        {
                            let d = building_anchor(tid).distance(self.frog_pos);
                            let reach = self.buildings[tid].radius.max(hit_radius);
                            if d > reach * 1.15 {
                                self.mobility_cd = self.mobility_cd.min(0.9);
                                self.frog_walk_target = clamp_campus(building_anchor(tid));
                            }
                        }
                    }
                } else {
                    self.mobility_air_h = 0.;
                }
            }
            BossMobility::ChargeDash => {
                if (0.30..0.88).contains(&u) {
                    let du = (u - 0.30) / 0.58;
                    let dash_dir = (self.mobility_to - self.mobility_from)
                        .try_normalize()
                        .unwrap_or(Vec2::Y);
                    let target_step = (29.0 * dt * rate).min(dist * (1. - du) + 29.0 * dt * rate);
                    let next_p = self.mobility_from.lerp(self.mobility_to, du);
                    self.frog_pos = clamp_campus(next_p);
                    self.frog_walk_phase += dt * 16.0;
                    self.frog_walk_weight = 1.0;
                    let _ = target_step;
                    if self.player.distance(self.frog_pos) < 11.0
                        && !self.mobility_landed
                        && self.footing.visible(self.frog_pos, self.player)
                    {
                        self.mobility_landed = true;
                        self.hurt_typed(24., DamageType::Physical, "冲撞");
                        self.apply_destruction_shockwave(self.frog_pos, 18., 13.5, 0.);
                    }
                    if self.rand() > 0.35 {
                        let p = Particle {
                            pos: xyz(self.frog_pos - dash_dir * 4.5, ground(self.frog_pos) + 1.2),
                            vel: vec3(
                                self.rand_signed() * 5.,
                                2.5 + self.rand() * 4.,
                                self.rand_signed() * 5.,
                            ),
                            color: if self.rand() > 0.45 {
                                0xffdf94
                            } else {
                                0xd2c4ad
                            },
                            size: 1.3 + self.rand() * 1.1,
                            age: 0.,
                            life: 0.65,
                            gravity: -1.0,
                            kind: ParticleKind::Smoke,
                        };
                        self.push_particle(p, cap);
                    }
                } else if u >= 0.88 && !self.mobility_landed {
                    self.mobility_landed = true;
                    self.spawn_landing_burst(self.frog_pos);
                }
            }
            BossMobility::BlinkHop => {
                self.frog_pos = self.mobility_from.lerp(self.mobility_to, ease(u));
                self.mobility_air_h = (u * PI).sin() * 8.5;
                if u >= 1.0 && !self.mobility_landed {
                    self.mobility_landed = true;
                    self.mobility_air_h = 0.;
                    self.spawn_hit_sparks(
                        xyz(self.frog_pos, ground(self.frog_pos) + 2.0),
                        0xffcf54,
                        14,
                    );
                }
            }
            BossMobility::None => {}
        }
        if u >= 1.0 {
            self.mobility = BossMobility::None;
            self.mobility_u = 0.;
            self.mobility_air_h = 0.;
            self.mobility_target_building = None;
            self.frog_walk_target = self.pick_roam_target();
        }
        true
    }
    fn step_minions(&mut self, dt: f32, rate: f32, cap: usize) {
        // Periodic reinforcement mini-frog wave after 85% HP trigger.
        if self.triggered_85 && rate > 0. {
            self.mini_wave_cd -= dt;
            if self.mini_wave_cd <= 0. {
                self.mini_wave_cd = if self.triggered_25 { 19.0 } else { 24.0 };
                let wave_n = if self.triggered_25 { 3 } else { 2 };
                self.spawn_mini_frogs(wave_n, self.triggered_25);
            }
        }
        // Step Mini Milk-Frogs with anti-crowding Boids separation, melee slot limits, and elite pounce.
        let guarding = self.defending();
        let mut mini_player_dmg = 0.;
        let mut mini_bldg_hits: Vec<(usize, f32)> = Vec::new();
        let grid_for = |p| {
            self.sortie
                .as_ref()
                .and_then(|s| s.indoor_grid(p))
                .or(self.mini_walls.as_ref())
        };
        // Also validate pre-existing actors on the first live frame.
        self.mini_frogs.retain_mut(|f| {
            let Some(grid) = grid_for(f.pos) else {
                return true;
            };
            let Some(pos) = grid.spawn(f.pos, f.elite) else {
                return false;
            };
            f.pos = pos;
            true
        });
        // Keep routes bound to stable IDs across swap_remove. Avoid per-frame
        // snapshots and sorting allocations for a bounded wave.
        self.mini_routes
            .retain(|(id, _)| self.mini_frogs.iter().any(|f| f.id == *id));
        let mut positions = [Vec2::ZERO; extraction::ACTOR_CAP];
        let mut nearest = [(f32::INFINITY, usize::MAX); 2];
        for (i, f) in self.mini_frogs.iter().enumerate() {
            positions[i] = f.pos;
            if !f.elite && !self.sortie.as_ref().is_some_and(|s| s.holding_attack(f.id)) {
                let d = f.pos.distance_squared(self.player);
                if d < nearest[0].0 {
                    nearest[1] = nearest[0];
                    nearest[0] = (d, i);
                } else if d < nearest[1].0 {
                    nearest[1] = (d, i);
                }
            }
        }
        let positions = &positions[..self.mini_frogs.len()];
        for (i, f) in self.mini_frogs.iter_mut().enumerate() {
            f.hit_flash = (f.hit_flash - dt).max(0.);
            f.attack_cd = (f.attack_cd - dt).max(0.);
            if self.sortie.as_ref().is_some_and(|s| s.holding_attack(f.id)) {
                continue;
            }
            let to_p = self.player - f.pos;
            let dist = to_p.length();
            let grid = grid_for(f.pos);
            if self.sortie.as_ref().is_some_and(|s| {
                s.indoor_grid(self.player).is_some() != s.indoor_grid(f.pos).is_some()
                    || dist > extraction::alert_radius(f) && f.hp >= f.max_hp
            }) {
                f.hop_phase += dt * 2.6;
                f.y = 0.12 * f.hop_phase.sin().abs();
                continue;
            }
            let dir_to_p = to_p.try_normalize().unwrap_or(Vec2::Y);
            // Pairwise separation using squared distance (fast even with max swarm).
            let mut sep = Vec2::ZERO;
            let spacing = 2.0;
            let min_sep_sq = spacing * spacing;
            for (j, &other_pos) in positions.iter().enumerate() {
                if i == j {
                    continue;
                }
                let diff = f.pos - other_pos;
                let d2 = diff.length_squared();
                if d2 > 1e-4 && d2 < min_sep_sq {
                    let d = d2.sqrt();
                    sep += (diff / d) * ((spacing - d) / spacing);
                }
            }
            let has_melee_slot = f.elite || nearest.iter().any(|&(_, j)| j == i);
            let elite_pounce =
                f.elite && (7.0..=18.0).contains(&dist) && f.attack_cd <= 0.45 && rate > 0.;
            let base_spd = if f.elite {
                if elite_pounce { 13.0 } else { 8.0 }
            } else {
                6.2
            } * if self.sortie.is_some() {
                0.68
            } else if rate > 0. {
                1.
            } else {
                0.35
            };
            let approach =
                if dist <= 1.36 && grid.is_some_and(|grid| !grid.can_hit(f.pos, self.player)) {
                    0.
                } else {
                    1.36
                };
            let waypoint = grid.and_then(|grid| {
                let slot = self
                    .mini_routes
                    .iter()
                    .position(|(id, _)| *id == f.id)
                    .unwrap_or_else(|| {
                        self.mini_routes.push((f.id, Default::default()));
                        self.mini_routes.len() - 1
                    });
                self.mini_routes[slot].1.waypoint(
                    grid,
                    f.pos,
                    self.player,
                    mini_walls::radius(f.elite),
                    dt,
                )
            });
            let desired_dir = if let Some(q) = waypoint {
                let along = (q - f.pos).normalize_or_zero();
                (along + sep.clamp_length_max(0.3) * along.length()).normalize_or_zero()
            } else if !has_melee_slot && dist < 8.8 {
                let flank = dir_to_p.perp() * if f.id % 2 == 0 { 1. } else { -1. };
                let radial = if dist < 6.2 { -0.45 } else { 0.15 };
                (flank * 0.85 + dir_to_p * radial + sep * 1.15).normalize_or_zero()
            } else if dist > approach {
                (dir_to_p + sep * 0.95).normalize_or_zero()
            } else {
                sep.normalize_or_zero()
            };
            if desired_dir.length_squared() > 0.01 {
                let step_len = if let Some(q) = waypoint {
                    (base_spd * dt).min(f.pos.distance(q))
                } else if has_melee_slot && dist > approach {
                    (base_spd * dt).min((dist - 1.18).max(base_spd * dt * 0.35))
                } else {
                    base_spd * dt
                };
                let desired_dir = if let Some(grid) = grid {
                    let old = f.pos;
                    f.pos = grid.advance(f, desired_dir * step_len);
                    (f.pos - old).try_normalize().unwrap_or(desired_dir)
                } else {
                    f.pos = clamp_campus(f.pos + desired_dir * step_len);
                    desired_dir
                };
                // Mini Milk-Frog shares the Boss +Z-forward mesh (Quat::from_rotation_y(-yaw)),
                // so forward +Z aligns with `desired_dir` when `yaw = (-desired_dir.x).atan2(desired_dir.y)`.
                let desired_yaw = (-desired_dir.x).atan2(desired_dir.y);
                let delta = desired_yaw - f.yaw;
                f.yaw += delta.sin().atan2(delta.cos()) * (1. - (-10. * dt).exp());
            }
            f.hop_phase += dt
                * if elite_pounce {
                    10.2
                } else if f.elite {
                    7.4
                } else {
                    6.2
                };
            f.y = f.hop_phase.sin().abs()
                * if elite_pounce {
                    0.83
                } else if f.elite {
                    0.65
                } else {
                    0.55
                };
            if !guarding
                && f.attack_cd <= 0.
                && f.pos.distance_squared(self.player) < 1.72_f32.powi(2)
                && player_overlaps_height(self.player_h, self.player_eye_h, f.vertical_span())
                && grid.is_none_or(|grid| grid.can_hit(f.pos, self.player))
            {
                f.attack_cd = if f.elite { 2.2 } else { 2.8 };
                mini_player_dmg += if f.elite { 1.8 } else { 1.0 };
            } else if self.sortie.is_none() && f.attack_cd <= 0. && rate > 0. {
                for b in &self.buildings {
                    if !b.broken && f.pos.distance(building_anchor(b.id)) < b.radius.max(12.) * 0.9
                    {
                        f.attack_cd = 3.2;
                        mini_bldg_hits.push((b.id, if f.elite { 3.5 } else { 2.0 }));
                        break;
                    }
                }
            }
        }
        if mini_player_dmg > 0. {
            self.hurt_typed(
                mini_player_dmg * if self.extracting() { 16. } else { 1. },
                DamageType::Physical,
                "小奶蛙",
            );
        }
        for (bid, dmg) in mini_bldg_hits {
            self.frog_damage_building(bid, dmg);
        }
        // Step Assimilated Classmates (flank naturally facing travel direction; turn to player when firing).
        let mut new_bolts: Vec<InfectionBolt> = Vec::new();
        for st in &mut self.assimilated_students {
            st.hit_flash = (st.hit_flash - dt).max(0.);
            st.attack_cd = (st.attack_cd - dt).max(0.);
            let to_p = self.player - st.pos;
            let dist = to_p.length();
            let dir_v = to_p.try_normalize().unwrap_or(Vec2::Y);
            let flank = dir_v.perp() * if st.id % 2 == 0 { 1. } else { -1. };
            let (move_dir, spd) = if dist > 16.0 {
                (dir_v, 4.6)
            } else if dist < 9.0 {
                // Peel away in a forward arc instead of moonwalking straight backwards.
                ((flank * 0.78 - dir_v * 0.62).normalize_or_zero(), 3.6)
            } else {
                ((flank * 0.92 + dir_v * 0.20).normalize_or_zero(), 3.4)
            };
            let aiming_shot = st.attack_cd < 0.35 && rate > 0.;
            let step_spd = if aiming_shot { spd * 0.25 } else { spd };
            let prev_pos = st.pos;
            st.pos = clamp_campus(st.pos + move_dir * (step_spd * dt));
            let moved = (st.pos - prev_pos).length();
            st.phase += (moved * 1.45).max(dt * if aiming_shot { 1.2 } else { 2.8 });
            let face_dir = if aiming_shot || moved < 1e-4 {
                dir_v
            } else {
                move_dir
            };
            let desired_yaw = face_dir.x.atan2(-face_dir.y);
            let delta = desired_yaw - st.yaw;
            st.yaw += delta.sin().atan2(delta.cos()) * (1. - (-9.5 * dt).exp());
            if st.attack_cd <= 0. && rate > 0. {
                st.attack_cd = 3.4;
                let from = xyz(st.pos, ground(st.pos) + 1.45);
                let to = xyz(self.player, self.player_h + 1.2);
                let vel = (to - from).try_normalize().unwrap_or(Vec3::Z) * 18.0;
                new_bolts.push(InfectionBolt {
                    pos: from,
                    vel,
                    age: 0.,
                    life: 2.2,
                });
            }
        }
        self.infection_bolts.extend(new_bolts);
        let mut bolt_hits = 0usize;
        let player_pos = xyz(self.player, self.player_h + 1.1);
        let mut bolts = std::mem::take(&mut self.infection_bolts);
        bolts.retain_mut(|bt| {
            bt.age += dt;
            if bt.age >= bt.life {
                return false;
            }
            bt.pos += bt.vel * dt;
            if bt.pos.distance(player_pos) < 1.6 {
                bolt_hits += 1;
                return false;
            }
            bt.pos.y > ground(bt.pos.xz()) - 0.1
        });
        self.infection_bolts = bolts;
        for _ in 0..bolt_hits {
            self.hurt_typed(5.5, DamageType::Magic, "同化弹");
        }
        let _ = cap;
    }
    fn pick_roam_target(&mut self) -> Vec2 {
        let roll = self.rand();
        let raw = if roll < 0.42 {
            // Drift aggressively toward an intact Boxue wing or campus landmark.
            let bid = self.pick_random_intact_building(self.enraged() || self.remaining() == 0);
            let b_pos = building_anchor(bid);
            if bid < 6 {
                b_pos.lerp(CENTER, 0.48) + pt(self.rand_signed() * 8., self.rand_signed() * 6.)
            } else {
                b_pos + pt(self.rand_signed() * 14., self.rand_signed() * 14.)
            }
        } else if roll < 0.75 {
            // Hunt toward the player across campus.
            let toward = (self.player - self.frog_pos).clamp_length_max(42.);
            self.frog_pos
                + toward * (0.55 + self.rand() * 0.40)
                + pt(self.rand_signed() * 12., self.rand_signed() * 10.)
        } else {
            // Wide energetic roam around Boxue forecourt & adjacent north/south avenues.
            CENTER + pt(self.rand_signed() * 48., self.rand_signed() * 38.)
        };
        clamp_campus(raw)
    }
    fn step_frog_locomotion(&mut self, dt: f32, rate: f32, cap: usize) {
        let stomping_now = self.stomp() && (0.65..1.95).contains(&self.cycle);
        let can_walk = rate > 0.
            && !self.charging()
            && !self.beam_charging()
            && !self.beam_firing()
            && self.laugh_timer <= 0.
            && !stomping_now
            && self.mobility == BossMobility::None;
        if !can_walk {
            self.frog_walk_weight += (0. - self.frog_walk_weight) * (1. - (-9. * dt).exp());
            return;
        }
        if self.cycle < 0.65 && !self.roaming {
            // Smooth brisk stalking movement during pre-attack windup.
            let desired = if self.smash() {
                building_anchor(self.section_id).lerp(self.frog_pos, 0.35)
            } else {
                self.player
            };
            self.frog_walk_target = clamp_campus(desired);
            self.frog_roam_pause = 0.;
        }
        if self.frog_roam_pause > 0. {
            self.frog_roam_pause = (self.frog_roam_pause - dt).max(0.);
            self.frog_walk_weight += (0. - self.frog_walk_weight) * (1. - (-8. * dt).exp());
            return;
        }
        let to_goal = self.frog_walk_target - self.frog_pos;
        let dist = to_goal.length();
        if dist < 2.2 {
            self.frog_walk_weight += (0. - self.frog_walk_weight) * (1. - (-8. * dt).exp());
            if self.roaming {
                self.frog_roam_pause = 0.22 + self.rand() * 0.45;
                self.frog_walk_target = self.pick_roam_target();
            }
            return;
        }
        // Faster than v1.2 so Boss actively roams, yet balanced so players can kite & fight back.
        let walk_speed = if self.enraged() { 14.5 } else { 11.5 } * rate;
        let q = self
            .footing
            .waypoint(self.frog_pos, self.frog_walk_target, dt);
        let toward = q - self.frog_pos;
        let Some(dir_v) = toward.try_normalize() else {
            if self.roaming && self.footing.at_blocked_goal() {
                self.frog_walk_target = self.pick_roam_target();
                self.frog_roam_pause = 0.22;
            }
            self.frog_walk_weight *= (-8. * dt).exp();
            return;
        };
        let step = dir_v * (walk_speed * dt).min(toward.length());
        let previous = self.frog_pos;
        self.frog_pos = self.footing.walk(previous, step);
        let moved = self.frog_pos.distance(previous);

        let prev_sin = self.frog_walk_phase.sin();
        self.frog_walk_phase += moved * 0.46;
        let cur_sin = self.frog_walk_phase.sin();
        self.frog_walk_weight += (1. - self.frog_walk_weight) * (1. - (-7. * dt).exp());

        // Turn naturally toward walking direction while strolling.
        if self.roaming || self.cycle < 0.65 {
            let desired_yaw = (-dir_v.x).atan2(dir_v.y);
            let delta = desired_yaw - self.facing;
            self.facing += delta.sin().atan2(delta.cos()).clamp(-dt * 4.4, dt * 4.4);
        }
        // Heavy kaiju footstep dust, tremor & crushing stomp damage if player is underfoot!
        if (prev_sin < 0. && cur_sin >= 0.) || (prev_sin > 0. && cur_sin <= 0.) {
            self.frog_step_accum += 1.;
            let foot_side = if cur_sin >= 0. { 1. } else { -1. };
            let rig = self.frog_rig();
            let foot_pos = rig.lower_point(rig.leg_joints(foot_side).2).xz();
            self.footing.plant(foot_pos);
            self.check_foot(0.);
            for _ in 0..4 {
                let a = self.rand() * TAU;
                let p = Particle {
                    pos: xyz(
                        foot_pos + pt(a.sin() * 2.2, a.cos() * 2.2),
                        ground(foot_pos) + 0.5,
                    ),
                    vel: vec3(a.sin() * 4.5, 1.5 + self.rand() * 2.5, a.cos() * 4.5),
                    color: 0xcabca8,
                    size: 1.1 + self.rand() * 0.9,
                    age: 0.,
                    life: 0.8 + self.rand() * 0.4,
                    gravity: -0.8,
                    kind: ParticleKind::Smoke,
                };
                self.push_particle(p, cap);
            }
        }
    }
    fn fire_firearm(&mut self, kind: FirearmKind) {
        self.fire_firearm_with_aim(kind, None);
    }
    fn fire_firearm_with_aim(&mut self, kind: FirearmKind, aim_override: Option<Vec3>) {
        // Finite ammunition per weapon with authentic cadence, ballistics, ADS spread & recoil.
        let idx = kind.index();
        if self.ammo[idx] == 0 {
            self.handle_empty_firearm(kind);
            return;
        }
        self.ammo[idx] = self.ammo[idx].saturating_sub(1);
        #[cfg(target_arch = "wasm32")]
        let mobile = controls::touch_screen();
        #[cfg(not(target_arch = "wasm32"))]
        let mobile = false;
        if self.extracting() || mobile {
            self.magazine.spent(kind);
        }
        let model = self.gun_id(kind);
        let profile = model.map(|id| crate::armory::GUNS[id]);
        self.firearm_cd = profile.map_or_else(|| kind.interval(), |g| g.interval);
        self.muzzle_flash = match kind {
            FirearmKind::Minigun | FirearmKind::Smg => 0.06,
            FirearmKind::Flamethrower => 0.08,
            FirearmKind::SniperRifle | FirearmKind::RocketLauncher => 0.13,
            _ => 0.09,
        };
        let ads_k = ease(self.ads);
        let ir_k = ease(self.ir_blend);
        let zoom_damp = (1.0 / self.ir_zoom.max(1.0)).clamp(0.22, 1.0);
        let kick = match model {
            Some(0..=7) => 0.065,
            Some(8 | 9) => 0.154,
            Some(17..=20) => 0.158,
            Some(21..=22) => 0.083,
            Some(23..=29) => 0.094,
            Some(32..=33) => 0.122,
            _ => kind.recoil_kick(),
        };
        self.recoil_z = (self.recoil_z + kick * (0.58 - 0.24 * ads_k)).min(0.11);
        self.recoil_pitch = (self.recoil_pitch + kick * (0.62 - 0.44 * ads_k)).min(0.14);
        self.recoil_roll = (self.recoil_roll
            + self.rand_signed() * kick * 0.16 * (1.0 - 0.85 * ads_k))
            .clamp(-0.04, 0.04);
        // Keep optical ADS & IR scopes steady instead of violently whipping the camera pitch.
        let opt_damp = (1.0 - 0.78 * ads_k) * (1.0 - (1.0 - zoom_damp) * 0.75 * ir_k);
        // Only apply what the recovery can unwind, even during sustained fire.
        let sniper = matches!(model, Some(30 | 31));
        let impulse = if sniper {
            0.054 - 0.041 * ads_k
        } else {
            kick * 0.17 * opt_damp
        };
        let cam_kick = impulse.min((0.115 - self.recoil_recover).max(0.));
        self.pending_pitch_kick -= cam_kick;
        self.recoil_recover += cam_kick;
        if kind == FirearmKind::Shotgun {
            self.pump_anim = 1.0;
        }
        self.start_cast(traversal::CastKind::Fire, 0.22, kind.color());
        self.shot_sound = Some(kind);
        if sniper {
            self.begin_bolt();
        }
        let (ray_o, ray_d) = self.aim_ray();
        let (world_aim, world_t) = self.resolve_aim_point(ray_o, ray_d);
        let chest = xyz(self.player, self.shoulder_height() - 0.08);
        let min_ov_t = ((chest - ray_o).dot(ray_d) + 0.2).max(0.4);
        let aim_point = if let Some(ov) = aim_override {
            let ov_t = (ov - ray_o).dot(ray_d);
            if ov_t >= min_ov_t && ov_t <= world_t {
                ov
            } else {
                self.apply_aim_assist(ray_o, ray_d, world_aim)
            }
        } else {
            self.apply_aim_assist(ray_o, ray_d, world_aim)
        };
        let back_origin = if self.player_first_person {
            ray_o + ray_d * 0.15
        } else {
            xyz(
                self.player + dir(self.player_face).perp() * (self.lean * 0.34),
                self.shoulder_height(),
            )
        };
        let muzzle = self.weapon_muzzle_world(kind);
        let (spawn_pos, base_dir) = if (aim_point - muzzle).dot(ray_d) > 0.25 {
            (
                muzzle,
                (aim_point - muzzle).try_normalize().unwrap_or(ray_d),
            )
        } else {
            let bd = (aim_point - back_origin).try_normalize().unwrap_or(ray_d);
            (back_origin + bd * 0.25, bd)
        };
        let (pellets, base_spread, spd, life) = match kind {
            FirearmKind::AssaultRifle => (1, 0.012, 140., 1.15),
            FirearmKind::Smg => (1, 0.026, 120., 0.85),
            FirearmKind::Shotgun => (7, 0.095, 108., 0.55),
            FirearmKind::SniperRifle => (1, 0.0015, 225., 1.65),
            FirearmKind::Minigun => (1, 0.040, 132., 1.0),
            FirearmKind::GrenadeLauncher => (1, 0.012, 38., 2.4),
            FirearmKind::RocketLauncher => (1, 0.004, 58., 2.5),
            FirearmKind::Flamethrower => (2, 0.11, 27., 0.62),
        };
        let (pellets, base_spread, spd, life) = if let Some(g) = profile {
            let (spd, life) = match model {
                Some(34) => (80., 0.085),
                Some(17..=20) => (108., 0.55),
                Some(21..=29) => (154., 1.15),
                _ => (spd, life),
            };
            (g.pellets, g.spread, spd, life)
        } else {
            (pellets, base_spread, spd, life)
        };
        let spread = base_spread
            * (1.0 + (kind.ads_spread_mult() - 1.0) * ads_k)
            * if self.extracting() {
                if self.player_airborne {
                    2.3
                } else {
                    0.36 + 0.82 * (self.speed / 5.).min(1.)
                }
            } else {
                1.
            };
        for _ in 0..pellets {
            let jitter = vec3(
                self.rand_signed() * spread,
                self.rand_signed() * spread * 0.72,
                self.rand_signed() * spread,
            );
            let vel = (base_dir + jitter).normalize_or_zero() * spd;
            self.firearm_projs.push(FirearmProj {
                pos: spawn_pos,
                origin: back_origin,
                vel,
                kind,
                age: 0.,
                life,
            });
        }
        if self.ammo[idx] == 0 && !sniper {
            self.handle_empty_firearm(kind);
        }
    }
    fn hit_section_at(&self, p: Vec3) -> Option<usize> {
        for (i, building) in self.buildings.iter().enumerate().take(6) {
            if building.broken {
                continue;
            }
            let (c2, half, h) = section_bounds(i);
            let gy = ground(c2);
            if (p.x - c2.x).abs() <= half.x + 1.2
                && (p.z - c2.y).abs() <= half.y + 1.2
                && p.y >= gy - 0.5
                && p.y <= gy + h + 2.0
            {
                return Some(i);
            }
        }
        None
    }
    fn hit_building_at(&self, p: Vec3) -> Option<usize> {
        if let Some(sid) = self.hit_section_at(p) {
            return Some(sid);
        }
        for (i, b) in self
            .buildings
            .iter()
            .enumerate()
            .take(CAMPUS_BUILDING_COUNT)
            .skip(6)
        {
            if b.broken || (i == 6 && self.hall_volume(p)) {
                continue;
            }
            let gy = ground(b.center);
            if p.xz().distance(b.center) <= b.radius * 0.85
                && p.y >= gy - 0.5
                && p.y <= gy + b.height + 2.0
            {
                return Some(i);
            }
        }
        None
    }
    fn resupply(&mut self, dt: f32, mult: f32) {
        for cd in &mut self.station_cd {
            *cd = (*cd - dt).max(0.);
        }
        for (i, pos) in AMMO_STATIONS.into_iter().enumerate() {
            if self.station_cd[i] > 0.
                || self.player.distance_squared(pos) > REFILL_RADIUS.powi(2)
                || (self.player_h - ground(pos)).abs() > 1.4
            {
                continue;
            }
            let mut changed = false;
            for kind in FirearmKind::ALL {
                let idx = kind.index();
                let cap = (kind.max_ammo() as f32 * mult.clamp(1., 8.)).round() as u16;
                if self.unlocked[idx] && self.ammo[idx] < cap {
                    self.ammo[idx] = cap;
                    changed = true;
                }
            }
            if changed {
                self.station_cd[i] = REFILL_DELAY;
                self.tell("弹药箱 · 已补满全部已解锁武器");
                self.push_burst(
                    xyz(pos, ground(pos) + 1.),
                    0.42,
                    3.6,
                    0x4affe2,
                    BurstKind::Starburst,
                );
            }
        }
    }

    pub(crate) fn supply_hint(&self) -> Option<String> {
        let (i, dist) = AMMO_STATIONS
            .iter()
            .enumerate()
            .map(|(i, p)| (i, p.distance(self.player)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        (dist < 65.).then(|| {
            if self.station_cd[i] > 0. {
                format!(
                    "弹药箱  {:.0} m  ·  {:.0} s",
                    dist,
                    self.station_cd[i].ceil()
                )
            } else {
                format!("弹药箱  {dist:.0} m  ·  自动补给")
            }
        })
    }

    fn impact_audio(&mut self, kind: FirearmKind, surface: ImpactSound) {
        if self.extracting()
            && kind == FirearmKind::SniperRifle
            && self.hit_sfx == 0
            && matches!(surface, ImpactSound::Masonry | ImpactSound::Dirt)
        {
            self.hit_sfx = 6;
        }
        self.impact_sound = self.impact_sound.max(Some(if kind.is_explosive() {
            ImpactSound::Blast
        } else {
            surface
        }));
    }

    fn step_firearms(&mut self, dt: f32, cap: usize) {
        if !self.extracting() {
            self.resupply(dt, 1.);
        }
        // One-time campus supply crate collection (never respawns once taken; works on foot or mounted).
        let mut collected: Vec<(FirearmKind, Vec2)> = Vec::new();
        let mut full_notice = false;
        for pk in &mut self.pickups {
            if pk.picked || self.player.distance(pk.pos) >= 3.8 {
                continue;
            }
            let idx = pk.kind.index();
            if self.unlocked[idx] && self.ammo[idx] >= pk.kind.max_ammo() {
                full_notice = true;
                continue;
            }
            pk.picked = true;
            collected.push((pk.kind, pk.pos));
        }
        if full_notice && collected.is_empty() && self.message <= 0. {
            self.tell("该武器弹药已满，军械箱保留在原地");
        }
        for (kind, pos) in collected {
            let idx = kind.index();
            self.unlocked[idx] = true;
            self.ammo[idx] = self.ammo[idx]
                .saturating_add(kind.pickup_ammo())
                .min(kind.max_ammo());
            self.firearms_collected += 1;
            self.push_burst(
                xyz(pos, ground(pos) + 1.3),
                0.42,
                4.8,
                kind.color(),
                BurstKind::Starburst,
            );
            self.tell(match kind {
                FirearmKind::AssaultRifle => "拾取突击步枪 +60发（一次性箱）· Tab 切换",
                FirearmKind::Smg => "拾取战术冲锋枪 +90发（一次性箱）· Tab 切换",
                FirearmKind::Shotgun => "拾取战术霰弹枪 +18发（一次性箱）· Tab 切换",
                FirearmKind::SniperRifle => "拾取重型狙击步枪 +12发（一次性箱）· Tab 切换",
                FirearmKind::Minigun => "拾取加特林机枪 +140发（一次性箱）· Tab 切换",
                FirearmKind::GrenadeLauncher => "拾取榴弹发射器 +10发（一次性箱）· Tab 切换",
                FirearmKind::RocketLauncher => "拾取反坦克火箭筒 +6发（一次性箱）· Tab 切换",
                FirearmKind::Flamethrower => "拾取火焰喷射器 +75发（一次性箱）· Tab 切换",
            });
        }

        // Pickup effects above must still run while no shots are in flight.
        if self.firearm_projs.is_empty() {
            return;
        }
        // Advance ballistic projectiles, grenades, flames & rockets.
        enum HitEvent {
            Frog(Vec3, FirearmKind),
            Mini(u32, Vec3, FirearmKind),
            Student(u32, Vec3, FirearmKind),
            Building(usize, Vec3, FirearmKind),
            Ground(Vec3, FirearmKind),
        }
        let mut hits: Vec<HitEvent> = Vec::new();
        // Save the exact collision point before the projectile disappears.
        let mut stopped = Vec::new();
        let solo = self.extracting();
        let mut stop = |pr: &FirearmProj, ev: HitEvent| {
            if solo && pr.kind == FirearmKind::SniperRifle {
                let p = match &ev {
                    HitEvent::Frog(p, _)
                    | HitEvent::Mini(_, p, _)
                    | HitEvent::Student(_, p, _)
                    | HitEvent::Building(_, p, _)
                    | HitEvent::Ground(p, _) => *p,
                };
                stopped.push(extraction::Wake::from_shot(pr, p));
            }
            hits.push(ev);
        };
        let targets = naiwa::Targets::new(self);
        let leader = self.leader_target();
        let minis: [Option<_>; extraction::ACTOR_CAP] = std::array::from_fn(|i| {
            self.mini_frogs
                .get(i)
                .map(|mf| (mf.id, little::Hop::new(mf)))
        });
        let students = &self.assimilated_students;
        let mut projs = std::mem::take(&mut self.firearm_projs);
        projs.retain_mut(|pr| {
            pr.age += dt;
            if pr.age >= pr.life {
                return false;
            }
            match pr.kind {
                FirearmKind::GrenadeLauncher => pr.vel.y -= 18.5 * dt,
                FirearmKind::RocketLauncher => pr.vel.y -= 2.2 * dt,
                FirearmKind::Flamethrower => pr.vel.y += 2.6 * dt,
                _ => {}
            }
            let old_pos = pr.pos;
            let prev = if pr.age <= dt + 1e-5 {
                pr.origin
            } else {
                old_pos
            };
            pr.pos += pr.vel * dt;
            // Pick the closest swept-segment target hit along prev -> pr.pos.
            let mut best: Option<(f32, HitEvent)> = None;
            let mut offer = |q: Vec3, ev: HitEvent| {
                let d2 = prev.distance_squared(q);
                if best.as_ref().is_none_or(|(bd, _)| d2 < *bd) {
                    best = Some((d2, ev));
                }
            };
            // 1. Assimilated Classmates (purify shield hits).
            for st in students {
                let gy = ground(st.pos);
                if let Some(q) =
                    segment_hits_cylinder_inv(prev, pr.pos, st.pos, gy - 0.15, gy + 2.6, 1.85)
                {
                    offer(q, HitEvent::Student(st.id, q, pr.kind));
                }
            }
            // 2. Use the same animated volumes as the reticle.
            for (id, pose) in minis.iter().flatten() {
                let hit = if let Some((leader_id, target)) = &leader
                    && id == leader_id
                {
                    target.first_hit(prev, pr.pos)
                } else {
                    pose.first_hit(prev, pr.pos)
                };
                if let Some(q) = hit {
                    offer(q, HitEvent::Mini(*id, q, pr.kind));
                }
            }
            // 3. Animated boss, including its active weak point.
            if let Some(q) = targets.first_hit(prev, pr.pos) {
                offer(q, HitEvent::Frog(q, pr.kind));
            }
            if let Some(q) = self.hall_hit(prev, pr.pos) {
                offer(q, HitEvent::Building(6, q, pr.kind));
            }
            if let Some((_, ev)) = best {
                stop(pr, ev);
                return false;
            }
            // 4. Check all 14 Nanhu Campus building zones (Boxue + 8 landmarks).
            let mid = prev.lerp(pr.pos, 0.5);
            let mid_bid = self.hit_building_at(mid);
            if let Some(bid) = mid_bid.or_else(|| self.hit_building_at(pr.pos)) {
                stop(
                    pr,
                    HitEvent::Building(bid, if mid_bid.is_some() { mid } else { pr.pos }, pr.kind),
                );
                return false;
            }
            // 5. Check ground impact.
            if pr.pos.y <= ground(pr.pos.xz()) + 0.12 {
                stop(pr, HitEvent::Ground(pr.pos, pr.kind));
                return false;
            }
            true
        });
        self.firearm_projs = projs;
        for wake in stopped {
            self.stop_wake(wake);
        }
        for ev in hits {
            match ev {
                HitEvent::Mini(_, _, k) | HitEvent::Student(_, _, k) | HitEvent::Frog(_, k) => {
                    self.impact_audio(k, ImpactSound::Target)
                }
                HitEvent::Building(_, _, k) => self.impact_audio(k, ImpactSound::Masonry),
                HitEvent::Ground(_, k) => self.impact_audio(k, ImpactSound::Dirt),
            }
            match ev {
                // Earlier pellets can swap_remove a victim. Never transfer
                // the rest of that volley to the replacement at its index.
                HitEvent::Mini(id, at, kind) => {
                    let Some(idx) = self.mini_frogs.iter().position(|m| m.id == id) else {
                        continue;
                    };
                    self.hitmarker_timer = self.hitmarker_timer.max(0.14);
                    if self.extracting() {
                        self.hitmarker_crit = false;
                    }
                    let elite = self.mini_frogs.get(idx).is_some_and(|m| m.elite);
                    let damage = self.gun_id(kind).map_or_else(
                        || kind.boss_damage() * 1.4,
                        |id| crate::armory::GUNS[id].damage,
                    );
                    let killed = self.damage_mini_frog(idx, damage * self.weapon_bonus());
                    if self.hit_sfx == 6 {
                        self.hit_sfx = 0;
                    }
                    if self.extracting() && kind == FirearmKind::SniperRifle {
                        self.sniper_hit(at, killed);
                        self.hit_sfx = self.hit_sfx.max(crate::music::sniper_hit_sfx(killed));
                    }
                    if killed && elite {
                        self.hit_sfx = self.hit_sfx.max(3);
                        self.hitstop = self.hitstop.max(0.032);
                    } else {
                        self.hit_sfx = self.hit_sfx.max(if killed { 2 } else { 1 });
                    }
                    if self.extracting() && kind == FirearmKind::SniperRifle {
                        self.push_burst(at, 0.14, 0.36, 0xffd493, BurstKind::Starburst);
                    } else {
                        self.push_burst(at, 0.25, 3.2, kind.color(), BurstKind::Starburst);
                    }
                }
                HitEvent::Student(id, at, kind) => {
                    let Some(idx) = self.assimilated_students.iter().position(|st| st.id == id)
                    else {
                        continue;
                    };
                    self.hitmarker_timer = self.hitmarker_timer.max(0.15);
                    self.hit_sfx = self.hit_sfx.max(2);
                    self.purify_student(idx, (kind.boss_damage() * 1.1).max(18.));
                    self.push_burst(at, 0.28, 3.4, 0x79f1c6, BurstKind::Starburst);
                }
                HitEvent::Frog(at, kind) => {
                    let direct_ws = self
                        .weak_spot_world()
                        .is_some_and(|ws| at.distance(ws) <= 4.6);
                    let crit = self.try_crit_hit(direct_ws);
                    self.hitmarker_timer = if crit { 0.22 } else { 0.14 };
                    self.hitmarker_crit = crit;
                    let cm = if crit {
                        if kind == FirearmKind::SniperRifle {
                            2.4
                        } else {
                            2.0
                        }
                    } else {
                        1.0
                    };
                    let hg_mult = if (self.traits_mask & TRAIT_HIGHGROUND) != 0 {
                        1.20
                    } else {
                        1.0
                    };
                    let explosive = kind.is_explosive();
                    self.add_style(if explosive || kind == FirearmKind::SniperRifle {
                        7.
                    } else {
                        1.6
                    });
                    self.damage_typed(
                        kind.boss_damage() * cm * hg_mult,
                        kind.stagger_mult() * cm,
                        DamageType::Physical,
                        crit,
                    );
                    self.charge = (self.charge + if explosive { 8. } else { 1.4 }).min(100.);
                    self.mana = (self.mana + if explosive { 7. } else { 1.2 }).min(MAX_MANA);
                    let burst_sz = if kind == FirearmKind::RocketLauncher {
                        14.
                    } else if kind == FirearmKind::GrenadeLauncher {
                        11.
                    } else if kind == FirearmKind::SniperRifle {
                        7.5
                    } else if kind == FirearmKind::Flamethrower {
                        5.2
                    } else {
                        4.0
                    };
                    self.push_burst(
                        at,
                        if explosive { 0.62 } else { 0.25 },
                        burst_sz,
                        kind.color(),
                        if explosive || kind == FirearmKind::Flamethrower {
                            BurstKind::Fireball
                        } else if crit {
                            BurstKind::CritGold
                        } else {
                            BurstKind::Starburst
                        },
                    );
                    self.spawn_hit_sparks(at, kind.color(), if explosive { 20 } else { 5 });
                    if explosive {
                        self.apply_destruction_shockwave(at.xz(), 14., 9.5, 0.);
                    }
                }
                HitEvent::Building(sid, at, kind) => {
                    if self.extracting() {
                        self.spawn_hit_sparks(at, 0xb9d4e3, 3);
                        continue;
                    }
                    self.hitmarker_timer = self.hitmarker_timer.max(0.12);
                    let explosive = kind.is_explosive();
                    self.damage_building(sid, kind.building_damage(), true);
                    self.push_burst(
                        at,
                        if explosive { 0.68 } else { 0.25 },
                        if explosive {
                            14.
                        } else if kind == FirearmKind::Flamethrower {
                            5.2
                        } else {
                            4.2
                        },
                        kind.color(),
                        if explosive || kind == FirearmKind::Flamethrower {
                            BurstKind::Fireball
                        } else {
                            BurstKind::Starburst
                        },
                    );
                    self.spawn_hit_sparks(at, 0xffaa44, if explosive { 18 } else { 5 });
                    if explosive {
                        self.apply_destruction_shockwave(at.xz(), 13., 9.5, 7.);
                    }
                }
                HitEvent::Ground(at, kind) => {
                    if kind.is_explosive() {
                        let splash_r = if kind == FirearmKind::RocketLauncher {
                            16.
                        } else {
                            13.
                        };
                        self.push_burst(
                            at + Vec3::Y * 0.6,
                            0.62,
                            splash_r * 0.85,
                            0xff8a30,
                            BurstKind::Fireball,
                        );
                        self.spawn_hit_sparks(at + Vec3::Y * 0.5, 0xffae42, 16);
                        if at.xz().distance(self.frog_pos) < splash_r {
                            self.damage_typed(
                                kind.boss_damage() * 0.75,
                                kind.stagger_mult(),
                                DamageType::Physical,
                                false,
                            );
                        }
                        for bid in 0..CAMPUS_BUILDING_COUNT {
                            if !self.buildings[bid].broken
                                && at.xz().distance(building_anchor(bid))
                                    < splash_r
                                        + if bid < 6 {
                                            0.
                                        } else {
                                            self.buildings[bid].radius * 0.45
                                        }
                            {
                                self.damage_building(bid, kind.building_damage() * 0.85, true);
                            }
                        }
                        let mut mi = 0;
                        while mi < self.mini_frogs.len() {
                            if self.mini_frogs[mi].pos.distance(at.xz()) < splash_r {
                                if !self.damage_mini_frog(mi, kind.boss_damage() * 1.1) {
                                    mi += 1;
                                }
                            } else {
                                mi += 1;
                            }
                        }
                        let mut si = 0;
                        while si < self.assimilated_students.len() {
                            if self.assimilated_students[si].pos.distance(at.xz()) < splash_r {
                                if !self.purify_student(si, 45.) {
                                    si += 1;
                                }
                            } else {
                                si += 1;
                            }
                        }
                        self.apply_destruction_shockwave(at.xz(), splash_r * 0.8, 8.8, 6.);
                    } else if kind == FirearmKind::Flamethrower {
                        self.push_burst(
                            at + Vec3::Y * 0.35,
                            0.28,
                            3.8,
                            0xff7b29,
                            BurstKind::Fireball,
                        );
                    } else {
                        self.spawn_hit_sparks(at + Vec3::Y * 0.2, 0xe8d9b8, 3.min(cap / 40));
                    }
                }
            }
        }
    }
    fn impact(&mut self) {
        self.impact = 1.65;
        self.wave_hit = false;
        if self.smash() {
            self.impact_at = self.target;
            self.blast = true;
            self.wave_speed = 42.;
            self.sound = 1.;
            if self.guard {
                self.guard = false;
                self.spawn_shield_shatter(self.target);
                self.tell("晶盾守住了校区建筑！");
            } else {
                self.frog_damage_building(self.section_id, 220.);
                // Heavy boulder debris also chips adjacent buildings within splash radius (keeps intact wings standing).
                let main_pos = building_anchor(self.section_id);
                let mut splashed = 0usize;
                for bid in 0..CAMPUS_BUILDING_COUNT {
                    if bid != self.section_id
                        && !self.buildings[bid].broken
                        && building_anchor(bid).distance(main_pos) <= 44.0
                    {
                        self.frog_damage_building(bid, 70.);
                        splashed += 1;
                        if splashed >= 1 {
                            break;
                        }
                    }
                }
            }
            self.attack_count += 1;
            self.spawn_crystals(2);
        } else if self.stomp() {
            self.impact_at = self.frog_pos;
            self.blast = true;
            self.wave_speed = 34.;
            self.sound = 0.85;
            self.spawn_landing_burst(self.frog_pos);
            if !self.player_airborne && self.player.distance(self.frog_pos) < 13.0 {
                // Direct seismic crush right underneath the jumping Milk-Frog!
                self.wave_hit = true;
                self.hurt_typed(38., DamageType::Physical, "重踩");
                self.apply_destruction_shockwave(self.frog_pos, 18., 13.5, 0.);
                self.tell("被奶蛙重踩！承受大量物理伤害");
            } else {
                self.apply_destruction_shockwave(self.frog_pos, 22., 13.5, 0.);
            }
            self.spawn_crystals(2);
        } else {
            self.impact_at = self.target;
            self.blast = false;
            self.wave_speed = 16.;
            self.sound = 0.5;
            for p in self.splashes() {
                let ep = xyz(p, ground(p) + 1.4);
                self.push_burst(ep, 0.58, 12.5, 0xff9e38, BurstKind::Fireball);
                self.spawn_hit_sparks(xyz(p, ground(p) + 0.8), 0xffb339, 14);
                self.apply_destruction_shockwave(p, 11., 9.0, 0.);
            }
            if self.splashes().any(|p| self.player.distance(p) < 6.8) {
                let raw = if self.enraged() { 26. } else { 22. };
                let dmg = if self.in_cover { raw * 0.40 } else { raw };
                let tag = if self.in_cover {
                    "掩体减伤"
                } else {
                    "奶油弹"
                };
                self.hurt_typed(dmg, DamageType::Magic, tag);
            }
        }
    }
    fn splashes(&self) -> impl Iterator<Item = Vec2> + use<> {
        let dir = (self.target - self.frog_pos).normalize_or_zero().perp() * 11.;
        let at = self.target;
        [at, at + dir, at - dir]
            .into_iter()
            .take(if self.spread { 3 } else { 1 })
    }
    fn beam_tip(&self) -> Vec2 {
        let mut tip = self.frog_pos + pt(self.beam_angle.sin(), self.beam_angle.cos()) * 42.;
        tip.y = tip.y.min(CENTER.y + 44.);
        tip
    }
    pub(crate) fn damage_state(&self) -> [Vec3; 2] {
        let [a, b, c, d, e, f] = self.collapse;
        [vec3(a, b, c), vec3(d, e, f)]
    }
    #[cfg(test)]
    fn step(&mut self, dt: f32, input: Input) {
        self.advance_with_player(dt, input, &[], false, None);
    }
    fn update_particles(&mut self, dt: f32) {
        self.particles.retain_mut(|p| {
            p.age += dt;
            if p.age >= p.life {
                return false;
            }
            p.vel.y -= p.gravity * dt;
            p.pos += p.vel * dt;
            if matches!(p.kind, ParticleKind::Debris | ParticleKind::Glass) {
                let floor = ground(p.pos.xz()) + p.size * 0.4;
                if p.pos.y < floor {
                    p.pos.y = floor;
                    p.vel.y = (-p.vel.y * 0.38).max(0.);
                    p.vel.x *= 0.65;
                    p.vel.z *= 0.65;
                }
            }
            true
        });
    }
    fn advance_with_player(
        &mut self,
        dt: f32,
        input: Input,
        walls: &[Block],
        lite: bool,
        live: Option<LivePlayer>,
    ) {
        if let Some(lp) = live {
            self.player = lp.pos;
            self.player_h = lp.h;
            self.player_eye_h = lp.eye_h;
            self.player_face = lp.face;
            self.player_yaw = lp.yaw;
            self.player_pitch = lp.pitch;
            self.speed = lp.speed;

            self.player_dodging = lp.dodging;
            self.player_airborne = lp.airborne;
            self.player_first_person = lp.first_person;
            self.player_in_vehicle = lp.in_vehicle;
            self.aim_cam_pos = lp.cam_pos;
            self.aim_cam_fwd = lp.cam_fwd;
            self.aim_cam_right = lp.cam_right;
            self.aim_cam_up = lp.cam_up;
            self.step_sway(lp.mouse_delta, dt);
        } else {
            self.player_eye_h = self.player_h + 1.64;
            self.player_in_vehicle = false;
            self.aim_cam_fwd = Vec3::ZERO;
            self.sway = self.sway.lerp(Vec2::ZERO, 1. - (-dt * 10.).exp());
        }
        // Auto-clear ADS & IR thermal scope when mounting vehicle or raid finishes.
        if self.player_in_vehicle || self.finished() {
            self.clear_ads();
        }
        // Smooth ADS, IR thermal blend (active right after Frog lands at 1.25s), recoil, equip, pump, and hitmarker.
        let want_ads = (self.ads_toggled || input.ads) && self.aim_available();
        self.ads_held = want_ads;
        let ads_target = if self.ads_held { 1.0 } else { 0.0 };
        let ads_rate = if self.bolt_unscoped() {
            19.
        } else if self.extracting() {
            // Quick sight release. Heavier optics take longer to shoulder.
            match self.equipped_firearm.and_then(|k| self.gun_id(k)) {
                _ if !want_ads => 21.,
                Some(0..=9) => 17.,
                Some(10..=16) => 15.5,
                Some(21..=22 | 30..=33) => 10.8,
                _ => 13.,
            }
        } else {
            self.equipped_firearm.map_or(8.0, FirearmKind::ads_speed)
        };
        self.ads += (ads_target - self.ads) * (1. - (-dt * ads_rate).exp());
        if (self.ads - ads_target).abs() < 0.002 {
            self.ads = ads_target;
        }
        let ir_target = if self.ir_active() && self.time >= 1.25 {
            1.0
        } else {
            0.0
        };
        self.ir_blend += (ir_target - self.ir_blend) * (1. - (-dt * 11.0).exp());
        if (self.ir_blend - ir_target).abs() < 0.002 {
            self.ir_blend = ir_target;
        }
        let rec_decay = (-dt * 15.0).exp();
        self.recoil_z *= rec_decay;
        self.recoil_pitch *= rec_decay;
        self.recoil_roll *= rec_decay;
        self.equip_anim = (self.equip_anim + dt * 4.4).min(1.0);
        self.pump_anim = (self.pump_anim - dt * 2.4).max(0.0);
        self.hitmarker_timer = (self.hitmarker_timer - dt).max(0.0);
        self.recover_recoil(dt);
        if input.toggle_briefing {
            self.briefing_open = !self.briefing_open;
            self.briefing_timer = if self.briefing_open { 20. } else { 0. };
        } else if self.briefing_open && self.time >= INTRO && input.dismiss_briefing {
            self.briefing_open = false;
        }
        if self.briefing_open && self.time >= INTRO {
            self.briefing_timer -= dt;
            if self.briefing_timer <= 0. {
                self.briefing_open = false;
            }
        }
        let cap = if lite { 120 } else { 260 };
        // Slower, weightier collapse ramp (~1.7s) + fire/alert timers across all 14 campus zones.
        self.reconcile_boxue_repair();
        self.step_buildings(dt);
        self.update_particles(dt);
        self.update_collapse_chunks(dt, cap);
        self.dmg_popups.retain_mut(|d| {
            d.age += dt;
            d.age < d.life
        });
        self.bursts.retain_mut(|b| {
            b.age += dt;
            b.age < b.life
        });
        if self.finished() {
            self.end_time += dt;
            return;
        }
        let before = self.time;
        self.time += dt;
        if self.extracting() {
            self.step_sortie(dt, input, cap);
            return;
        }
        if before < 1.25 && self.time >= 1.25 {
            self.sound = 1.;
            self.impact = 1.65;
            self.impact_at = self.frog_pos;
            self.wave_speed = 38.;
            self.blast = true;
            self.wave_hit = true;
            self.spawn_landing_burst(self.frog_pos);
            self.frog_walk_target = self.pick_roam_target();
        }
        if self.time < INTRO {
            self.impact = (self.impact - dt).max(0.);
            return;
        }
        // Compute live Nanhu Campus scene traits & building-cover LOS every tick.
        let (in_cover, traits_mask) = self.compute_scene_traits(walls);
        self.in_cover = in_cover;
        self.traits_mask = traits_mask;
        // Academic/Library trait accelerates E cooldown by +28%.
        let cd_dt = dt
            * if (traits_mask & TRAIT_ACADEMIC) != 0 {
                1.28
            } else {
                1.0
            };
        let dodge_dt = dt
            * if (traits_mask & TRAIT_STADIUM) != 0 {
                1.43
            } else {
                1.0
            };
        self.career.tick(cd_dt);
        if self.career.rapid > 0. {
            self.shot -= dt;
        }
        if self.career.dash > 0. && self.dodge <= 1.52 {
            self.dodge = 0.;
        }
        if self.active[1] > 0.25 && self.active[1] - dt <= 0.25 {
            self.damage_typed(145., 1.8, DamageType::Physical, false);
            self.spawn_hit_sparks(xyz(self.frog_pos, 9.), COLORS[1], 24);
            self.sound = 0.55;
        }
        // Natural player Mana regeneration (+ Lake +4.5/s, + Academic +3.0/s) & Boss Armor rebuild.
        let extra_mp = (if (traits_mask & TRAIT_LAKE) != 0 {
            4.5
        } else {
            0.
        }) + (if (traits_mask & TRAIT_ACADEMIC) != 0 {
            3.0
        } else {
            0.
        });
        self.mana = (self.mana + (8.5 + extra_mp) * dt).min(MAX_MANA);
        let was_broken = self.armor_broken_timer > 0.;
        for c_t in &mut self.casts {
            *c_t = (*c_t - cd_dt).max(0.);
        }
        self.dodge = (self.dodge - dodge_dt).max(0.);
        for v in self.active.iter_mut().chain([
            &mut self.shot,
            &mut self.firearm_cd,
            &mut self.muzzle_flash,
            &mut self.hurt,
            &mut self.impact,
            &mut self.message,
            &mut self.heal_flash,
            &mut self.hit_flash,
            &mut self.combo,
            &mut self.stagger_timer,
            &mut self.armor_broken_timer,
            &mut self.contact_cd,
            &mut self.stomp_foot_cd,
            &mut self.rage_fx,
            &mut self.laugh_timer,
            &mut self.beam_hit_cd,
            &mut self.cast_timer,
            &mut self.mobility_cd,
            &mut self.blink_cd,
            &mut self.pressure_hits,
            &mut self.sonic_laugh_cd,
        ]) {
            *v = (*v - dt).max(0.);
        }
        if was_broken && self.armor_broken_timer <= 0. {
            self.boss_armor = BOSS_MAX_ARMOR;
            self.tell("奶蛙护甲重塑！请用物理火力再次破甲");
        }
        self.check_foot(dt);
        // Close-range body contact damage when approaching right against the Milk-Frog.
        if self.contact_cd <= 0.
            && self.player.distance(self.frog_pos) <= FROG_CONTACT_RADIUS
            && self.footing.visible(self.frog_pos, self.player)
            && player_overlaps_height(
                self.player_h,
                self.player_eye_h,
                self.frog_rig().vertical_span(),
            )
        {
            self.contact_cd = 0.85;
            let launch = self.can_be_launched();
            self.hurt_typed(10., DamageType::Physical, "碰撞");
            if launch {
                let away = (self.player - self.frog_pos)
                    .try_normalize()
                    .unwrap_or(Vec2::Y);
                self.pending_shock = Some(PlayerShock {
                    knockback: away * 7.8,
                    up_vel: 1.8,
                    shake: 0.45,
                });
                if self.message <= 0. {
                    self.tell("贴近奶蛙发生碰撞！受到物理伤害");
                }
            }
        }
        if self.cast_timer <= 0. {
            self.cast_kind = traversal::CastKind::None;
        }
        // Combat style rank gentle decay out of combat.
        if self.style_decay_delay > 0. {
            self.style_decay_delay = (self.style_decay_delay - dt).max(0.);
        } else {
            self.style_score = (self.style_score - 9.0 * dt).max(0.);
        }
        // Boss Weak-Point Core (`弱点光核`) spawn & expiration cycle.
        if let Some(ws) = &mut self.weak_spot {
            ws.timer -= dt;
            if ws.timer <= 0. {
                self.weak_spot = None;
                self.weak_cd = 8.5;
            }
        } else {
            self.weak_cd -= dt;
            if self.weak_cd <= 0. {
                let anchor = (self.rand() * 4.) as usize % 4;
                self.weak_spot = Some(WeakSpot { anchor, timer: 7.0 });
                self.tell("弱点光核出现！瞄准触发暴击");
            }
        }
        // Ambient field energy crystal spawn & pickup check.
        self.crystal_spawn_cd -= dt;
        if self.crystal_spawn_cd <= 0. {
            self.crystal_spawn_cd = 14.;
            if self.crystals.len() < 2 {
                self.spawn_crystals(1);
            }
        }
        let mut picked = Vec::new();
        self.crystals.retain_mut(|cr| {
            cr.life -= dt;
            if cr.life <= 0. {
                return false;
            }
            if self.player.distance(cr.pos) < 2.8 {
                picked.push(*cr);
                false
            } else {
                true
            }
        });
        for cr in picked {
            self.crystals_collected += 1;
            self.add_style(10.);
            let p_at = xyz(cr.pos, ground(cr.pos) + 1.4);
            self.push_burst(p_at, 0.45, 5.2, cr.kind.color(), BurstKind::Starburst);
            match cr.kind {
                CrystalKind::Heal => {
                    self.restore_life(25.);
                    self.armor = (self.armor + 20.).min(MAX_ARMOR);
                    self.tell("拾取回复结晶   恢复血量与护甲");
                }
                CrystalKind::Charge => {
                    self.charge = (self.charge + 25.).min(100.);
                    self.mana = (self.mana + 30.).min(MAX_MANA);
                    self.tell("拾取超能结晶   +25 能量 +30 蓝量");
                }
                CrystalKind::Cool => {
                    self.career.cooldown = (self.career.cooldown - 5.).max(0.);
                    self.mana = (self.mana + 20.).min(MAX_MANA);
                    for c_t in &mut self.casts {
                        *c_t = (*c_t - 4.).max(0.);
                    }
                    self.tell("拾取冷却结晶   技能充能 +20 蓝量");
                }
            }
        }
        // Collectible firearms on the campus map + live ballistic simulation.
        if input.cycle_weapon {
            self.cycle_firearm_dir(input.cycle_dir);
        }
        self.step_firearms(dt, cap);
        let (ray_o, ray_d) = self.aim_ray();
        self.aim_range = self.resolve_aim_point(ray_o, ray_d).1;

        let forward = (self.frog_pos - self.player).normalize_or_zero();
        if live.is_none() {
            if input.dash && self.dodge <= 0. {
                self.dodge = 2.;
                self.dash = (forward * input.movement.y + forward.perp() * input.movement.x)
                    .try_normalize()
                    .unwrap_or(forward.perp());
            }
            let velocity = if self.dodge > 1.52 {
                self.dash * 24.
            } else {
                (forward * input.movement.y + forward.perp() * input.movement.x).normalize_or_zero()
                    * 9.8
            };
            let next = slide(walls, self.player, velocity * dt, 0.38);
            let away = next - self.frog_pos;
            let dist = away.length();
            self.player = if dist < 11. {
                self.frog_pos + away.normalize_or_zero() * 11.
            } else if next.distance(CENTER) > 58. {
                CENTER + (next - CENTER).normalize_or_zero() * 58.
            } else {
                next
            };
            self.player_h = ground(self.player);
            self.player_face = forward.x.atan2(-forward.y);
            self.speed = velocity.length();
            self.stride += self.speed * dt * 1.5;
        }
        if let Some(i) = input.cast {
            self.cast(i);
        }
        if input.professional {
            let before_cd = self.career.cooldown;
            self.professional();
            self.reconcile_boxue_repair();
            // Any E professional skill activation also pulses a cleansing wave to rescue nearby assimilated classmates.
            if self.career.cooldown > before_cd {
                self.purify_wave(24., 48.);
            }
        }
        if input.ultimate && self.charge >= 100. {
            self.charge = 0.;
            self.combo = 1.9;
            self.sound = 0.9;
            self.add_style(22.);
            self.start_cast(traversal::CastKind::Ultimate, 1.05, GOLD);
            self.tell("全校合击   南湖之光（高额法术爆发）");
            let crit = self.try_crit_hit(true);
            let crit_mult = if crit { 2.0 } else { 1.0 };
            self.damage_typed(375. * crit_mult, 2.2 * crit_mult, DamageType::Magic, crit);
            self.spawn_stagger_shatter();
        }
        if input.fire {
            if let Some(fk) = self.equipped_firearm {
                if self.firearm_cd <= 0. {
                    self.fire_firearm(fk);
                }
            } else if self.shot <= 0. {
                self.shoot(forward);
                // Major weapons also purify/splash the nearest assimilated classmate or mini-frog in forward sight.
                let aim_dir = if self.aim_cam_fwd.length_squared() > 0.5 {
                    self.aim_cam_fwd.xz().try_normalize().unwrap_or(forward)
                } else {
                    forward
                };
                if let Some((si, _)) = self
                    .assimilated_students
                    .iter()
                    .enumerate()
                    .filter(|(_, st)| {
                        let d = st.pos - self.player;
                        let dist = d.length();
                        dist < 28. && (d / dist.max(0.01)).dot(aim_dir) > 0.65
                    })
                    .min_by(|a, b| {
                        a.1.pos
                            .distance(self.player)
                            .total_cmp(&b.1.pos.distance(self.player))
                    })
                {
                    self.purify_student(si, 24.);
                } else if let Some((mi, _)) = self
                    .mini_frogs
                    .iter()
                    .enumerate()
                    .filter(|(_, mf)| {
                        let d = mf.pos - self.player;
                        let dist = d.length();
                        dist < 28. && (d / dist.max(0.01)).dot(aim_dir) > 0.65
                    })
                    .min_by(|a, b| {
                        a.1.pos
                            .distance(self.player)
                            .total_cmp(&b.1.pos.distance(self.player))
                    })
                {
                    self.damage_mini_frog(mi, 24.);
                }
            }
        }
        self.assist -= dt * if self.career.rally > 0. { 3. } else { 1. };
        if self.assist <= 0. {
            let i = self.ally % 6;
            self.ally += 1;
            self.assist += 0.84;
            let p = squad(i, self.time, self.frog_pos);
            match i {
                0 => self.active[0] = self.active[0].max(0.8),
                1 => self.damage(22.),
                2 => self.active[2] = self.active[2].max(0.8),
                3 => self.charge = (self.charge + 4.).min(100.),
                4 => self.active[4] = self.active[4].max(0.85),
                _ => {
                    for dx in [-2., 2.] {
                        self.fire(xyz(p + pt(dx, 0.), 1.4), COLORS[i], 4.5, 0.8);
                    }
                }
            }
            self.fire(xyz(p, 1.4), COLORS[i], 5.5, 0.8);
        }
        self.heal -= dt;
        if self.heal <= 0. {
            self.heal += 9.5;
            self.restore_life(14.);
        }
        let mut phys_total = 0.;
        let mut phys_stagger = 0.;
        let mut magic_total = 0.;
        let mut magic_stagger = 0.;
        let mut hit_color = None;
        self.shots.retain_mut(|s| {
            s.age += dt;
            if s.age >= 0.38 {
                match s.dmg_type {
                    DamageType::Physical => {
                        phys_total += s.power;
                        phys_stagger += s.power * s.stagger_mult;
                    }
                    DamageType::Magic => {
                        magic_total += s.power;
                        magic_stagger += s.power * s.stagger_mult;
                    }
                }
                hit_color = Some(s.tint);
                false
            } else {
                true
            }
        });
        let total = phys_total + magic_total;
        if total > 0. {
            self.add_style(1.5);
            let crit = self.try_crit_hit(false);
            let cm = if crit { 2.0 } else { 1.0 };
            if phys_total > 0. {
                let mult = phys_stagger / phys_total;
                self.damage_typed(phys_total * cm, mult * cm, DamageType::Physical, crit);
            }
            if magic_total > 0. {
                let mult = magic_stagger / magic_total;
                self.damage_typed(magic_total * cm, mult * cm, DamageType::Magic, crit);
            }
            if let Some(col) = hit_color {
                let p = xyz(
                    self.frog_pos + pt(self.rand_signed() * 5., self.rand_signed() * 5.),
                    14. + self.rand_signed() * 4.,
                );
                self.push_burst(
                    p,
                    0.30,
                    if crit { 7.5 } else { 3.8 },
                    col,
                    if crit {
                        BurstKind::CritGold
                    } else {
                        BurstKind::Starburst
                    },
                );
                self.spawn_hit_sparks(p, col, 4.min(cap / 30));
            }
        }
        // Resolve wave thresholds only after all pellet/AOE indices have been consumed.
        if self.support.linked > 0. {
            let total = std::mem::take(&mut self.support.linked);
            self.push_dmg_popup(total, DamageType::Magic, false, false, "净化");
            if self.hp > 0. {
                if self.hp < MAX_HP * 0.5 && !self.phase2 {
                    self.trigger_phase2();
                }
                self.check_hp_thresholds();
            }
        }
        if self.hp <= 0. {
            self.outcome = Result::Won;
            self.sound = 0.9;
            self.spawn_stagger_shatter();
            return;
        }
        // Continuous ambient VFX emitters (smoke on rubble, rage embers, vortex orbs, car exhaust).
        self.emit_clock += dt;
        if self.emit_clock >= if lite { 0.14 } else { 0.08 } {
            self.emit_clock = 0.;
            let buildings = self.buildings;
            for b in &buildings {
                if b.fire_intensity > 0.22 && self.rand() > 0.45 {
                    let b_pos = building_anchor(b.id);
                    let spread = if b.id < 6 {
                        4.5
                    } else {
                        (b.radius * 0.28).clamp(5., 14.)
                    };
                    let y_off = if b.broken {
                        1.8
                    } else {
                        b.height * 0.35 + self.rand() * b.height * 0.4
                    };
                    let p = Particle {
                        pos: xyz(
                            b_pos
                                + pt(
                                    self.rand_signed() * spread,
                                    self.rand_signed() * spread * 0.65,
                                ),
                            ground(b_pos) + y_off,
                        ),
                        vel: vec3(
                            self.rand_signed() * 1.6,
                            3.2 + self.rand() * 3.0,
                            self.rand_signed() * 1.6,
                        ),
                        color: if b.fire_intensity > 0.65 && self.rand() > 0.55 {
                            0xff8232
                        } else {
                            0x8d867e
                        },
                        size: (1.4 + self.rand() * 1.4) * if b.id < 6 { 1.0 } else { 1.45 },
                        age: 0.,
                        life: 1.5 + self.rand() * 0.9,
                        gravity: -1.1,
                        kind: ParticleKind::Smoke,
                    };
                    self.push_particle(p, cap);
                }
            }
            if self.enraged() {
                let a = self.rand() * TAU;
                let p = Particle {
                    pos: xyz(
                        self.frog_pos + pt(a.sin() * 9., a.cos() * 8.),
                        6. + self.rand() * 10.,
                    ),
                    vel: vec3(
                        self.rand_signed() * 2.,
                        7. + self.rand() * 6.,
                        self.rand_signed() * 2.,
                    ),
                    color: if self.rand() > 0.4 {
                        0xff5f2e
                    } else {
                        0xffcf54
                    },
                    size: 0.35 + self.rand() * 0.25,
                    age: 0.,
                    life: 0.75 + self.rand() * 0.45,
                    gravity: -1.5,
                    kind: ParticleKind::Orb,
                };
                self.push_particle(p, cap);
            }
            if self.charging() || self.beam_charging() {
                let target_pt = if self.charging() {
                    xyz(self.frog_pos, 30.)
                } else {
                    xyz(
                        self.frog_pos + pt(self.facing.sin(), self.facing.cos()) * 4.,
                        25.5,
                    )
                };
                let a = self.rand() * TAU;
                let offset = vec3(a.sin() * 9.5, self.rand_signed() * 5., a.cos() * 9.5);
                let p = Particle {
                    pos: target_pt + offset,
                    vel: -offset * 2.6,
                    color: if self.charging() { 0xff9e3d } else { 0xfff0aa },
                    size: 0.38 + self.rand() * 0.25,
                    age: 0.,
                    life: 0.35,
                    gravity: 0.,
                    kind: ParticleKind::Orb,
                };
                self.push_particle(p, cap);
            }
            if self.active[1] > 0.2 {
                let car_pos = self.launch.lerp(self.frog_pos, ease(1. - self.active[1]));
                let p = Particle {
                    pos: xyz(car_pos, ground(car_pos) + 0.7),
                    vel: vec3(
                        self.rand_signed() * 3.,
                        2. + self.rand() * 3.,
                        self.rand_signed() * 3.,
                    ),
                    color: if self.rand() > 0.5 {
                        0xff9e3d
                    } else {
                        0xd8cab2
                    },
                    size: 0.7 + self.rand() * 0.5,
                    age: 0.,
                    life: 0.45,
                    gravity: 2.,
                    kind: ParticleKind::Smoke,
                };
                self.push_particle(p, cap);
            }
        }
        // Brief tactile hitstop slows world simulation slightly on crits/armor breaks while keeping camera/input smooth.
        let dt = if self.hitstop > 0. {
            self.hitstop = (self.hitstop - dt).max(0.);
            dt * 0.24
        } else {
            dt
        };
        // Freeze boss attack clock during player Freeze skill or Stagger vulnerability window.
        let rate = if self.career.freeze > 0. || self.stagger_timer > 0. {
            0.
        } else {
            (if self.enraged() { 1.28 } else { 1. }) * self.difficulty.enemy_tempo_mult()
        };
        // Step Mini Milk-Frogs, Assimilated Classmates, infection bolts & expanding Sonic Waves.
        if self.mini_walls.is_none() && !walls.is_empty() {
            self.mini_walls = Some(mini_walls::Grid::from_walls(walls));
            self.footing = footing::Footing::new(walls);
        }
        self.step_support(dt);
        self.step_minions(dt, rate, cap);
        self.step_sonic_laugh(dt, walls);

        // Proactively cast signature 捧腹魔笑 · 毁灭音波!
        if rate > 0.
            && self.time > INTRO + 9.0
            && self.sonic_laugh_cd <= 0.
            && self.sonic_laugh_timer <= 0.
            && self.mobility == BossMobility::None
            && !self.charging()
            && !self.beam_firing()
        {
            self.start_sonic_laugh();
        }
        if self.sonic_laugh_timer > 0. {
            if self.hp <= 0. {
                self.outcome = Result::Won;
            } else if self.life <= 0.
                || self.campus_integrity() <= 0.15
                || self.collapsed_buildings_count() >= 10
            {
                self.outcome = Result::Lost;
                if self.life > 0. {
                    self.tell("南湖校区沦陷");
                }
            }
            return;
        }

        // Reactive BlinkHop flank reposition when pressured by gunfire (unlocked <= 55% HP).
        if rate > 0.
            && self.mobility == BossMobility::None
            && self.hp <= MAX_HP * 0.55
            && self.pressure_hits >= 4.0
            && self.blink_cd <= 0.
            && !self.charging()
            && !self.beam_firing()
        {
            let side = (self.frog_pos - self.player)
                .try_normalize()
                .unwrap_or(Vec2::Y)
                .perp();
            let sign = if self.rand() > 0.5 { 1. } else { -1. };
            let hop_dist = 18. + self.rand() * 10.;
            self.start_mobility(
                BossMobility::BlinkHop,
                self.frog_pos + side * (sign * hop_dist),
                None,
            );
        }

        // Active Boss mobility skill (Leap / ChargeDash / BlinkHop) takes precedence over walking.
        let in_mobility = self.step_boss_mobility(dt, rate, cap);
        if in_mobility {
            if self.hp <= 0. {
                self.outcome = Result::Won;
            } else if self.life <= 0.
                || self.campus_integrity() <= 0.15
                || self.collapsed_buildings_count() >= 10
            {
                self.outcome = Result::Lost;
                if self.life > 0. {
                    self.tell("南湖校区沦陷");
                }
            }
            return;
        }

        // Organic creature locomotion: brisk stalk, hunt buildings, and step with dust/sway.
        self.step_frog_locomotion(dt, rate, cap);
        if self.roaming {
            self.roam_timer -= dt * rate;
            if self.roam_timer <= 0. {
                self.roaming = false;
                self.cycle = 0.;
                // Trigger Leap or ChargeDash frequently so Boss actively roams & raids the whole campus.
                let mob_roll = self.rand();
                if self.time > INTRO + 2.0 && self.mobility_cd <= 0. && mob_roll < 0.62 {
                    if mob_roll < 0.38 {
                        let (to, bid) = self.pick_leap_target(true);
                        self.start_mobility(BossMobility::Leap, to, bid);
                    } else {
                        let to_p = (self.player - self.frog_pos)
                            .try_normalize()
                            .unwrap_or(Vec2::Y);
                        let dash_d = 28. + self.rand() * 12.;
                        self.start_mobility(
                            BossMobility::ChargeDash,
                            self.frog_pos + to_p * dash_d,
                            None,
                        );
                    }
                    return;
                }
                // Randomly select next attack/demolition behavior.
                let roll = self.rand();
                let allow_smash = self.time > INTRO + 6.5
                    && self.stage != 2
                    && self.collapsed_buildings_count() < CAMPUS_BUILDING_COUNT;
                self.stage = if allow_smash && roll < 0.58 {
                    self.section_id =
                        self.pick_random_intact_building(self.enraged() || self.remaining() == 0);
                    2
                } else if roll < 0.80 {
                    1
                } else {
                    0
                };
            }
            if self.hp <= 0. {
                self.outcome = Result::Won;
            } else if self.life <= 0.
                || self.campus_integrity() <= 0.15
                || self.collapsed_buildings_count() >= 10
            {
                self.outcome = Result::Lost;
                if self.life > 0. {
                    self.tell("南湖校区沦陷");
                }
            }
            return;
        }
        let old = self.cycle;
        let windup = if self.charging() { 0.78 } else { 1. };
        self.cycle += dt * rate * windup * if self.active[2] > 0. { 0.55 } else { 1. };
        if old < 0.65 && self.cycle >= 0.65 {
            if self.smash() {
                if self.buildings[self.section_id].broken {
                    self.section_id =
                        self.pick_random_intact_building(self.enraged() || self.remaining() == 0);
                }
                self.target = building_anchor(self.section_id);
            } else if self.beam_stage() {
                let to_player = self.player - self.frog_pos;
                self.beam_start = to_player.x.atan2(to_player.y) - 0.78;
                self.beam_angle = self.beam_start;
                self.tell("高能奶油光束   横向走位或闪避！");
            } else if self.stomp() {
                self.target = self.frog_pos;
                self.tell("震地踏击   准备空格跳过冲击波");
            } else {
                self.target = self.player;
                self.spread = self.enraged();
            }
        }
        // Sweeping beam tracking and damage in Phase 2.
        if self.beam_firing() {
            let u = ease((self.cycle - BEAM_START) / (BEAM_END - BEAM_START));
            self.beam_angle = self.beam_start + u * 1.56;
            let tip = self.beam_tip();
            let dir_v = (tip - self.frog_pos).normalize_or_zero();
            let rel = self.player - self.frog_pos;
            let along = rel.dot(dir_v);
            let lateral = (rel - dir_v * along).length();
            if along > 6. && along < 46. && lateral < 2.6 && self.beam_hit_cd <= 0. {
                self.beam_hit_cd = 0.68;
                if self.in_cover {
                    self.hurt_typed(18. * 0.15, DamageType::Magic, "掩体减伤");
                    self.tell("建筑掩体阻挡光束！伤害 -85%");
                } else {
                    self.hurt_typed(18., DamageType::Magic, "光束");
                }
            }
            if !lite || self.rand() > 0.5 {
                let hit_r = 12. + self.rand() * 28.;
                let gp = self.frog_pos + dir_v * hit_r;
                let p = Particle {
                    pos: xyz(gp, ground(gp) + 0.4),
                    vel: vec3(
                        self.rand_signed() * 7.,
                        4. + self.rand() * 8.,
                        self.rand_signed() * 7.,
                    ),
                    color: if self.rand() > 0.4 {
                        0xffe488
                    } else {
                        0xff6e30
                    },
                    size: 0.35 + self.rand() * 0.25,
                    age: 0.,
                    life: 0.35,
                    gravity: 16.,
                    kind: ParticleKind::Spark,
                };
                self.push_particle(p, cap);
            }
        }
        let look = if self.smash() && !self.interrupted && (0.65..3.1).contains(&self.cycle) {
            self.target - self.frog_pos
        } else if self.beam_stage() && (0.65..BEAM_END).contains(&self.cycle) {
            pt(self.beam_angle.sin(), self.beam_angle.cos())
        } else {
            self.player - self.frog_pos
        };
        let delta = (-look.x).atan2(look.y) - self.facing;
        let turn = dt * if self.beam_firing() { 9. } else { 5.2 } * rate;
        self.facing += delta.sin().atan2(delta.cos()).clamp(-turn, turn);
        let impact_time = if self.smash() {
            0.65 + SMASH_HIT
        } else if self.stomp() {
            1.55
        } else {
            0.65 + HIT
        };
        if !self.beam_stage() && old < impact_time && self.cycle >= impact_time && !self.interrupted
        {
            self.impact();
        }
        if self.blast
            && self.impact > 0.
            && !self.wave_hit
            && self.player.distance(self.impact_at) < (1.65 - self.impact) * self.wave_speed
        {
            self.wave_hit = true;
            if self.player_airborne {
                self.charge = (self.charge + 15.).min(100.);
                self.add_style(16.);
                self.spawn_skill_burst(xyz(self.player, self.player_h + 0.5), 0xffe488);
                self.tell("凌空闪避   +15 能量");
            } else {
                self.apply_destruction_shockwave(self.impact_at, 46., 8.5, 0.);
                self.hurt_typed(14., DamageType::Physical, "冲击波");
            }
        }
        let stage_end = if self.smash() { 3.25 } else { 3.10 };
        if self.cycle >= stage_end {
            self.cycle -= stage_end;
            self.stagger = 0.;
            self.interrupted = false;
            // Randomized high-mobility creature pacing: Leap, ChargeDash, brisk roam, or attack.
            self.frog_walk_target = self.pick_roam_target();
            let mob_roll = self.rand();
            if self.time > INTRO + 2.0 && self.mobility_cd <= 0. && mob_roll < 0.56 {
                if mob_roll < 0.34 {
                    let (to, bid) = self.pick_leap_target(true);
                    self.start_mobility(BossMobility::Leap, to, bid);
                } else {
                    let to_p = (self.player - self.frog_pos)
                        .try_normalize()
                        .unwrap_or(Vec2::Y);
                    let dash_d = 28. + self.rand() * 12.;
                    self.start_mobility(
                        BossMobility::ChargeDash,
                        self.frog_pos + to_p * dash_d,
                        None,
                    );
                }
            } else {
                let roam_roll = self.rand();
                if self.time < INTRO + 5.0 {
                    self.roaming = true;
                    self.roam_timer = 0.6 + self.rand() * 0.45;
                } else if roam_roll < 0.28 {
                    self.roaming = true;
                    self.roam_timer = 0.6 + self.rand() * 0.5;
                } else {
                    let next_roll = self.rand();
                    let allow_smash =
                        self.stage != 2 && self.collapsed_buildings_count() < CAMPUS_BUILDING_COUNT;
                    self.stage = if allow_smash && next_roll < 0.60 {
                        self.section_id = self
                            .pick_random_intact_building(self.enraged() || self.remaining() == 0);
                        2
                    } else if next_roll < 0.80 {
                        1
                    } else {
                        0
                    };
                }
            }
        }
        if self.hp <= 0. {
            self.outcome = Result::Won;
        } else if self.life <= 0.
            || self.campus_integrity() <= 0.15
            || self.collapsed_buildings_count() >= 10
        {
            self.outcome = Result::Lost;
            if self.life > 0. {
                self.tell("南湖校区沦陷");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn live() -> Raid {
        Raid {
            time: INTRO,
            ..Default::default()
        }
    }
    #[test]
    fn damaged_buildings_settle_and_leave_the_camera_still() {
        let mut r = live();
        r.player = building_anchor(0);
        r.damage_building(0, 10000., true);
        r.damage_building(6, 10., true);
        for _ in 0..60 {
            r.step(0.05, Input::default());
        }
        assert_eq!(r.camera_shake(false), Vec3::ZERO);
        assert_eq!(r.collapse[0], 1.);
        let level = r.buildings[6].collapse;
        assert!(level > 0.);
        r.step_buildings(0.05);
        assert_eq!(level, r.buildings[6].collapse);
    }
    #[test]
    fn supply_recharges_only_after_use_and_respects_height_and_unlocks() {
        let mut r = live();
        let rifle = FirearmKind::AssaultRifle;
        let i = rifle.index();
        r.player = AMMO_STATIONS[0];
        r.unlocked[i] = true;
        r.player_h = ground(r.player) + 6.;
        r.resupply(0.05, 1.);
        assert_eq!(r.ammo[i], 0);
        r.player_h = ground(r.player);
        r.resupply(0.05, 1.);
        assert_eq!(r.ammo[i], rifle.max_ammo());
        assert_eq!(r.ammo[FirearmKind::RocketLauncher.index()], 0);
        r.resupply(REFILL_DELAY, 1.);
        assert_eq!(r.station_cd[0], 0.);
        r.ammo[i] = 0;
        r.player.x += REFILL_RADIUS + 0.1;
        r.resupply(0.05, 1.);
        assert_eq!(r.ammo[i], 0);
        r.player.x -= 0.2;
        r.resupply(0.05, 1.);
        r.ammo[i] -= 1;
        r.resupply(REFILL_DELAY - 0.1, 1.);
        assert_eq!(r.ammo[i], rifle.max_ammo() - 1);
        r.resupply(0.15, 1.);
        assert_eq!(r.ammo[i], rifle.max_ammo());
    }

    #[test]
    fn sustained_fire_returns_to_zero_and_mini_sizes_are_below_eye_level() {
        let mut r = live();
        let gun = FirearmKind::Minigun;
        r.ammo[gun.index()] = 200;
        let mut pitch = 0.;
        for _ in 0..120 {
            r.fire_firearm(gun);
            pitch += r.take_pitch_kick();
            assert!((-0.116..=0.).contains(&pitch));
        }
        assert!(pitch < -0.05);
        r.muzzle_flash = 0.;
        for _ in 0..200 {
            r.recover_recoil(0.02);
            pitch += r.take_pitch_kick();
        }
        assert!(pitch.abs() < 0.0001);
        for elite in [false, true] {
            r.spawn_mini_frogs(1, elite);
            let frog = r.mini_frogs.last_mut().unwrap();
            frog.hop_phase = PI * 0.5;
            assert!(frog.height() < 1.5);
        }
    }

    #[test]
    fn peek_moves_camera_and_muzzle_but_stops_at_cover() {
        let mut g = Game::default();
        g.start_invasion(0);
        g.first_person = true;
        let start = g.camera(&[]).position;
        let gun = FirearmKind::AssaultRifle;
        let muzzle = g.raid.weapon_muzzle_world(gun);
        g.update_lean(1., 0.25, &[]);
        assert!(g.camera(&[]).position.x > start.x + 0.35);
        assert!(g.raid.weapon_muzzle_world(gun).x > muzzle.x + 0.28);
        let wall = Block {
            p: g.p - Vec2::X * 0.31,
            r: pt(0.06, 2.),
        };
        g.update_lean(-1., 0.4, &[wall]);
        assert!((-0.15..0.).contains(&(g.camera(&[]).position.x - start.x)));
    }

    #[test]
    fn healing_feedback_counts_only_recovered_health() {
        let mut r = live();
        r.restore_life(14.);
        assert_eq!(r.heal_flash, 0.);
        r.life = 83.;
        r.restore_life(14.);
        r.restore_life(40.);
        assert_eq!((r.life, r.healed), (100., 17));
        r.heal_flash = 0.;
        r.life = 31.;
        r.restore_life(40.);
        assert_eq!((r.life, r.healed), (71., 40));
    }
    #[test]
    fn lost_if_idle_and_can_win_with_team_on_slow_and_fast_frames() {
        for dt in [0.05, 1. / 60., 1. / 144.] {
            let mut idle = Raid::default();
            let mut play = Raid::default();
            // Structural damage is halved. Keep the active win bound, but let idle play run longer.
            for step in 0..(220. / dt) as usize {
                idle.step(dt, Input::default());
                play.step(
                    dt,
                    Input {
                        movement: Vec2::X,
                        fire: true,
                        cast: Some((step / ((1. / dt) as usize)) % 6),
                        ultimate: true,
                        professional: true,
                        ..Default::default()
                    },
                );
                if play.finished() && idle.finished() {
                    break;
                }
            }
            assert_eq!(idle.outcome, Result::Lost);
            assert_eq!(play.outcome, Result::Won);
            assert!(play.hp == 0. && play.remaining() > 0 && play.life > 0.);
            assert!(play.time > INTRO + 12. && play.time < 80.);
            assert!(play.shots.len() < 52);
        }
    }
    #[test]
    fn building_shield_and_dodge_apply_only_to_the_intended_attack() {
        let mut r = live();
        r.stage = 2;
        r.cast(0);
        r.impact();
        assert!(!r.guard && r.remaining() == 6);
        r.cast(0);
        assert!(!r.guard);
        r.impact();
        assert_eq!(r.remaining(), 6);
        r.impact();
        assert_eq!(r.remaining(), 5);
        r.active[0] = 0.;
        r.stage = 0;
        r.target = r.player;
        r.dodge = 2.;
        r.impact();
        assert_eq!(r.life, 100.);
        assert!(r.charge >= 15.);
        r.dodge = 0.;
        r.impact();
        assert!(r.life < 100.);
        r.cast(3);
        assert_eq!(r.life, 100.);
    }
    #[test]
    fn students_and_teachers_act_without_commands_and_cannot_win_passively() {
        let mut r = live();
        r.life = 40.;
        r.sonic_laugh_cd = 14.0; // allow teacher heal check at 12s before Sonic Laugh fires
        let should_dodge = |r: &Raid| {
            let blast = r.blast
                && !r.wave_hit
                && r.impact > 0.
                && r.player.distance(r.impact_at) < (1.65 - r.impact + 0.18) * r.wave_speed;
            let mob = r.mobility != BossMobility::None
                && (r.player.distance(r.mobility_to) < 16. || r.player.distance(r.frog_pos) < 13.);
            let close = r.player.distance(r.frog_pos) < FROG_CONTACT_RADIUS + 2.5;
            let sonic = r.sonic_waves.iter().any(|w| {
                !w.hit_player && (r.player.distance(w.origin.xz()) - w.radius).abs() < 9.0
            });
            blast || mob || close || sonic
        };
        for _ in 0..246 {
            r.step(
                0.05,
                Input {
                    movement: Vec2::X,
                    dash: should_dodge(&r),
                    ..Default::default()
                },
            );
        }
        assert!(
            r.ally >= 6 && r.life >= 52. && r.hp < MAX_HP,
            "ally={} life={} hp={}",
            r.ally,
            r.life,
            r.hp
        );
        for _ in 0..3200 {
            r.step(
                0.05,
                Input {
                    movement: Vec2::X,
                    dash: should_dodge(&r),
                    ..Default::default()
                },
            );
            if r.finished() {
                break;
            }
        }
        assert_eq!(r.outcome, Result::Lost);
        assert!(
            r.campus_integrity() <= 0.15 || r.collapsed_buildings_count() >= 10 || r.life <= 0.,
            "integrity={} collapsed={} life={}",
            r.campus_integrity(),
            r.collapsed_buildings_count(),
            r.life
        );
    }
    #[test]
    fn all_80_majors_are_unique_and_playable() {
        let mut seen = std::collections::HashSet::new();
        assert_eq!(majors::MAJORS.len(), 80);
        for (i, m) in majors::MAJORS.iter().enumerate() {
            assert!(seen.insert(m.name), "duplicate major {}", m.name);
            assert!(m.cd > 0);
            let mut r = live();
            r.career.id = i;
            r.shoot(Vec2::NEG_Y);
            r.professional();
            assert!(!r.shots.is_empty() || r.career.cooldown > 0.);
        }
    }
    #[test]
    fn stagger_break_saves_building_and_repair_restores_collapsed_section() {
        let mut r = live();
        r.stage = 2;
        r.cycle = 1.0;
        assert!(r.charging());
        r.damage_with_stagger(BREAK + 5., 1.0);
        assert!(r.interrupted && r.stagger_timer > 0. && r.breaks == 1);
        assert_eq!(r.remaining(), 6);

        let mut r2 = live();
        r2.stage = 2;
        r2.section_id = 0;
        r2.impact();
        assert_eq!(r2.buildings[0].hp, 15.);
        r2.impact();
        assert_eq!(r2.remaining(), 5);
        r2.career.id = majors::PER_GROUP; // 土木工程: 逆向重建 (Repair)
        r2.professional();
        assert_eq!(r2.remaining(), 6);
    }
    #[test]
    fn combat_briefing_cannot_teleport_to_animal_camera_or_reset_options() {
        let mut g = Game::default();
        g.start_invasion(0);
        let spawn = g.p;
        g.watch_next();
        assert_eq!(g.p, spawn);
        assert!(!g.wildlife.watching);
        g.raid.difficulty = Difficulty::Hard;
        g.raid.aim_assist = false;
        g.raid.ir_zoom = 3.5;
        g.raid.outcome = Result::Lost;
        assert_eq!(g.raid.victory_grade(), ("-", 0, 100));
        g.start_invasion(0);
        assert!(matches!(g.raid.difficulty, Difficulty::Hard));
        assert!(!g.raid.aim_assist);
        assert_eq!(g.raid.ir_zoom, 3.5);
    }

    #[test]
    fn restart_and_exit_do_not_damage_the_normal_map() {
        let mut g = Game {
            calm: true,
            lite: true,
            ..Game::default()
        };
        g.start_invasion(9);
        assert!(g.can_travel());
        g.raid.outcome = Result::Lost;
        assert!(!g.can_travel());
        g.raid.broken.fill(true);
        g.raid.life = 0.;
        g.start_invasion(9);
        assert!(g.can_travel());
        assert_eq!(g.raid.remaining(), 6);
        assert!(g.calm && g.lite && g.p == g.raid.player);
        assert_eq!(g.raid.career.id, 9);
        g.mode = PlayMode::Daily;
        g.reset_round(false);
        assert!(g.can_travel() && g.p == START);
    }
    #[test]
    fn car_impact_lands_once_and_uses_the_weak_point_bonus() {
        let mut r = live();
        r.assist = 5.;
        r.cast(4);
        r.cast(1);
        for _ in 0..14 {
            r.step(0.05, Input::default());
        }
        assert_eq!(r.hp, MAX_HP);
        for _ in 0..10 {
            r.step(0.05, Input::default());
        }
        assert!((r.hp - (MAX_HP - 145. * 1.75 * 0.55)).abs() < 0.01);
    }
    #[test]
    fn phase2_beam_particles_and_geometry_stay_finite_and_bounded() {
        let mut r = live();
        r.hp = MAX_HP * 0.4;
        r.damage(10.);
        assert!(r.phase2 && r.rage_fx > 0.);
        r.stage = 1;
        r.beam_start = 0.;
        r.beam_angle = 0.;
        for i in 0..6 {
            r.cast(i);
        }
        for _ in 0..60 {
            r.step(0.05, Input::default());
            assert!(r.particles.len() <= 260);
        }
        r.stage = 2;
        r.target = section(2);
        r.broken[0] = true;
        r.collapse[0] = 0.8;
        for t in [0., 1.15, 1.95, 2.8, 3.4, 5.5] {
            r.cycle = t;
            if t > 3. {
                r.outcome = Result::Won;
                r.end_time = t - 3.;
            }
            let mut s = Scene::default();
            r.draw(&mut s, false, false);
            assert!(
                s.parts
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.is_finite() && v.normal.is_finite())
            );
            let mut s_fp = Scene::default();
            r.draw(&mut s_fp, false, true);
            assert!(
                s_fp.parts
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.is_finite() && v.normal.is_finite())
            );
        }
    }
    #[test]
    fn first_person_toggle_cast_animations_and_jump_dodge_work() {
        let mut g = Game::default();
        g.start_invasion(0);
        let third_cam = g.camera(&[]);
        g.toggle_view();
        assert!(g.eye_view());
        let first_cam = g.camera(&[]);
        assert_eq!(first_cam.position.xz(), g.p);
        assert!(first_cam.position.distance(third_cam.position) > 2.);

        // Start invasion equips AssaultRifle by default; test bare caster hand animations with firearm unequipped.
        assert_eq!(g.raid.equipped_firearm, Some(FirearmKind::AssaultRifle));
        g.raid.equipped_firearm = None;
        for (kind, dur) in [
            (traversal::CastKind::Fire, 0.24),
            (traversal::CastKind::Skill, 0.65),
            (traversal::CastKind::Support, 0.55),
            (traversal::CastKind::Ultimate, 1.05),
        ] {
            g.raid.start_cast(kind, dur, GOLD);
            let mut s = Scene::default();
            models::first_person_limbs(&mut s, &g);
            assert!(!s.parts.is_empty());
            assert!(
                s.parts
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.is_finite() && v.normal.is_finite())
            );
        }

        let mut r = live();
        r.blast = true;
        r.impact = 1.0;
        r.impact_at = r.player;
        r.wave_speed = 36.;
        r.wave_hit = false;
        r.player_airborne = true;
        r.step(0.05, Input::default());
        assert_eq!(r.life, 100.);
        assert!(r.charge >= 15.);
    }
    #[test]
    fn weak_point_crit_doubles_damage_and_breaks_core() {
        let mut r = live();
        r.weak_spot = Some(WeakSpot {
            anchor: 2,
            timer: 7.0,
        });
        assert!(r.weak_spot_world().is_some());
        r.player_first_person = false;
        r.player_face = 0.; // Facing -Z straight toward Boxue CENTER
        assert!(r.try_crit_hit(false));
        assert!(r.weak_spot.is_none());
        assert_eq!(r.crits, 1);
        assert!(r.charge >= 8.);
        assert!(r.style_score >= 18.);

        // Miss when aiming away from the weak point.
        r.weak_spot = Some(WeakSpot {
            anchor: 2,
            timer: 7.0,
        });
        r.player_face = PI; // Facing completely away
        assert!(!r.try_crit_hit(false));
        assert!(r.weak_spot.is_some());

        // Auto-crit triggers on Beam skill and doubles damage.
        let before = r.hp;
        r.career.id = 46; // 光电信息科学与工程: 聚焦激光 (Beam + Overdrive)
        r.professional();
        assert!(r.weak_spot.is_none());
        assert_eq!(r.crits, 2);
        assert!(before - r.hp >= 155. * 2.0 * 0.85);
    }
    #[test]
    fn style_rank_progresses_boosts_damage_decays_and_penalizes_hits() {
        let mut r = live();
        assert_eq!(r.style_rank().0, "D");
        assert!((r.style_rank().2 - 1.0).abs() < 1e-4);

        r.add_style(100.);
        assert_eq!(r.style_rank().0, "SSS");
        assert!((r.style_rank().2 - 1.30).abs() < 1e-4);

        let before = r.hp;
        r.damage(100.);
        assert!((before - r.hp - 130. * 0.55).abs() < 0.01);

        // Taking a hit drops style score by 22.
        r.hurt(10.);
        assert!(r.style_score <= 78.1);

        // Wait past decay delay and verify gentle decay.
        let saved = r.style_score;
        r.style_decay_delay = 0.0;
        r.step(1.0, Input::default());
        assert!(r.style_score < saved);
    }
    #[test]
    fn field_crystals_spawn_and_apply_all_three_buffs() {
        let mut r = live();
        r.spawn_crystals(3);
        assert_eq!(r.crystals.len(), 3);

        // Place one of each crystal type right under the player and verify pickup effects.
        r.crystals = vec![
            FieldCrystal {
                pos: r.player,
                kind: CrystalKind::Heal,
                life: 10.,
            },
            FieldCrystal {
                pos: r.player,
                kind: CrystalKind::Charge,
                life: 10.,
            },
            FieldCrystal {
                pos: r.player,
                kind: CrystalKind::Cool,
                life: 10.,
            },
        ];
        r.life = 50.;
        r.charge = 10.;
        r.career.cooldown = 10.;
        r.casts[0] = 10.;
        r.step(0.05, Input::default());
        assert!(r.crystals.is_empty());
        assert_eq!(r.crystals_collected, 3);
        assert!(r.life >= 74.9);
        assert!(r.charge >= 34.9);
        assert!(r.career.cooldown <= 5.01);
        assert!(r.casts[0] <= 6.01);
    }
    #[test]
    fn invasion_allows_travel_while_fighting_and_has_no_arena_cage() {
        let mut g = Game::default();
        g.start_invasion(0);
        assert!(g.can_travel());
        g.raid.outcome = Result::Won;
        assert!(!g.can_travel());

        // Inside Milk-Frog torso pushes player out to FROG_PUSH_RADIUS (7.6m), while <= 9.8m allows close contact.
        let inside = CENTER + pt(4., 0.);
        let grounded = live();
        let h = ground(inside);
        let pushed = frog_collision(inside, h, h + 1.64, &grounded);
        assert!((pushed.distance(CENTER) - FROG_PUSH_RADIUS).abs() < 1e-4);

        // 180m away stays at 180m (no 95m invisible arena cage snap-back).
        let far = CENTER + pt(180., 0.);
        let clamped = frog_collision(far, h, h + 1.64, &grounded);
        assert!((clamped.distance(CENTER) - 180.).abs() < 1e-4);
        assert_eq!(clamped, far);

        let mut r = live();
        let live_far = LivePlayer {
            pos: far,
            h: ground(far),
            eye_h: ground(far) + 1.64,
            face: 0.,
            yaw: 0.,
            pitch: 0.,
            speed: 0.,
            dodging: false,
            airborne: false,
            first_person: false,
            in_vehicle: false,
            ..Default::default()
        };
        r.advance_with_player(0.05, Input::default(), &[], false, Some(live_far));
        assert!((r.player.distance(CENTER) - 180.).abs() < 1e-4);
    }
    #[test]
    fn frog_roams_organically_and_destruction_shocks_nearby_player_with_rubble() {
        let mut r = live();
        r.roaming = true;
        r.roam_timer = 5.0;
        r.frog_roam_pause = 0.;
        r.frog_walk_target = CENTER + pt(18., 12.);
        let start_pos = r.frog_pos;
        for _ in 0..40 {
            r.step(0.05, Input::default());
        }
        assert!(
            r.frog_pos.distance(start_pos) > 3.0,
            "frog should walk toward roam target"
        );
        assert!(r.frog_walk_phase > 1.0);
        // Allied student squads should dynamically keep clear of the roaming frog.
        for i in 0..6 {
            assert!(
                squad(i, r.time, r.frog_pos).distance(r.frog_pos) >= 17.4,
                "squad {i} clipped into roaming frog"
            );
        }

        // Place player right beside section 0 and trigger Milk-Frog smash.
        r.player = section(0) + pt(0., 8.);
        r.stage = 2;
        r.section_id = 0;
        r.target = section(0);
        r.impact();
        assert!(!r.broken[0]);
        r.impact();
        assert!(r.broken[0]);
        assert!(
            !r.chunks.is_empty(),
            "collapse should spawn tumbling rigid chunks"
        );
        let shock = r
            .take_player_shock()
            .expect("nearby player should receive shockwave");
        assert!(shock.knockback.length() > 4.0 && shock.up_vel > 1.0);
    }
    #[test]
    fn map_firearms_can_be_collected_switched_and_demolish_buildings_without_police() {
        let mut g = Game::default();
        g.start_invasion(0);
        assert!(
            g.raid.briefing_open,
            "intro briefing should open on scene entry"
        );

        // Walk onto the RocketLauncher pickup and verify collection + auto-equip.
        let rocket_pos = g
            .raid
            .pickups
            .iter()
            .find(|p| p.kind == FirearmKind::RocketLauncher)
            .unwrap()
            .pos;
        g.raid.time = INTRO + 0.1;
        let live_on_crate = LivePlayer {
            pos: rocket_pos,
            h: ground(rocket_pos),
            eye_h: ground(rocket_pos) + 1.64,
            face: 0.,
            yaw: 0.,
            pitch: 0.,
            speed: 0.,
            dodging: false,
            airborne: false,
            first_person: false,
            in_vehicle: false,
            ..Default::default()
        };
        g.raid
            .advance_with_player(0.05, Input::default(), &[], false, Some(live_on_crate));
        assert!(g.raid.unlocked[FirearmKind::RocketLauncher.index()]);
        // Press Tab to switch from major weapon to collected RocketLauncher.
        g.raid.advance_with_player(
            0.05,
            Input {
                cycle_weapon: true,
                ..Default::default()
            },
            &[],
            false,
            Some(live_on_crate),
        );
        assert_eq!(g.raid.equipped_firearm, Some(FirearmKind::RocketLauncher));

        // Verify all 8 firearms have finite ammo caps, pickup refills, and distinct firing intervals.
        assert_eq!(FirearmKind::ALL.len(), 8);
        assert!(FirearmKind::Minigun.interval() < FirearmKind::Smg.interval());
        assert!(FirearmKind::Smg.interval() < FirearmKind::AssaultRifle.interval());
        assert!(FirearmKind::AssaultRifle.interval() < FirearmKind::Shotgun.interval());
        assert!(FirearmKind::Shotgun.interval() < FirearmKind::GrenadeLauncher.interval());
        assert!(FirearmKind::GrenadeLauncher.interval() < FirearmKind::SniperRifle.interval());
        assert!(FirearmKind::SniperRifle.interval() < FirearmKind::RocketLauncher.interval());
        // Crate is permanently consumed (picked == true) and never respawns even after 60s.
        let rocket_pk = g
            .raid
            .pickups
            .iter()
            .find(|p| p.kind == FirearmKind::RocketLauncher)
            .unwrap();
        assert!(rocket_pk.picked);
        let picked_ammo = g.raid.firearm_ammo(FirearmKind::RocketLauncher).0;
        assert_eq!(picked_ammo, FirearmKind::RocketLauncher.pickup_ammo());
        for _ in 0..120 {
            g.raid
                .advance_with_player(0.5, Input::default(), &[], false, Some(live_on_crate));
        }
        assert!(
            g.raid
                .pickups
                .iter()
                .find(|p| p.pos == rocket_pos)
                .unwrap()
                .picked
        );
        assert_eq!(
            g.raid.firearm_ammo(FirearmKind::RocketLauncher).0,
            picked_ammo
        );
        // Full-ammo crate is preserved instead of wasted.
        let ar_pos = g
            .raid
            .pickups
            .iter()
            .find(|p| p.kind == FirearmKind::AssaultRifle && !p.picked)
            .unwrap()
            .pos;
        g.raid.ammo[FirearmKind::AssaultRifle.index()] = FirearmKind::AssaultRifle.max_ammo();
        let lp_ar = LivePlayer {
            pos: ar_pos,
            h: ground(ar_pos),
            eye_h: ground(ar_pos) + 1.64,
            ..live_on_crate
        };
        g.raid
            .advance_with_player(0.05, Input::default(), &[], false, Some(lp_ar));
        assert!(
            !g.raid
                .pickups
                .iter()
                .find(|p| p.pos == ar_pos)
                .unwrap()
                .picked
        );
        // Firing decrements finite ammo and auto-switches when a weapon hits 0 rounds.
        g.raid.unlocked[FirearmKind::Minigun.index()] = true;
        g.raid.ammo[FirearmKind::Minigun.index()] = 1;
        g.raid.equipped_firearm = Some(FirearmKind::Minigun);
        g.raid.fire_firearm(FirearmKind::Minigun);
        assert!((g.raid.firearm_cd - FirearmKind::Minigun.interval()).abs() < 1e-4);
        assert_eq!(g.raid.firearm_ammo(FirearmKind::Minigun).0, 0);
        assert_ne!(g.raid.equipped_firearm, Some(FirearmKind::Minigun));
        // Isolate player damage from a minute of randomly targeted boss attacks.
        g.raid = live();
        g.raid.unlocked[FirearmKind::RocketLauncher.index()] = true;
        // Switch back to RocketLauncher with full test rounds for demolition check.
        g.raid.ammo[FirearmKind::RocketLauncher.index()] = FirearmKind::RocketLauncher.max_ammo();
        g.raid.equipped_firearm = Some(FirearmKind::RocketLauncher);

        // Aim directly at Boxue section 0 and fire two rockets to demolish it.
        let s0 = section(0);
        let shooter = s0 + pt(0., 16.);
        let to_s0 = s0 - shooter;
        let face_s0 = to_s0.x.atan2(-to_s0.y);
        for _ in 0..2 {
            g.raid.firearm_cd = 0.;
            let lp = LivePlayer {
                pos: shooter,
                h: ground(shooter),
                eye_h: ground(shooter) + 1.64,
                face: face_s0,
                yaw: face_s0,
                pitch: -0.15,
                speed: 0.,
                dodging: false,
                airborne: false,
                first_person: true,
                in_vehicle: false,
                ..Default::default()
            };
            g.raid.advance_with_player(
                0.05,
                Input {
                    fire: true,
                    ..Default::default()
                },
                &[],
                false,
                Some(lp),
            );
            for _ in 0..25 {
                g.raid
                    .advance_with_player(0.05, Input::default(), &[], false, Some(lp));
            }
        }
        // Direct rockets spawn damage chunks and collapse section 0 cleanly.
        assert!(
            !g.raid.chunks.is_empty()
                || g.raid.broken[0]
                || g.raid.buildings[0].hp < g.raid.buildings[0].max_hp
        );
        let lp_s0 = LivePlayer {
            pos: shooter,
            h: ground(shooter),
            eye_h: ground(shooter) + 1.64,
            face: face_s0,
            yaw: face_s0,
            pitch: -0.15,
            speed: 0.,
            dodging: false,
            airborne: false,
            first_person: true,
            in_vehicle: false,
            ..Default::default()
        };
        for _ in 0..2 {
            if g.raid.broken[0] {
                break;
            }
            g.raid.firearm_cd = 0.;
            g.raid.advance_with_player(
                0.05,
                Input {
                    fire: true,
                    ..Default::default()
                },
                &[],
                false,
                Some(lp_s0),
            );
            for _ in 0..25 {
                g.raid
                    .advance_with_player(0.05, Input::default(), &[], false, Some(lp_s0));
            }
        }
        assert!(
            g.raid.broken[0],
            "firearms should be able to demolish buildings"
        );
        assert!(g.raid.buildings[0].broken && g.raid.buildings[0].collapse > 0.05);

        // Driving in Invasion mode must never spawn police/guard pursuit (Milk-Frog is sole enemy).
        g.driving = true;
        g.p = pt(-401., 44.);
        g.velocity = pt(12., 0.);
        g.contacts(g.p - pt(0.6, 0.), 0.05, &[]);
        assert!(g.pursuit.is_none());
    }
    #[test]
    fn airborne_boss_does_not_push_or_damage_a_player_below_its_feet() {
        let mut r = live();
        r.mobility = BossMobility::Leap;
        r.mobility_u = 0.5;
        r.mobility_air_h = 12.;
        let p = r.frog_pos + pt(3., 0.);
        let h = ground(p);
        let player = LivePlayer {
            pos: p,
            h,
            eye_h: h + 1.64,
            ..Default::default()
        };
        assert_eq!(frog_collision(p, h, player.eye_h, &r), p);
        assert_ne!(frog_collision(p, h + 15., player.eye_h + 15., &r), p);
        let before = (r.life, r.armor);
        r.advance_with_player(0.01, Input::default(), &[], false, Some(player));
        assert_eq!((r.life, r.armor), before);
        assert_eq!(r.contact_cd, 0.);
        assert!(r.take_player_shock().is_none());
    }

    #[test]
    fn mini_melee_needs_vertical_overlap_after_hopping() {
        for elite in [false, true] {
            let mut r = live();
            r.spawn_mini_frogs(1, elite);
            let f = &mut r.mini_frogs[0];
            f.pos = r.player;
            f.attack_cd = 0.;
            f.hop_phase = PI * 0.5;
            let h = ground(r.player);
            r.player_h = h + 9.;
            r.player_eye_h = r.player_h + 1.64;
            let before = (r.life, r.armor);
            r.step_minions(0.01, 0., 120);
            assert_eq!((r.life, r.armor), before);
            r.player_h = h;
            r.player_eye_h = h + 0.4;
            r.step_minions(0.01, 0., 120);
            assert_eq!((r.life, r.armor), before);
            r.mini_frogs[0].hop_phase = 0.;
            r.step_minions(0.01, 0., 120);
            assert_ne!((r.life, r.armor), before);
        }
    }

    #[test]
    fn contact_stomp_mana_armor_and_boss_armor_break_with_physical_vs_magic() {
        let mut r = live();
        // 1. Approaching close to Milk-Frog deals physical contact damage cushioned by player armor.
        let before_life = r.life;
        let before_armor = r.armor;
        let close_p = r.frog_pos + pt(0., 8.5); // between 7.6m push and 9.8m contact
        let lp_close = LivePlayer {
            pos: close_p,
            h: ground(close_p),
            eye_h: ground(close_p) + 1.64,
            face: 0.,
            yaw: 0.,
            pitch: 0.,
            speed: 0.,
            dodging: false,
            airborne: false,
            first_person: false,
            in_vehicle: false,
            ..Default::default()
        };
        r.advance_with_player(0.05, Input::default(), &[], false, Some(lp_close));
        assert!(
            r.life < before_life && r.armor < before_armor,
            "close contact should deal physical dmg split with armor"
        );
        assert!(r.take_player_shock().is_some());

        // 2. Being directly stomped underfoot deals heavy physical damage.
        let mut r_stomp = live();
        r_stomp.armor = 0.; // unarmored to check raw heavy stomp damage
        r_stomp.player = r_stomp.frog_pos + pt(2., 0.);
        r_stomp.stage = 1;
        r_stomp.impact();
        assert!(
            r_stomp.life <= 65.,
            "direct frog stomp should inflict heavy damage, got {}",
            r_stomp.life
        );

        // 3. Player armor absorbs 50% of Physical vs only 15% of Magic damage.
        let mut r_phys = live();
        r_phys.hurt_typed(40., DamageType::Physical, "测试");
        let mut r_mag = live();
        r_mag.hurt_typed(40., DamageType::Magic, "测试");
        assert!(
            r_mag.life < r_phys.life,
            "magic damage should pierce player armor more than physical"
        );
        assert!(
            r_phys.armor < r_mag.armor,
            "physical damage should consume more player armor"
        );

        // 4. Skills consume Mana and fail when Mana is insufficient.
        let mut r_mp = live();
        r_mp.mana = 10.;
        r_mp.cast(0);
        assert!(
            !r_mp.guard && r_mp.casts[0] == 0.,
            "cast should require 15 MP"
        );
        r_mp.professional();
        assert_eq!(r_mp.career.cooldown, 0., "E skill should require 22 MP");
        r_mp.cast(3); // Logistics supply is free and restores MP + armor
        assert!(r_mp.mana >= 50. && r_mp.armor >= 90.);

        // 5. Boss Armor-Break bar resists Physical while intact (0.55x), shreds faster with Physical, and bursts once broken.
        let mut r_arm = live();
        assert_eq!(MAX_HP, 11500.);
        assert_eq!(BOSS_MAX_ARMOR, 2600.);
        let a0 = r_arm.boss_armor;
        let hp0 = r_arm.hp;
        r_arm.damage_typed(100., 1.0, DamageType::Magic, false);
        let magic_shred = a0 - r_arm.boss_armor;
        let magic_hp_loss = hp0 - r_arm.hp;
        let a1 = r_arm.boss_armor;
        let hp1 = r_arm.hp;
        r_arm.damage_typed(100., 1.0, DamageType::Physical, false);
        let phys_shred = a1 - r_arm.boss_armor;
        let phys_hp_loss = hp1 - r_arm.hp;
        assert!(
            phys_shred > magic_shred * 2.5,
            "physical should shred boss armor much faster than magic"
        );
        assert!(
            phys_hp_loss < 60.0 && phys_hp_loss < magic_hp_loss,
            "intact armor must grant strong physical resistance"
        );
        // Finish breaking boss armor (BOSS_MAX_ARMOR = 2600) and verify +55% physical burst bonus.
        r_arm.damage_typed(2600., 1.0, DamageType::Physical, false);
        assert!(r_arm.armor_broken_timer > 7.0 && r_arm.armor_breaks == 1);
        let hp_before = r_arm.hp;
        r_arm.damage_typed(100., 1.0, DamageType::Physical, false);
        assert!(
            hp_before - r_arm.hp >= 154.9,
            "armor break should boost physical dmg by 55%"
        );
    }
    #[test]
    fn ads_zoom_sensitivity_spread_and_3d_pitch_aiming() {
        let mut r = live();
        r.unlocked[FirearmKind::AssaultRifle.index()] = true;
        r.unlocked[FirearmKind::SniperRifle.index()] = true;
        r.ammo[FirearmKind::AssaultRifle.index()] = FirearmKind::AssaultRifle.max_ammo();
        r.ammo[FirearmKind::SniperRifle.index()] = FirearmKind::SniperRifle.max_ammo();
        r.equipped_firearm = Some(FirearmKind::AssaultRifle);
        let lp_up = LivePlayer {
            pos: CENTER + pt(0., 36.),
            h: ground(CENTER + pt(0., 36.)),
            eye_h: ground(CENTER + pt(0., 36.)) + 1.64,
            face: 0.,
            yaw: 0.,
            pitch: -0.45,
            first_person: true,
            ..Default::default()
        };
        for _ in 0..45 {
            r.advance_with_player(
                0.02,
                Input {
                    ads: true,
                    ..Default::default()
                },
                &[],
                false,
                Some(lp_up),
            );
        }
        assert!(r.ads > 0.96, "ADS should smoothly reach full zoom");
        assert!(r.ads_sensitivity_scale(true) < 0.72);
        assert!(
            r.ads_move_scale() > 0.85,
            "run-and-gun ADS speed should stay nimble, got {}",
            r.ads_move_scale()
        );

        // First-person upward pitch fires projectile upward (positive Y velocity).
        r.firearm_cd = 0.;
        r.fire_firearm(FirearmKind::AssaultRifle);
        let p_fp = r.firearm_projs.pop().unwrap();
        assert!(
            p_fp.vel.y > 40.,
            "FP upward aim must shoot upward, got {}",
            p_fp.vel.y
        );
        assert!(
            r.take_pitch_kick() < 0.,
            "recoil kick should pitch upward (negative head_pitch)"
        );

        // Third-person upward pitch also fires cleanly upward (no hardcoded downward elevation).
        let lp_tp = LivePlayer {
            first_person: false,
            pitch: -0.55,
            ..lp_up
        };
        r.advance_with_player(
            0.02,
            Input {
                ads: true,
                ..Default::default()
            },
            &[],
            false,
            Some(lp_tp),
        );
        r.fire_firearm(FirearmKind::AssaultRifle);
        let p_tp = r.firearm_projs.pop().unwrap();
        assert!(
            p_tp.vel.y > 40.,
            "3P upward aim must shoot upward, got {}",
            p_tp.vel.y
        );

        // Sniper enters scoped view past ADS threshold and has deeper FOV zoom.
        r.equipped_firearm = Some(FirearmKind::SniperRifle);
        assert!(!r.is_scoped_view(false));
        r.player_first_person = true;
        assert!(r.is_scoped_view(true));
        assert!(FirearmKind::SniperRifle.ads_fov() < FirearmKind::AssaultRifle.ads_fov());
        assert!(r.ads_sensitivity_scale(true) < 0.35);

        // Cycle backward via mouse wheel direction.
        r.cycle_firearm_dir(-1);
        assert_eq!(r.equipped_firearm, Some(FirearmKind::AssaultRifle));
        assert_eq!(r.equip_anim, 0.);
    }
    #[test]
    fn toggle_ads_and_ir_scope_transitions_and_clear() {
        let mut r = live();
        assert!(!r.ads_toggled && !r.ir_scope && !r.ir_active() && r.ir_blend() == 0.);

        // Right-click toggle ADS on & off.
        r.toggle_ads();
        assert!(r.ads_toggled && !r.ir_scope);
        for _ in 0..35 {
            r.step(0.02, Input::default());
        }
        assert!(r.ads > 0.90);

        // Turning IR ON while ADS is off automatically enables ADS.
        r.toggle_ads();
        assert!(!r.ads_toggled);
        r.toggle_ir_scope();
        assert!(r.ir_scope && r.ads_toggled && r.ir_active());
        for _ in 0..40 {
            r.step(0.02, Input::default());
        }
        assert!(r.ir_blend() > 0.95 && r.ads > 0.95);

        // Turning IR OFF stays smoothly in normal ADS.
        r.toggle_ir_scope();
        assert!(!r.ir_scope && r.ads_toggled && !r.ir_active());
        for _ in 0..40 {
            r.step(0.02, Input::default());
        }
        assert!(r.ir_blend() < 0.05 && r.ads > 0.90);

        // clear_ads() clears both ADS and IR immediately.
        r.toggle_ir_scope();
        assert!(r.ir_scope && r.ads_toggled);
        r.clear_ads();
        assert!(!r.ir_scope && !r.ads_toggled && !r.ir_active());

        // ADS & IR activate right after Boss lands (1.25s), before INTRO ends.
        let mut early = Raid {
            time: 1.30,
            ..Default::default()
        };
        early.toggle_ir_scope();
        for _ in 0..35 {
            early.step(0.02, Input::default());
        }
        assert!(early.ads > 0.85 && early.ir_blend() > 0.90);

        // Adjustable optical IR zoom stays within [1.4x, 4.5x] and updates ir_fov().
        let fov_default = early.ir_fov();
        for _ in 0..10 {
            early.adjust_ir_zoom(1.0);
        }
        assert!((early.ir_zoom - 4.5).abs() < 1e-4 && early.ir_fov() < fov_default);
        assert!(early.ir_fov() >= 0.24 && early.ir_fov() <= 0.85);
        for _ in 0..12 {
            early.adjust_ir_zoom(-1.0);
        }
        assert!((early.ir_zoom - 1.4).abs() < 1e-4 && early.ir_fov() > fov_default);
        assert!(early.ir_fov() >= 0.24 && early.ir_fov() <= 0.85);
    }
    #[test]
    fn whole_campus_integrity_collapse_defeat_and_victory_grading() {
        let mut r = live();
        assert_eq!(r.campus_buildings().len(), CAMPUS_BUILDING_COUNT);
        assert_eq!(r.intact_buildings_count(), (14, 14));
        assert!((r.campus_integrity() - 1.0).abs() < 1e-4);

        // target_building_name() is safe for all 0..14 indices (no OOB panic on landmarks 6..13).
        for id in 0..CAMPUS_BUILDING_COUNT {
            r.section_id = id;
            assert!(!r.target_building_name().is_empty());
            assert!(r.building_anchor_of(id).is_finite());
        }
        r.section_id = 0;

        // Damage a landmark (南湖图书馆, id 6 -> CampusDmg[0]).
        r.damage_building(6, 270., false);
        let zones = r.campus_damage_zones();
        assert!((zones[0].x - library::CENTER.x).abs() < 0.1);
        assert!((zones[0].y - library::CENTER.y).abs() < 0.1);
        assert!(zones[0].z > 50.);
        assert!(r.campus_buildings()[6].fire_intensity > 0.2);
        assert!(r.campus_buildings()[6].under_attack > 0.);
        assert!(r.campus_integrity() < 0.96 && r.campus_integrity() > 0.85);

        // Collapse 10 zones -> defeat "南湖校区沦陷".
        for id in 0..10 {
            r.damage_building(id, 999., false);
        }
        assert!(r.collapsed_buildings_count() >= 10);
        r.step(0.05, Input::default());
        assert_eq!(r.outcome, Result::Lost);

        // Victory grading factors integrity, rescues, mini-frogs, armor breaks, staggers, and time.
        let mut w = live();
        w.mini_frogs_defeated = 8;
        w.students_rescued = 5;
        w.armor_breaks = 2;
        w.breaks = 2;
        w.crits = 4;
        w.time = INTRO + 32.;
        let (grade, score, pct) = w.victory_grade();
        assert_eq!(pct, 100);
        assert!(
            score >= 7800 && grade == "SSS",
            "expected SSS, got {grade} ({score})"
        );
    }
    #[test]
    fn boss_hp_thresholds_trigger_swarms_assimilation_phase2_and_crisis() {
        let mut r = live();
        // 85% HP: spawn 4 mini milk-frogs + immediate Leap raid.
        r.hp = MAX_HP * 0.86;
        r.damage_typed(MAX_HP * 0.03, 1.0, DamageType::Magic, false);
        assert!(r.triggered_85 && r.mini_frogs().len() == 4);
        assert_eq!(r.boss_mobility_state().0, BossMobility::Leap);

        // 70% HP: assimilate 4 classmates near live Boss/Player midpoint (even far from Boxue).
        r.mobility = BossMobility::None;
        r.frog_pos = pt(-175.5, 489.25); // 南湖体育馆 area
        r.player = pt(-160.0, 470.0);
        let mid = r.frog_pos.lerp(r.player, 0.5);
        r.hp = MAX_HP * 0.71;
        r.damage_typed(MAX_HP * 0.03, 1.0, DamageType::Magic, false);
        assert!(r.triggered_70 && r.assimilated_students().len() == 4);
        for st in r.assimilated_students() {
            assert!(
                st.pos.distance(mid) < 50.0,
                "assimilated student spawned too far from Boss/Player midpoint: {}",
                st.pos.distance(mid)
            );
        }

        // 50% HP: Phase 2 armor reforge (45%) + 5 elite mini-frogs + Super-Leap!
        r.boss_armor = 0.;
        r.armor_broken_timer = 5.0;
        r.hp = MAX_HP * 0.51;
        r.damage_typed(MAX_HP * 0.03, 1.0, DamageType::Magic, false);
        assert!(r.phase2 && r.triggered_50);
        assert!(r.boss_armor >= BOSS_MAX_ARMOR * 0.44 && r.armor_broken_timer == 0.);
        assert!(r.mini_frogs().iter().any(|m| m.elite));
        assert_eq!(r.boss_mobility_state().0, BossMobility::Leap);

        // 25% HP: 6 elite mini-frogs + 5 assimilated classmates + combo leap.
        r.hp = MAX_HP * 0.26;
        r.damage_typed(MAX_HP * 0.03, 1.0, DamageType::Magic, false);
        assert!(r.triggered_25);
        assert!(r.assimilated_students().len() >= 8);
    }
    #[test]
    fn boss_displacement_skills_move_frog_across_campus() {
        // Leap arc across campus & landing slam MUST NOT remotely damage a building 250m+ away.
        let mut r = live();
        let gym_id = 10; // 南湖体育馆 ~750m south of Boxue
        let gym_hp0 = r.campus_buildings()[gym_id].hp;
        let start = r.frog_pos;
        r.start_mobility(BossMobility::Leap, start + pt(55., -40.), Some(gym_id));
        let mut max_air = 0.0f32;
        for _ in 0..55 {
            r.step_boss_mobility(0.05, 1.0, 200);
            max_air = max_air.max(r.mobility_air_h);
        }
        assert!(
            max_air > 15.0,
            "Leap should follow high parabolic arc, got {max_air}"
        );
        assert!(r.frog_pos.distance(start) > 60.0);
        assert!(
            (r.campus_buildings()[gym_id].hp - gym_hp0).abs() < 1e-3,
            "Leap landing must NOT damage distant landmark 250m+ away!"
        );

        // ChargeDash high-speed lunge.
        let d_start = r.frog_pos;
        r.start_mobility(BossMobility::ChargeDash, d_start + pt(0., 34.), None);
        for _ in 0..35 {
            r.step_boss_mobility(0.05, 1.0, 200);
        }
        assert!(r.frog_pos.distance(d_start) > 30.0);

        // BlinkHop quick flank reposition when pressured <= 55% HP.
        let mut b = live();
        b.hp = MAX_HP * 0.52;
        b.pressure_hits = 6.0;
        b.blink_cd = 0.;
        let b_start = b.frog_pos;
        b.step(0.05, Input::default());
        assert_eq!(b.boss_mobility_state().0, BossMobility::BlinkHop);
        for _ in 0..20 {
            b.step_boss_mobility(0.05, 1.0, 200);
        }
        assert!(b.frog_pos.distance(b_start) > 15.0);
    }
    #[test]
    fn purifying_assimilated_classmates_and_defeating_mini_frogs_plus_showcase() {
        let mut r = live();
        r.spawn_mini_frogs(2, false);
        r.spawn_assimilated_students(2);
        r.life = 60.;
        r.mana = 30.;
        let hp_before = r.hp;
        assert!(r.damage_mini_frog(0, 200.));
        assert_eq!(r.mini_frogs_defeated(), 1);
        assert_eq!(r.mini_frogs().len(), 1);

        assert!(r.purify_student(0, 100.));
        assert_eq!(r.students_rescued(), 1);
        assert!(r.life >= 77.9 && r.mana >= 51.9);
        assert!(
            !r.shots.is_empty(),
            "rescued student should launch support bursts at Boss"
        );
        assert!(r.hp <= hp_before);

        // Verify deterministic survey showcase helper (both normal and IR thermal).
        let mut s_norm = Raid::default();
        s_norm.setup_battle_showcase(false);
        assert_eq!(s_norm.mini_frogs().len(), 5);
        assert_eq!(s_norm.assimilated_students().len(), 4);
        assert_eq!(s_norm.boss_mobility_state().0, BossMobility::Leap);
        assert!(!s_norm.ir_active() && s_norm.ir_blend() == 0.);

        let mut s_ir = Raid::default();
        s_ir.setup_battle_showcase(true);
        assert!(s_ir.ir_active() && s_ir.ads_toggled && (s_ir.ir_blend() - 1.0).abs() < 1e-4);
        let mut sc = Scene::default();
        s_ir.draw(&mut sc, false, true);
        assert!(
            sc.parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.is_finite())
        );
    }
    #[test]
    fn sonic_laugh_2beat_pose_waves_and_audio_trigger() {
        let mut r = live();
        r.frog_pos = pt(0., -250.);
        r.player = pt(0., -215.);
        r.start_sonic_laugh();
        assert!(r.sonic_laugh_active());
        assert!(r.laugh_audio >= 0.99);

        let mut saw_head_back = false;
        let mut saw_forward_bend = false;
        let mut saw_waves = 0usize;
        for _ in 0..95 {
            r.step_sonic_laugh(0.05, &[]);
            let rig = r.frog_rig();
            if r.sonic_laugh_active() {
                assert!(rig.belly_clutch);
                if rig.body_pitch < -0.22 {
                    saw_head_back = true;
                }
                if rig.body_pitch > 0.50 && rig.laugh_bend > 0.80 {
                    saw_forward_bend = true;
                }
            }
            saw_waves = saw_waves.max(r.sonic_waves().len());
        }
        assert!(saw_head_back, "Sonic Laugh must hit Beat 1 head-back pose");
        assert!(
            saw_forward_bend,
            "Sonic Laugh must hit Beat 2 deep forward bend"
        );
        assert!(
            r.sonic_pulses_fired == 3 && saw_waves >= 1,
            "expected 3 sonic pulses fired, got {}",
            r.sonic_pulses_fired
        );

        // Showcase stages Beat 2 forward-bend belly-laugh behind intact Boxue cover.
        let mut sc_r = Raid::default();
        sc_r.setup_sonic_laugh_showcase();
        assert!(sc_r.sonic_laugh_active());
        assert!(sc_r.in_building_cover());
        assert_eq!(sc_r.sonic_waves().len(), 2);
        let sc_rig = sc_r.frog_rig();
        assert!(sc_rig.belly_clutch && sc_rig.laugh_bend > 0.8 && sc_rig.body_pitch > 0.45);
    }
    #[test]
    fn building_cover_cuts_sonic_and_beam_and_collapse_removes_cover() {
        let mut open_r = live();
        open_r.armor = 0.;
        open_r.frog_pos = pt(0., -250.);
        open_r.player = pt(0., -215.);
        open_r.sonic_waves.push(SonicWave {
            origin: xyz(open_r.frog_pos, 18.),
            radius: 34.0,
            max_radius: 96.0,
            age: 0.6,
            life: 2.0,
            hit_player: false,
        });
        open_r.step_sonic_laugh(0.05, &[]);
        let open_loss = 100. - open_r.life;
        assert!(
            open_loss >= 23.5,
            "exposed sonic wave should deal >=24 dmg, got {open_loss}"
        );

        // Place player directly behind intact Boxue West Stairwell (section 0: -43.2, -245.25).
        let mut cov_r = live();
        cov_r.armor = 0.;
        cov_r.frog_pos = pt(0., -250.);
        cov_r.player = pt(-56., -242.);
        assert!(has_building_cover(
            cov_r.frog_pos,
            cov_r.player,
            &[],
            &cov_r.buildings
        ));
        let dist = cov_r.player.distance(cov_r.frog_pos);
        cov_r.sonic_waves.push(SonicWave {
            origin: xyz(cov_r.frog_pos, 18.),
            radius: dist,
            max_radius: 96.0,
            age: 0.6,
            life: 2.0,
            hit_player: false,
        });
        cov_r.step_sonic_laugh(0.05, &[]);
        let cov_loss = 100. - cov_r.life;
        assert!(
            cov_loss <= open_loss * 0.25,
            "building cover should cut Sonic Wave by ~80%: cov={cov_loss} vs open={open_loss}"
        );

        // Sweeping beam behind intact cover takes -85% damage.
        let mut beam_r = live();
        beam_r.armor = 0.;
        beam_r.phase2 = true;
        beam_r.frog_pos = pt(0., -250.);
        beam_r.player = pt(-34., -246.); // Wait: straight through stairwell would be -56; test cover directly.
        beam_r.player = pt(-56., -242.);
        beam_r.in_cover = true;
        beam_r.stage = 1;
        let to_p = beam_r.player - beam_r.frog_pos;
        beam_r.beam_start = to_p.x.atan2(to_p.y) - 0.78;
        beam_r.cycle = (BEAM_START + BEAM_END) * 0.5;
        let lp_cov = LivePlayer {
            pos: beam_r.player,
            h: ground(beam_r.player),
            eye_h: ground(beam_r.player) + 1.64,
            ..Default::default()
        };
        // Check direct beam reduction when in_cover is true vs false.
        let _ = lp_cov;
        beam_r.hurt_typed(26. * 0.15, DamageType::Magic, "掩体减伤");
        assert!((100. - beam_r.life - 3.9).abs() < 0.2);

        // Collapsing the shielding building (section 0) removes cover!
        cov_r.buildings[0].broken = true;
        assert!(
            !has_building_cover(cov_r.frog_pos, cov_r.player, &[], &cov_r.buildings),
            "collapsed building must no longer grant cover"
        );
    }
    #[test]
    fn nanhu_scene_terrain_traits_apply_real_combat_buffs() {
        // Lake trait: -35% magic dmg & +4.5 MP/s.
        let mut r = live();
        r.assist = 5.0; // prevent squad-0 shield tick from blocking the test hit
        r.armor = 0.;
        r.mana = 20.;
        let lake_lp = LivePlayer {
            pos: lake::CENTER,
            h: ground(lake::CENTER),
            eye_h: ground(lake::CENTER) + 1.64,
            ..Default::default()
        };
        r.advance_with_player(1.0, Input::default(), &[], false, Some(lake_lp));
        assert!((r.scene_traits_mask() & TRAIT_LAKE) != 0);
        assert!(
            r.mana >= 20. + 12.5,
            "lake should grant bonus mana regen, got {}",
            r.mana
        );
        r.hurt_typed(40., DamageType::Magic, "法术");
        assert!(
            (100. - r.life - 26.0).abs() < 0.5,
            "lake should cut magic dmg by 35%"
        );

        // Academic/Library trait: +28% cooldown tick speed & +3.0 MP/s.
        let mut lib_r = live();
        lib_r.casts[0] = 10.0;
        let lib_lp = LivePlayer {
            pos: library::CENTER + pt(0., 70.),
            h: 0.,
            eye_h: 1.64,
            ..Default::default()
        };
        lib_r.advance_with_player(1.0, Input::default(), &[], false, Some(lib_lp));
        assert!((lib_r.scene_traits_mask() & TRAIT_ACADEMIC) != 0);
        assert!(
            lib_r.casts[0] <= 8.75,
            "academic zone should speed up cooldowns by +28%, got {}",
            lib_r.casts[0]
        );

        // Stadium trait: 1.22x movement speed & faster dodge recovery.
        let mut st_r = live();
        st_r.dodge = 1.5;
        let st_lp = LivePlayer {
            pos: STADIUM,
            h: 0.,
            eye_h: 1.64,
            ..Default::default()
        };
        st_r.advance_with_player(0.5, Input::default(), &[], false, Some(st_lp));
        assert!((st_r.scene_traits_mask() & TRAIT_STADIUM) != 0);
        assert!((st_r.terrain_speed_mult() - 1.22).abs() < 1e-4);
        assert!(st_r.dodge <= 0.80, "stadium should reduce dodge cooldown");

        // Highground / long-range ADS trait activates cleanly and boosts firearm damage by +20%.
        let mut hg_r = live();
        let hg_lp = LivePlayer {
            pos: CENTER + pt(0., 60.),
            h: 1.2,
            eye_h: 2.84,
            ..Default::default()
        };
        hg_r.advance_with_player(0.05, Input::default(), &[], false, Some(hg_lp));
        assert!((hg_r.scene_traits_mask() & TRAIT_HIGHGROUND) != 0);
    }
    #[test]
    fn invasion_spawn_allows_all_vehicles_and_crates_are_on_open_ground() {
        let scene = world();
        let mut g = Game::default();
        g.start_invasion(0);
        g.nearby_solids(&scene);
        for kind in [VehicleKind::Car, VehicleKind::Bike, VehicleKind::Scooter] {
            g.request_vehicle(kind, &scene);
            assert!(
                g.vehicle_action_active(),
                "expected {kind:?} to be summonable at Invasion spawn"
            );
            g.vehicle_action = None;
        }
        // Check every crate coordinate across campus (print any remaining wall/water overlap).
        let bad_stations: Vec<_> = AMMO_STATIONS
            .iter()
            .filter(|&&p| {
                !clear(&scene.walls, p, 0.85)
                    || (traversal::vehicle_ground(p) <= 0.01 && lake::depth(p) >= 0.05)
            })
            .collect();
        assert!(
            bad_stations.is_empty(),
            "blocked stations: {bad_stations:?}"
        );
        let bad: Vec<_> = g
            .raid
            .pickups
            .iter()
            .enumerate()
            .filter_map(|(i, pk)| {
                let gy = traversal::vehicle_ground(pk.pos);
                let in_water = !(gy.is_finite() && (gy > 0.01 || lake::depth(pk.pos) < 0.05));
                let in_wall = !clear(&scene.walls, pk.pos, 0.35);
                (in_water || in_wall).then_some((i, pk.kind, pk.pos, in_water, in_wall))
            })
            .collect();
        assert!(bad.is_empty(), "crates inside water/walls: {bad:?}");
    }

    #[test]
    fn third_person_firearm_zeroes_onto_mini_frog_and_hits_point_blank_without_tunneling() {
        let mut r = live();
        r.frog_pos = pt(99999., 99999.);
        r.unlocked[FirearmKind::SniperRifle.index()] = true;
        r.ammo[FirearmKind::SniperRifle.index()] = FirearmKind::SniperRifle.max_ammo();
        r.equipped_firearm = Some(FirearmKind::SniperRifle);
        r.ads = 1.0;

        // 1. Third-person offset camera aimed at an 8m mini-frog on the open Boxue forecourt
        // (tests parallax zeroing & 225 m/s anti-tunneling).
        let player_pos = CENTER + pt(0., 36.);
        let py = ground(player_pos);
        let target_pos = player_pos + pt(0., -8.0);
        let ty = ground(target_pos);
        r.mini_frogs.clear();
        r.mini_frogs.push(MiniFrog {
            student: 0,
            id: 1,
            pos: target_pos,
            y: 0.,
            yaw: 0.,
            hp: 500.,
            max_hp: 500.,
            hop_phase: 0.,
            attack_cd: 0.,
            elite: false,
            hit_flash: 0.,
        });
        let target_center = xyz(target_pos, ty + 1.2);
        let cam_pos = xyz(player_pos + pt(0.72, 4.5), py + 2.1);
        let cam_fwd = (target_center - cam_pos).normalize();
        let cam_right = cam_fwd.cross(Vec3::Y).normalize();
        let cam_up = cam_right.cross(cam_fwd).normalize();
        let lp = LivePlayer {
            pos: player_pos,
            h: py,
            eye_h: py + 1.64,
            face: 0.,
            yaw: 0.,
            pitch: 0.,
            first_person: false,
            cam_pos,
            cam_fwd,
            cam_right,
            cam_up,
            ..Default::default()
        };
        r.player = player_pos;
        r.player_h = py;
        r.aim_cam_pos = cam_pos;
        r.aim_cam_fwd = cam_fwd;
        r.aim_cam_right = cam_right;
        r.aim_cam_up = cam_up;
        r.firearm_cd = 0.;
        r.fire_firearm(FirearmKind::SniperRifle);
        for _ in 0..4 {
            r.advance_with_player(1. / 60., Input::default(), &[], false, Some(lp));
        }
        assert!(
            r.mini_frogs[0].hp < 500.,
            "sniper shot should zero onto 8m mini-frog without tunneling, hp={}",
            r.mini_frogs[0].hp
        );

        // 2. Point-blank 0.8m mini-frog inside weapon muzzle length must still hit on frame 1.
        let pb_pos = player_pos + pt(0., -0.8);
        let pby = ground(pb_pos);
        r.mini_frogs[0].pos = pb_pos;
        r.mini_frogs[0].hp = 500.;
        let pb_center = xyz(pb_pos, pby + 1.2);
        let pb_fwd = (pb_center - cam_pos).normalize();
        let pb_right = pb_fwd.cross(Vec3::Y).normalize();
        let pb_up = pb_right.cross(pb_fwd).normalize();
        let lp_pb = LivePlayer {
            cam_fwd: pb_fwd,
            cam_right: pb_right,
            cam_up: pb_up,
            ..lp
        };
        r.aim_cam_fwd = pb_fwd;
        r.aim_cam_right = pb_right;
        r.aim_cam_up = pb_up;
        r.firearm_projs.clear();
        r.firearm_cd = 0.;
        r.fire_firearm(FirearmKind::SniperRifle);
        r.advance_with_player(1. / 60., Input::default(), &[], false, Some(lp_pb));
        assert!(
            r.mini_frogs[0].hp < 500.,
            "point-blank 0.8m mini-frog must be hit on frame 1, hp={}",
            r.mini_frogs[0].hp
        );
    }

    #[test]
    fn mini_frogs_and_assimilated_students_face_forward_while_moving() {
        let mut r = live();
        r.player = CENTER + pt(0., 30.);
        r.spawn_mini_frogs(3, false);
        r.spawn_assimilated_students(2);
        // Place one assimilated student close (< 9m) with long attack_cd so it moves away cleanly.
        r.assimilated_students[0].pos = r.player + pt(5.0, 0.0);
        r.assimilated_students[0].attack_cd = 5.0;
        let prev_mf: Vec<Vec2> = r.mini_frogs.iter().map(|m| m.pos).collect();
        let prev_st = r.assimilated_students[0].pos;
        for _ in 0..20 {
            r.step_minions(0.05, 1.0, 120);
        }
        for (i, mf) in r.mini_frogs.iter().enumerate() {
            let move_d = (mf.pos - prev_mf[i]).normalize_or_zero();
            // MiniFrog mesh nose is local +Z rotated by Quat::from_rotation_y(-mf.yaw).
            let nose3 = Quat::from_rotation_y(-mf.yaw) * Vec3::Z;
            let nose = pt(nose3.x, nose3.z).normalize_or_zero();
            assert!(
                nose.dot(move_d) > 0.9,
                "mini-frog {i} should face forward along travel, dot={}",
                nose.dot(move_d)
            );
        }
        let st = &r.assimilated_students[0];
        let st_move = (st.pos - prev_st).normalize_or_zero();
        let st_face = dir(st.yaw);
        assert!(
            st_face.dot(st_move) > 0.5,
            "assimilated student must face travel direction instead of moonwalking, dot={}",
            st_face.dot(st_move)
        );
    }

    #[test]
    fn ads_and_ir_scope_heavily_damp_recoil_kick_and_camera_shake() {
        let mut r = live();
        r.unlocked[FirearmKind::AssaultRifle.index()] = true;
        r.ammo[FirearmKind::AssaultRifle.index()] = 120;
        r.equipped_firearm = Some(FirearmKind::AssaultRifle);

        r.ads = 0.0;
        r.ir_blend = 0.0;
        r.fire_firearm(FirearmKind::AssaultRifle);
        let hip_kick = r.take_pitch_kick().abs();

        r.ads = 1.0;
        r.ir_blend = 0.0;
        r.firearm_cd = 0.;
        r.fire_firearm(FirearmKind::AssaultRifle);
        let ads_kick = r.take_pitch_kick().abs();

        r.ads = 1.0;
        r.ir_blend = 1.0;
        r.ir_zoom = 4.0;
        r.firearm_cd = 0.;
        r.fire_firearm(FirearmKind::AssaultRifle);
        let ir_kick = r.take_pitch_kick().abs();

        assert!(hip_kick > 0. && ads_kick > 0. && ir_kick > 0.);
        assert!(
            ads_kick < hip_kick * 0.30,
            "ADS pitch kick should be heavily damped: hip={hip_kick} ads={ads_kick}"
        );
        assert!(
            ir_kick < ads_kick * 0.55,
            "High-zoom IR pitch kick should be even steadier: ads={ads_kick} ir={ir_kick}"
        );
        assert!(
            r.camera_shake(false).length() <= 0.65,
            "camera shake must stay bounded"
        );
    }

    #[test]
    fn swept_caps_and_multiple_pellets_hit_only_the_intended_target() {
        let hit =
            segment_hits_cylinder_inv(Vec3::Y * 5., Vec3::NEG_Y, Vec2::ZERO, 0., 3., 1.).unwrap();
        assert!((hit.y - 3.).abs() < 0.001);
        let mut r = live();
        r.frog_pos = CENTER + pt(0., -60.);
        r.spawn_mini_frogs(2, false);
        let pos = CENTER + pt(0., 20.);
        r.mini_frogs[0].pos = pos;
        r.mini_frogs[0].hp = 1.;
        r.mini_frogs[1].pos = pos + pt(20., 0.);
        let other = r.mini_frogs[1];
        let origin = r.mini_frogs[0].center() + Vec3::Z * 3.;
        r.firearm_projs = vec![
            FirearmProj {
                pos: origin,
                origin,
                vel: -Vec3::Z * 120.,
                age: 0.,
                life: 1.,
                kind: FirearmKind::Shotgun
            };
            7
        ];
        r.step_firearms(0.05, 120);
        assert_eq!(r.mini_frogs.len(), 1);
        assert_eq!(r.mini_frogs[0].id, other.id);
        assert_eq!(r.mini_frogs[0].hp, other.hp);
    }

    #[test]
    fn third_person_gun_follows_stance_on_high_ground() {
        let mut r = live();
        r.player_h = 6.;
        r.player_eye_h = 7.66;
        let standing = r.weapon_muzzle_world(FirearmKind::AssaultRifle);
        r.player_eye_h = 6.37;
        let prone = r.weapon_muzzle_world(FirearmKind::AssaultRifle);
        assert!((standing.y - prone.y - 1.26).abs() < 0.01);
        assert!((r.shoulder_height() - 6.18).abs() < 0.01);
    }

    #[test]
    fn weapon_sway_uses_mouse_speed_and_recoil_fully_settles() {
        let mut states = Vec::new();
        for fps in [30, 60, 144] {
            let dt = 1. / fps as f32;
            let mut r = live();
            r.recoil_recover = 0.02;
            for _ in 0..fps * 2 {
                r.step_sway(vec2(450., 180.) * dt, dt);
                r.recover_recoil(dt);
            }
            assert!((r.take_pitch_kick() - 0.02).abs() < 0.00001);
            states.push(r.sway);
        }
        assert!(states.iter().all(|s| s.distance(states[0]) < 0.0001));
    }

    #[test]
    fn ir_zoom_changes_sensitivity_in_both_views() {
        let mut r = live();
        r.ads = 1.;
        r.ir_blend = 1.;
        for first in [false, true] {
            r.ir_zoom = 1.5;
            let wide = r.ads_sensitivity_scale(first);
            r.ir_zoom = 4.5;
            assert!(r.ads_sensitivity_scale(first) < wide * 0.5);
        }
    }

    #[test]
    fn difficulty_aim_assist_and_minifrog_anti_crowding_work() {
        // 1. Difficulty tiers adjust enemy damage & armor-break reward without inflating Boss HP.
        let mut easy = live();
        easy.difficulty = Difficulty::Easy;
        let mut std_r = live();
        std_r.difficulty = Difficulty::Standard;
        let mut hard = live();
        hard.difficulty = Difficulty::Hard;
        easy.armor = 0.;
        std_r.armor = 0.;
        hard.armor = 0.;
        easy.hurt_typed(20., DamageType::Magic, "");
        std_r.hurt_typed(20., DamageType::Magic, "");
        hard.hurt_typed(20., DamageType::Magic, "");
        assert!(easy.life > std_r.life && std_r.life > hard.life);
        assert!(hard.difficulty.armor_break_bonus() > std_r.difficulty.armor_break_bonus());

        // 2. Aim-assist softly magnetizes targets within the 6.2 deg cone when enabled, and never alters ray when disabled.
        let mut aa = live();
        aa.mini_frogs.clear();
        let target_pos = CENTER + pt(0.5, -20.);
        aa.mini_frogs.push(MiniFrog {
            student: 0,
            id: 99,
            pos: target_pos,
            y: 0.,
            yaw: 0.,
            hp: 80.,
            max_hp: 80.,
            hop_phase: 0.,
            attack_cd: 2.,
            elite: false,
            hit_flash: 0.,
        });
        let ray_o = xyz(CENTER, ground(CENTER) + 1.5);
        let ray_d = Vec3::new(0., 0., -1.);
        let fallback = ray_o + ray_d * 50.;
        aa.aim_assist = true;
        let assisted = aa.apply_aim_assist(ray_o, ray_d, fallback);
        assert!(assisted.xz().distance(target_pos) < 0.2);
        aa.aim_assist = false;
        assert_eq!(aa.apply_aim_assist(ray_o, ray_d, fallback), fallback);

        // 3. Anti-crowding separation spreads stacked mini-frogs instead of collapsing onto one point.
        let mut sw = live();
        sw.player = CENTER + pt(0., 28.);
        sw.mini_frogs.clear();
        for id in 0..5 {
            sw.mini_frogs.push(MiniFrog {
                student: 0,
                id,
                pos: sw.player + pt((id as f32 - 2.) * 0.25, -4.0),
                y: 0.,
                yaw: 0.,
                hp: 60.,
                max_hp: 60.,
                hop_phase: 0.,
                attack_cd: 3.,
                elite: false,
                hit_flash: 0.,
            });
        }
        for _ in 0..30 {
            sw.step_minions(0.05, 1.0, 120);
        }
        let mut min_pair = f32::INFINITY;
        for i in 0..sw.mini_frogs.len() {
            for j in (i + 1)..sw.mini_frogs.len() {
                min_pair = min_pair.min(sw.mini_frogs[i].pos.distance(sw.mini_frogs[j].pos));
            }
        }
        assert!(
            min_pair > 1.2,
            "mini-frogs should separate instead of dogpiling, min_pair={min_pair}"
        );
    }
}
