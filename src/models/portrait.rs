//! Stable outfits follow walkers through their ordinary walk and reaction poses.
use super::*;

#[derive(Clone, Copy)]
pub enum Walker {
    Student(usize),
    Teacher(usize),
}
impl Walker {
    pub(super) fn offset(self) -> f32 {
        let (Self::Student(i) | Self::Teacher(i)) = self;
        (i % 31) as f32 * 0.873
    }
    pub(super) fn shirt(self) -> u32 {
        match self {
            Self::Student(i) => [
                0xac503d, 0xd8bb8c, 0x36576a, 0xe8eadb, 0x3c3d49, 0x763636, 0x558073, 0x728bb4,
            ][i % 8],
            Self::Teacher(i) => [0x6f6845, 0x8b5050, 0x4e535b, 0xb99c76, 0x49716e, 0x374759][i % 6],
        }
    }
    pub(super) fn skin(self) -> u32 {
        let (Self::Student(i) | Self::Teacher(i)) = self;
        [0xe3af8c, 0xf0c0a0, 0xdca27c, 0xeab591, 0xda9c79][i % 5]
    }
    pub(crate) fn height(self) -> f32 {
        match self {
            Self::Student(i) => [0.96, 0.91, 0.98, 0.89, 1., 0.93, 0.985][i % 7],
            Self::Teacher(i) => [0.974, 0.915, 0.952, 0.935, 0.914, 0.986][i % 6],
        }
    }
    pub(crate) fn draw(
        self,
        s: &mut Scene,
        at: Vec3,
        yaw: f32,
        walk: (f32, f32),
        ride: Ride,
        near: bool,
    ) {
        let mark = street::mark(s);
        body(
            s,
            at.xz(),
            at.y,
            yaw,
            walk,
            ride,
            View::Walker(self, near, None),
        );
        self.scale(s, at, mark);
    }

    fn width(self) -> f32 {
        match self {
            Self::Teacher(i) => [0.97, 0.89, 1.1, 0.95, 0.94, 1.][i % 6],
            Self::Student(i) => [0.96, 0.9, 1., 0.875, 0.93][i % 5],
        }
    }

    // One half-cycle advances one step. The final mesh scales in Z as
    // well as X, so account for that scale before placing either foot.
    pub(crate) fn steps(self, distance: f32, speed: f32) -> (f32, f32) {
        let step = 0.47 + 0.13 * speed;
        (distance * PI / (step * self.width()), step / gait::MAX_STEP)
    }

    pub(crate) fn draw_route(
        self,
        s: &mut Scene,
        at: Vec3,
        yaw: f32,
        walk: (f32, f32),
        near: bool,
    ) {
        let mark = street::mark(s);
        let gait = gait::Gait::pedestrian(walk.0, walk.1, s.actor_time + self.offset());
        body(
            s,
            at.xz(),
            at.y,
            yaw,
            walk,
            Ride::Walk,
            View::Walker(self, near, Some(gait)),
        );
        self.scale(s, at, mark);
    }

    fn scale(self, s: &mut Scene, at: Vec3, mark: street::Mark) {
        let width = self.width();
        let scale = vec3(width, self.height(), width);
        for (i, m) in s.parts[mark.0..].iter_mut().enumerate() {
            for v in m.vertices.iter_mut().skip(if i == 0 { mark.1 } else { 0 }) {
                v.position = at + (v.position - at) * scale;
                v.normal = (v.normal.truncate() / scale)
                    .normalize_or_zero()
                    .extend(v.normal.w);
            }
        }
    }
}

pub(super) fn books(s: &mut Scene, bob: f32, near: bool, scarf: bool) {
    // Rest the bottom edges on the inside of the bent forearm.
    for (x, y, z, w, h, cover) in [
        (-0.09, 1.247, -0.174, 0.218, 0.285, 0xb45939),
        (
            -0.073,
            1.232,
            -0.205,
            0.202,
            0.261,
            if scarf { 0x385783 } else { 0x186462 },
        ),
    ] {
        s.cube(x, y + bob, z, w, h, 0.025, cover);
        if near {
            s.cube(
                x + 0.004,
                y + bob + 0.002,
                z,
                w - 0.006,
                h - 0.002,
                0.018,
                0xefe3c3,
            );
            s.cube(
                x,
                y + bob + h * 0.5 - 0.027,
                z - 0.013,
                w - 0.03,
                0.008,
                0.003,
                0xf6cc74,
            );
        }
    }
    if near {
        s.cube(-0.074, 1.279 + bob, -0.219, 0.118, 0.044, 0.003, 0xffedc4);
        for (i, w) in [0.078, 0.052].into_iter().enumerate() {
            s.cube(
                -0.073,
                1.285 + bob - i as f32 * 0.012,
                -0.222,
                w,
                0.004,
                0.002,
                0x396563,
            );
        }
        s.cube(-0.147, 1.23 + bob, -0.22, 0.008, 0.26, 0.003, 0xf1b85d);
    }
}

pub(super) fn military_uniform(s: &mut Scene, shirt: u32, near: bool) {
    let dark_khaki = dim_hex(shirt, 0.82);
    let leather = 0x4b2b16;
    let brass = 0xdeb552;
    let collar_red = 0xb3241c;
    let detail = if near { 14 } else { 8 };
    // Tailored Republic-era Zhongshan military tunic skirt.
    s.loft(
        0.,
        &[
            (0.80, 0., 0.214, 0.148),
            (0.87, 0., 0.218, 0.153),
            (0.96, 0., 0.204, 0.146),
            (1.06, 0., 0.188, 0.132),
        ],
        shirt,
        detail,
    );
    // Crisp high standing military collar + brass collar clasp.
    s.loft(
        0.,
        &[
            (1.435, -0.025, 0.104, 0.105),
            (1.485, -0.032, 0.088, 0.089),
            (1.512, -0.035, 0.080, 0.082),
            (1.512, -0.035, 0.058, 0.060),
        ],
        dark_khaki,
        detail,
    );
    s.cube(0., 1.486, -0.123, 0.024, 0.014, 0.012, brass);
    // Generalissimo crimson-and-gold collar tabs (红底金星领章).
    for side in [-1., 1.] {
        s.cube(side * 0.054, 1.486, -0.108, 0.052, 0.028, 0.016, collar_red);
        s.cube(side * 0.054, 1.486, -0.117, 0.044, 0.020, 0.005, brass);
        // Shoulder epaulets + brass button.
        s.cube(side * 0.155, 1.448, -0.020, 0.102, 0.016, 0.044, dark_khaki);
        s.ball(vec3(side * 0.118, 1.456, -0.020), Vec3::splat(0.011), brass);
        // Classic 4 buttoned military patch pockets (2 upper chest, 2 lower hip).
        s.cube(side * 0.108, 1.248, -0.149, 0.082, 0.096, 0.014, dark_khaki);
        s.cube(
            side * 0.108,
            1.288,
            -0.156,
            0.084,
            0.022,
            0.009,
            dim_hex(shirt, 0.76),
        );
        s.ball(vec3(side * 0.108, 1.278, -0.161), Vec3::splat(0.009), brass);
        s.cube(side * 0.118, 0.905, -0.152, 0.092, 0.104, 0.016, dark_khaki);
        s.cube(
            side * 0.118,
            0.949,
            -0.159,
            0.094,
            0.024,
            0.010,
            dim_hex(shirt, 0.76),
        );
    }
    // Vertical placket & 5 brass tunic buttons.
    s.cube(0., 1.22, -0.148, 0.026, 0.45, 0.010, dark_khaki);
    for y in [1.41, 1.32, 1.23, 1.14, 1.05] {
        s.ball(vec3(0., y, -0.156), Vec3::splat(0.012), brass);
    }
    // Wide leather officer waist belt + brass buckle.
    s.loft(
        0.,
        &[(0.972, 0., 0.214, 0.154), (1.032, 0., 0.212, 0.152)],
        leather,
        detail,
    );
    s.cube(0., 1.002, -0.158, 0.068, 0.058, 0.018, brass);
    s.cube(0., 1.002, -0.165, 0.042, 0.036, 0.008, leather);
    // Diagonal Sam Browne cross-strap (斜挎武装带) across chest and back.
    s.rod(
        vec3(0.148, 1.435, -0.105),
        vec3(-0.188, 1.005, -0.135),
        0.024,
        0.024,
        leather,
        8,
    );
    s.rod(
        vec3(-0.188, 1.005, 0.130),
        vec3(0.148, 1.435, 0.088),
        0.024,
        0.024,
        leather,
        8,
    );
    s.rod(
        vec3(0.148, 1.435, -0.105),
        vec3(0.148, 1.448, 0.088),
        0.024,
        0.024,
        leather,
        8,
    );
    // Left chest multi-color medal ribbon bar & star decoration.
    if near {
        s.cube(-0.106, 1.325, -0.154, 0.072, 0.022, 0.009, 0x26548a);
        s.cube(-0.106, 1.325, -0.159, 0.024, 0.020, 0.004, 0xb82e26);
        s.cube(-0.082, 1.325, -0.159, 0.018, 0.020, 0.004, brass);
        s.ball(
            vec3(-0.108, 1.242, -0.162),
            vec3(0.022, 0.022, 0.009),
            0xdce3eb,
        );
        s.ball(
            vec3(-0.108, 1.242, -0.168),
            vec3(0.011, 0.011, 0.006),
            brass,
        );
    }
}

pub(super) fn jacket(s: &mut Scene, shirt: u32, near: bool, scarf: bool) {
    let cream = 0xf5efdc;
    let navy = 0x1b3243;
    s.loft(
        0.,
        &[
            (0.817, 0., 0.218, 0.153),
            (0.876, 0., 0.222, 0.157),
            (0.973, 0., 0.213, 0.153),
            (1.093, 0., 0.186, 0.129),
        ],
        shirt,
        if near { 14 } else { 7 },
    );
    s.loft(
        0.,
        &[
            (1.425, -0.022, 0.104, 0.112),
            (1.483, -0.03, 0.087, 0.089),
            (1.481, -0.031, 0.057, 0.06),
        ],
        cream,
        12,
    );
    let left = vec3(-0.094, 1.462, -0.146);
    let right = vec3(0.094, 1.462, -0.146);
    let base = vec3(0., 1.177, -0.166);
    s.face([left, right, base, base], c(cream));
    for side in [-1., 1.] {
        let point = |x: f32, y, z| vec3(side * x, y, z);
        s.face(
            [
                point(0.078, 1.483, -0.13),
                point(0.161, 1.392, -0.14),
                point(0.114, 1.385, -0.16),
                base,
            ],
            c(dim_hex(shirt, 0.7)),
        );
        s.face(
            [
                point(0.067, 1.496, -0.116),
                point(0.108, 1.445, -0.141),
                point(0.057, 1.394, -0.17),
                point(0.008, 1.439, -0.16),
            ],
            c(cream),
        );
        if near {
            s.rod(
                point(0.116, 1.029, -0.125),
                point(0.175, 1.057, -0.082),
                0.008,
                0.008,
                dim_hex(shirt, 0.65),
                5,
            );
        }
    }
    if scarf {
        for side in [-1., 1.] {
            s.ball(
                vec3(side * 0.029, 1.417, -0.173),
                vec3(0.031, 0.022, 0.016),
                0x963e38,
            );
            s.rod(
                vec3(0., 1.412, -0.178),
                vec3(side * 0.034, 1.353, -0.177),
                0.009,
                0.013,
                0x963e38,
                6,
            );
        }
        s.ball(vec3(0., 1.412, -0.187), Vec3::splat(0.012), 0xd5ad6c);
    } else {
        s.ball(vec3(0., 1.435, -0.159), vec3(0.022, 0.024, 0.018), 0x783928);
        s.rod(
            vec3(0., 1.44, -0.157),
            vec3(0., 1.269, -0.167),
            0.014,
            0.023,
            0x764037,
            6,
        );
    }
    // Clip-on campus ID on the free lapel, clear of the course books.
    s.cube(0.125, 1.304, -0.158, 0.086, 0.107, 0.008, cream);
    s.cube(0.125, 1.34, -0.164, 0.086, 0.025, 0.006, 0x286497);
    if near {
        s.cube(0.125, 1.363, -0.154, 0.022, 0.028, 0.018, 0xd1b476);
        s.cube(0.108, 1.299, -0.164, 0.026, 0.033, 0.004, 0x709aac);
        for y in [1.305, 1.292] {
            s.cube(0.143, y, -0.164, 0.026, 0.006, 0.003, navy);
        }
        s.cube(0.125, 1.268, -0.164, 0.068, 0.006, 0.003, 0xb88f53);
        for y in [1.136, 1.025, 0.917] {
            s.ball(vec3(0., y, -0.155), Vec3::splat(0.012), navy);
        }
    }
}

pub(super) fn hood(s: &mut Scene, shirt: u32, detail: i32, hero: bool) {
    s.loft(
        0.,
        &[
            (1.31, 0.086, 0.09, 0.069),
            (1.392, 0.066, 0.166, 0.134),
            (1.453, 0.027, 0.169, 0.142),
            (1.486, 0.002, 0.127, 0.116),
            (1.485, -0.012, 0.08, 0.076),
        ],
        dim_hex(shirt, 0.87),
        detail,
    );
    if hero {
        for a in [-1., 1.] {
            let p = vec3(0.072 * a, 1.437, -0.148);
            let q = vec3(0.063 * a, 1.258 + 0.024 * a, -0.17);
            s.rod(p, q, 0.005, 0.005, 0xf2dfbd, 6);
            s.rod(q, q - Vec3::Y * 0.028, 0.007, 0.007, 0xb89b58, 6);
        }
    }
}

pub(super) fn bag_details(s: &mut Scene) {
    // Carry handle, insulated flask, pocket binding and a two-tone mountain patch.
    for a in [-1., 1.] {
        s.rod(
            vec3(a * 0.067, 1.386, 0.187),
            vec3(a * 0.044, 1.461, 0.172),
            0.012,
            0.012,
            0x162d35,
            7,
        );
    }
    s.rod(
        vec3(-0.048, 1.461, 0.172),
        vec3(0.048, 1.461, 0.172),
        0.012,
        0.012,
        0x162d35,
        7,
    );
    s.loft(
        0.165,
        &[
            (1.15, 0.193, 0.034, 0.035),
            (1.25, 0.193, 0.034, 0.035),
            (1.267, 0.193, 0.026, 0.027),
        ],
        0xaac8be,
        12,
    );
    s.loft(
        0.165,
        &[
            (1.263, 0.193, 0.029, 0.029),
            (1.296, 0.193, 0.029, 0.029),
            (1.30, 0.193, 0., 0.),
        ],
        0x223b46,
        12,
    );
    s.cube(0., 1.089, 0.325, 0.137, 0.078, 0.009, 0x235661);
    for (x, y, color) in [(-0.019, 1.118, 0xe8c082), (0.019, 1.10, 0xf6eee1)] {
        let top = vec3(x, y, 0.332 + x * 0.04);
        s.face(
            [
                vec3(x - 0.036, 1.067, top.z),
                vec3(x + 0.036, 1.067, top.z),
                top,
                top,
            ],
            c(color),
        );
    }
}

fn glasses(s: &mut Scene) {
    let metal = 0x2a2826;
    for side in [-1., 1.] {
        let lens = |i: i32| {
            let (sn, cs) = (TAU * i as f32 / 10.).sin_cos();
            vec3(
                side * (0.045 + cs * 0.036),
                1.639 + sn * 0.024,
                -0.187 + 0.009 * cs,
            )
        };
        for i in 0..10 {
            s.rod(lens(i), lens(i + 1), 0.0029, 0.0029, metal, 5);
        }
        s.rod(
            lens(0),
            vec3(side * 0.103, 1.641, -0.044),
            0.0034,
            0.0034,
            metal,
            5,
        );
    }
    s.rod(
        vec3(-0.011, 1.643, -0.196),
        vec3(0.011, 1.643, -0.196),
        0.003,
        0.003,
        metal,
        5,
    );
}

pub(super) fn head(
    s: &mut Scene,
    walker: Option<Walker>,
    skin: u32,
    near: bool,
    hero: bool,
    hat: bool,
) -> bool {
    let detail = if near { 20 } else { 8 };
    let faculty = matches!(walker, Some(Walker::Teacher(_)));
    let lecturer = matches!(walker, Some(Walker::Teacher(0)));
    let (id, bun, long) = match walker {
        Some(Walker::Teacher(i)) => (i, matches!(i, 1 | 3 | 4), false),
        Some(Walker::Student(i)) => (i, false, matches!(i % 8, 3 | 5 | 7)),
        None => (0, false, false),
    };
    let hair = if lecturer {
        0x1d1817
    } else if faculty && id == 2 {
        0x66615b
    } else if bun || long {
        0x422d25
    } else {
        0x261f20
    };
    s.loft(
        0.,
        &[
            (1.502, -0.099, if lecturer { 0.018 } else { 0.021 }, 0.042),
            (1.517, -0.088, if lecturer { 0.044 } else { 0.048 }, 0.073),
            (
                1.54,
                -0.073,
                if lecturer {
                    0.066
                } else if bun || long {
                    0.064
                } else {
                    0.074
                },
                0.098,
            ),
            (
                1.57,
                -0.061,
                if lecturer {
                    0.081
                } else if bun || long {
                    0.08
                } else {
                    0.087
                },
                0.114,
            ),
            (1.596, -0.058, if lecturer { 0.089 } else { 0.094 }, 0.119),
            (1.614, -0.058, if lecturer { 0.093 } else { 0.098 }, 0.121),
            (1.656, -0.052, if lecturer { 0.094 } else { 0.098 }, 0.118),
            (1.723, -0.045, if lecturer { 0.090 } else { 0.092 }, 0.113),
            (
                1.786,
                -0.042,
                if lecturer { 0.044 } else { 0.036 },
                if lecturer { 0.058 } else { 0.052 },
            ),
            (1.798, -0.042, 0., 0.),
        ],
        skin,
        detail,
    );
    if near {
        let clock = s.actor_time + walker.map_or(0., Walker::offset);
        let blink = (1. - ((clock % 3.83) - 2.65).abs() / 0.088).max(0.);
        let open = 1. - blink * blink;
        for a in [-1., 1.] {
            s.ball(
                vec3(a * 0.096, 1.609, -0.042),
                vec3(0.017, 0.033, 0.019),
                skin,
            );
            s.ball(
                vec3(0.105 * a, 1.612, -0.049),
                vec3(0.006, 0.017, 0.011),
                dim_hex(skin, 0.79),
            );
            let eye = vec3(a * 0.039, 1.635, -0.164);
            if open > 0.12 {
                s.ball(eye, vec3(0.019, 0.009 * open, 0.006), 0xfff4de);
                s.ball(
                    eye - Vec3::Z * 0.005,
                    vec3(0.009, 0.009 * open, 0.004),
                    0x462b22,
                );
                s.ball(
                    eye - Vec3::Z * 0.008,
                    vec3(0.005, 0.006 * open, 0.002),
                    0x181822,
                );
                s.ball(
                    eye + vec3(-0.003, 0.003 * open, -0.011),
                    Vec3::splat(0.0024),
                    0xfffaf1,
                );
            }
            let lid = eye + vec3(0., 0.009 * open, -0.007);
            s.rod(
                eye + vec3(-0.018 * a, 0., -0.009),
                lid,
                0.0013,
                0.0026,
                hair,
                6,
            );
            s.rod(
                lid,
                eye + vec3(0.02 * a, 0.001, 0.006),
                0.0026,
                0.0017,
                hair,
                6,
            );
            let brow_r = if lecturer { 0.0062 } else { 0.004 };
            let brow_mid = if lecturer { 0.0068 } else { 0.005 };
            s.rod(
                vec3(a * 0.018, 1.664, -0.171),
                vec3(a * 0.051, 1.668, -0.156),
                brow_r,
                brow_mid,
                hair,
                5,
            );
            s.rod(
                vec3(a * 0.051, 1.668, -0.156),
                vec3(a * 0.067, 1.661, -0.141),
                brow_mid,
                0.0025,
                hair,
                5,
            );
            s.rod(
                vec3(0., 1.559, -0.176),
                vec3(a * 0.023, if lecturer { 1.558 } else { 1.564 }, -0.172),
                0.003,
                0.002,
                0x8f493e,
                5,
            );
        }
        if lecturer {
            // Iconic neatly trimmed dark mustache (修剪整齐的黑色小胡子).
            for a in [-1., 1.] {
                s.rod(
                    vec3(0., 1.575, -0.180),
                    vec3(a * 0.026, 1.571, -0.175),
                    0.0065,
                    0.0042,
                    0x1b1615,
                    6,
                );
            }
            s.ball(
                vec3(0., 1.574, -0.180),
                vec3(0.020, 0.0055, 0.006),
                0x1b1615,
            );
        }
        s.ball(
            vec3(0., 1.555, -0.174),
            vec3(0.016, 0.0034, 0.0034),
            0xc77e68,
        );
        s.loft(
            0.,
            &[
                (1.587, -0.173, 0.013, 0.01),
                (1.599, -0.181, 0.014, 0.014),
                (1.632, -0.17, 0.008, 0.008),
            ],
            dim_hex(skin, 0.96),
            8,
        );
        if (faculty && id != 3 && !lecturer) || matches!(walker,Some(Walker::Student(i)) if i%5==1)
        {
            glasses(s);
        }
    } else {
        for a in [-1., 1.] {
            s.cube(0.041 * a, 1.639, -0.163, 0.025, 0.014, 0.011, 0x332722);
        }
        if lecturer {
            s.cube(0., 1.573, -0.179, 0.048, 0.011, 0.009, 0x1b1615);
        }
    }
    if lecturer {
        // Bald head (光头): no hair cap, fringe, or locks.
        return false;
    }
    // The swept fringe ends higher over the forehead than over the nape.
    let strand = |i: i32, j: usize| {
        let (sin, cos) = (TAU * i as f32 / detail as f32).sin_cos();
        let fringe = (-cos).max(0.).powi(2);
        let start = 1.566
            + 0.052 * sin.abs()
            + fringe * (if faculty { 0.141 } else { 0.12 })
            + sin * 0.012
            + 0.006 * (5. * sin + id as f32).cos();
        let (y, r, shift) = [
            (start - 0.013, 0.72 + 0.13 * fringe, 0.),
            (start, 0.89 + 0.08 * fringe, 0.),
            (1.723, 1., 0.),
            (1.767, 0.89, 0.006),
            (1.798, 0.55, 0.013),
            (1.808, 0., 0.016),
        ][j];
        let n = vec3(sin, [-1., 0., 0.1, 0.6, 1.35, 8.][j], cos).normalize();
        (
            vec3(0.109 * r * sin + shift, y, -0.045 + cos * r * 0.146),
            n,
        )
    };
    for i in 0..detail {
        for j in 0..5 {
            let q = [
                strand(i, j),
                strand(i + 1, j),
                strand(i + 1, j + 1),
                strand(i, j + 1),
            ];
            s.tailored(
                q.map(|p| p.0),
                q.map(|p| p.1),
                if i % 4 == 0 {
                    dim_hex(hair, 0.81)
                } else {
                    hair
                },
            );
        }
    }
    if near && !hat && (long || bun) {
        for side in [-1., 1.] {
            s.rod(
                vec3(0.066 * side, 1.733, -0.135),
                vec3(0.098 * side, 1.641, -0.084),
                0.028,
                0.019,
                hair,
                9,
            );
            s.rod(
                vec3(0.098 * side, 1.641, -0.084),
                vec3(0.101 * side, 1.552, -0.06),
                0.019,
                0.002,
                hair,
                9,
            );
            s.ball(
                vec3(0.107 * side, 1.584, -0.05),
                Vec3::splat(0.008),
                0xffe7b5,
            );
        }
    }
    if !hat && (long || bun) {
        if bun || id % 8 == 7 {
            s.ball(vec3(0., 1.763, 0.097), vec3(0.082, 0.094, 0.086), hair);
            s.rod(
                vec3(0., 1.704, 0.084),
                vec3(0., 1.703, 0.106),
                0.077,
                0.075,
                0xb58952,
                12,
            );
        } else {
            s.loft(
                0.,
                &[
                    (1.334, 0.107, 0.103, 0.063),
                    (1.411, 0.084, 0.136, 0.103),
                    (1.562, 0.051, 0.128, 0.111),
                    (1.715, 0., 0.103, 0.109),
                ],
                hair,
                detail,
            );
        }
    }
    if hero && !hat {
        for i in -6..=6 {
            let a = i as f32 * 0.24;
            let p = vec3(0.098 * a.sin(), 1.611, -0.045 + 0.134 * a.cos());
            let tip = vec3(
                0.086 * a.sin(),
                1.55 + 0.037 * a.sin().abs() + 0.009 * (a * 13.).sin(),
                -0.045 + 0.118 * a.cos(),
            );
            s.rod(p, tip, 0.016, 0.002, hair, 6);
        }
    }
    if near && !hat {
        // Taper the locks along the hairline. Each strip follows the skull
        // from the parting to a different point above the eyebrow.
        let count = if faculty { 8 } else { 11 };
        for j in 0..count {
            let t = j as f32 / (count - 1) as f32;
            let x = t * 0.17 - 0.085;
            let sweep = if id % 2 == 1 { -1. } else { 1. };
            let end_y = if bun || long {
                1.702 - 0.057 * (x / 0.085).abs()
            } else if faculty {
                1.696
            } else {
                1.677
            };
            let root = vec3(x * 0.54 - 0.029 * sweep, 1.778, -0.105);
            let mid = vec3(
                x * 0.82 - 0.015 * sweep,
                1.738 + 0.006 * (t * 9.).sin(),
                -0.175 + 0.048 * (x / 0.085).powi(2),
            );
            let tip = vec3(
                x,
                end_y + (t * 17.).cos() * 0.012,
                -0.189 + 0.048 * (x / 0.085).powi(2),
            );
            let tint = if j % 3 == 0 {
                dim_hex(hair, 0.84)
            } else {
                hair
            };
            s.sleeve(
                root,
                tip,
                &[(0., 0.012), (0.56, 0.017), (0.87, 0.01), (1., 0.001)],
                tint,
                8,
            );
            s.rod(mid, tip, 0.015, 0.001, hair, 7);
        }
    }
    long && id % 8 != 7
}
