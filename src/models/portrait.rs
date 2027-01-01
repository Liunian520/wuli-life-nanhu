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
            Self::Student(214) => 0xf38a1b,
            Self::Student(i) => [
                0xac503d, 0x2f7ca6, 0xf08ba8, 0x4a9f8b, 0xe8eadb, 0x6a4c93, 0xe09f45, 0x263b65,
                0xd65376, 0x4f8fba, 0x35a17a, 0xffbf69, 0x8357a8, 0x334e68, 0xc75c4d, 0x6b7d8f,
            ][i % 16],
            Self::Teacher(i) => [0x6f6845, 0x8b5050, 0x4e535b, 0xb99c76, 0x49716e, 0x374759][i % 6],
        }
    }
    pub(super) fn skin(self) -> u32 {
        let (Self::Student(i) | Self::Teacher(i)) = self;
        if matches!(self, Self::Student(_)) {
            match i {
                17 => 0x6f4633,
                86 => 0xf1c5a3,
                _ => [0xe3af8c, 0xf0c0a0, 0xdca27c, 0xeab591, 0xda9c79][i % 5],
            }
        } else {
            [0xe3af8c, 0xf0c0a0, 0xdca27c, 0xeab591, 0xda9c79][i % 5]
        }
    }
    pub(super) fn trendy(self) -> bool {
        matches!(self, Self::Student(i) if matches!(i % 8, 2 | 3 | 5 | 7))
    }
    pub(super) fn hair_color(self) -> u32 {
        match self {
            Self::Teacher(_) => 0x261f20,
            Self::Student(17) => 0x211b1b,
            Self::Student(86) => 0xcda465,
            Self::Student(i) if i % 23 == 7 => 0x87556a,
            Self::Student(i) if i % 19 == 5 => 0x596473,
            Self::Student(i) => [
                0x261f20, 0x3b2922, 0x6b3d2b, 0x8f5a38, 0x1e2734, 0xc17d4c, 0x4b3031, 0x273a30,
                0x704a2a, 0x29252b, 0xa56a3f, 0x3b2026,
            ][i % 12],
        }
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

pub(super) fn streetwear(s: &mut Scene, shirt: u32, feminine: bool, detail: i32) {
    let shade = dim_hex(shirt, 0.82);
    let hem = if feminine { 1.22 } else { 1.18 };
    s.loft(
        0.,
        &[
            (hem, 0., 0.205, 0.143),
            (1.31, -0.004, 0.225, 0.154),
            (1.405, -0.021, 0.235, 0.139),
            (1.454, -0.026, 0.17, 0.116),
        ],
        shade,
        detail,
    );
    // Short-sleeve edge, simple chain and a small cross-body strap keep the
    // student silhouettes varied without turning them into costume pieces.
    for side in [-1., 1.] {
        s.rod(
            vec3(side * 0.17, 1.39, -0.04),
            vec3(side * 0.235, 1.27, -0.02),
            0.034,
            0.025,
            shade,
            6,
        );
    }
    s.rod(
        vec3(-0.19, 1.39, -0.17),
        vec3(0.16, 1.10, -0.17),
        0.009,
        0.009,
        if feminine { 0xc9a261 } else { 0x30373f },
        6,
    );
    if feminine {
        s.cube(0., 1.22, -0.185, 0.10, 0.11, 0.025, 0xc9a261);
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

fn glasses(s: &mut Scene, round: bool) {
    let metal = if round { 0xc59046 } else { 0x2a2826 };
    let steps = if round { 20 } else { 12 };
    let wire = if round { 0.00165 } else { 0.0029 };
    for side in [-1., 1.] {
        let lens = |i: i32| {
            let (sn, cs) = (TAU * i as f32 / steps as f32).sin_cos();
            vec3(
                side * (0.045 + cs * 0.036),
                1.639 + sn * if round { 0.032 } else { 0.024 },
                -0.187 + 0.009 * cs,
            )
        };
        for i in 0..steps {
            s.rod(lens(i), lens(i + 1), wire, wire, metal, 5);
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

// Small curved ribbons sit on the cheek and forehead rather than crossing
// the face as straight rods. Each section runs from its lower to upper rim.
fn feature(s: &mut Scene, color: u32, steps: i32, section: impl Fn(f32) -> [Vec3; 2]) {
    let mut left = section(0.);
    for i in 1..=steps {
        let right = section(i as f32 / steps as f32);
        let [a, b] = if left[0].x < right[0].x {
            [left, right]
        } else {
            [right, left]
        };
        let points = [a[0], a[1], b[1], b[0]];
        s.tailored(
            points,
            points.map(|p| vec3(p.x * 11., 0., -1.).normalize()),
            color,
        );
        left = right;
    }
}

fn ear(s: &mut Scene, side: f32, skin: u32) {
    // Roll the helix back into a shallow concha around the existing earbud.
    let profile = [
        (0.088, 0.66, -0.5),
        (0.099, 1., 0.14),
        (0.111, 0.88, 0.77),
        (0.112, 0.69, 0.95),
        (0.102, 0.48, 0.66),
        (0.099, 0., 1.),
    ];
    let section = |i: i32| {
        let (sn, cs) = (side * TAU * i as f32 / 12.).sin_cos();
        profile.map(|(x, width, outer)| {
            let y = cs * width;
            let p = vec3(
                side * (x + 0.005 * y),
                1.609 + 0.032 * y,
                -0.043 + 0.018 * width * sn * (1. + 0.13 * cs) + 0.004 * y,
            );
            let n = vec3(side * outer, 0.55 * cs, sn);
            let n = if width == 0. {
                Vec3::X * side
            } else {
                n.normalize()
            };
            (p, n)
        })
    };
    let mut a = section(0);
    for i in 1..=12 {
        let b = section(i);
        for (j, pigment) in [
            dim_hex(skin, 0.93),
            skin,
            skin,
            dim_hex(skin, 0.87),
            dim_hex(skin, 0.76),
        ]
        .into_iter()
        .enumerate()
        {
            let q = [a[j], b[j], b[j + 1], a[j + 1]];
            s.tailored(q.map(|p| p.0), q.map(|p| p.1), pigment);
        }
        a = b;
    }
}

fn student_face(
    s: &mut Scene,
    skin: u32,
    profile: &[(f32, f32, f32, f32)],
    closure: f32,
    look: Look,
) {
    let front = |x: f32, y: f32, lift: f32| {
        let i = profile.partition_point(|ring| ring.0 < y);
        let (lo, z, w, d) = profile[i - 1];
        let (hi, z1, w1, d1) = profile[i];
        let t = (y - lo) / (hi - lo);
        let u = x / (w + (w1 - w) * t);
        vec3(
            x,
            y,
            z + (z1 - z) * t - (d + (d1 - d) * t) * (1. - u * u).sqrt() - lift,
        )
    };
    let blink = (1. - ((s.actor_time % 3.83) - 2.65).abs() / 0.088).max(0.);
    // Eye, brow and lips move as a single expression. Hit/drowning poses
    // have priority and close the eyes even for a wide-eyed expression.
    let mood = look.get(Expression);
    let awake = 1. - closure;
    let (aperture, lift, tilt, smile, width, gap) = [
        (1., 0., 0., 0.003, 0.024, 0.),
        (0.89, 0.002, 0., 0.008, 0.028, 0.002),
        (0.76, -0.004, 0.012, -0.002, 0.023, 0.),
        (1.29, 0.011, -0.004, 0., 0.013, 0.017),
        (0., 0.003, -0.002, 0.012, 0.031, 0.009),
        (1., 0.004, -0.002, 0.007, 0.027, 0.001),
    ][mood];
    let wink = |side: f32| mood == 5 && side < 0.;
    let gaze = 0.0021 * (2. * (s.actor_time * 1.44).sin()).tanh();
    let eye_width = [0.021, 0.023, 0.022, 0.020][look.get(Face)];
    for side in [-1., 1.] {
        let open = if wink(side) {
            0.
        } else {
            aperture * (1. - (blink * blink).max(closure))
        };
        ear(s, side, skin);
        // The lids clip the iris during the blink. Keep the low point of
        // the eye and the centre of the pupil stationary as the lid falls.
        let eye = |u: f32| {
            let shape = (1. - u * u).max(0.).powf(0.74);
            let arc = if mood == 4 || wink(side) {
                0.012 * awake
            } else {
                0.
            };
            let bottom = 1.635 + 0.0016 * u + (arc - 0.0064) * shape;
            let top = bottom + 0.0188 * open * shape;
            (
                side * (0.039 + eye_width * u),
                bottom,
                top,
                0.0011 + 0.0031 * shape,
            )
        };
        if open > 0.1 {
            feature(s, 0xfff2df, 12, |t| {
                let (x, lo, hi, z) = eye(2. * t - 1.);
                [front(x, lo, z), front(x, hi, z)]
            });
            for (radius, lift, tint) in [
                (0.010, 0.0008, 0x36282a),
                (0.0085, 0.0016, 0x6c4529),
                (0.0058, 0.0025, 0x211d22),
            ] {
                feature(s, tint, 10, |t| {
                    let u = t * 2. - 1.;
                    let (x, lo, hi, z) = eye((u * radius - 0.0008 + side * gaze) / eye_width);
                    let h = radius * (1. - u * u).sqrt();
                    [1.637 - h, 1.637 + h].map(|y| front(x, y.clamp(lo, hi), z + lift))
                });
            }
            if open > 0.77 {
                let p = front(side * 0.0382 + gaze - 0.0028, 1.640, 0.008);
                s.ball(p, Vec3::splat(0.00215), 0xfffaf1);
                s.ball(
                    front(side * 0.0382 + gaze + 0.003, 1.633, 0.0071),
                    Vec3::splat(0.0011),
                    0xffe2b9,
                );
            }
        }
        if open > 0.32 {
            feature(s, dim_hex(skin, 0.77), 10, |t| {
                let (x, lo, _, z) = eye(1.32 * t - 0.32);
                [
                    front(x, lo - 0.0012 * t, z + 0.0007),
                    front(x, lo, z + 0.0007),
                ]
            });
        }
        feature(s, 0x372529, 12, |t| {
            let (x, _, top, z) = eye(t * 2. - 1.);
            let w = 0.0006 + 0.0012 * (PI * t).sin() + 0.00042 * t;
            [front(x, top - w, z + 0.003), front(x, top + w, z + 0.003)]
        });
        feature(s, dim_hex(look.hair(), 0.69), 9, |t| {
            let x = side * (0.017 + 0.051 * t);
            let y = 1.662 + 0.0055 * (t * PI).sin() - 0.0018 * t
                + awake * (lift + tilt * (t - 0.5) - if wink(side) { 0.005 } else { 0. });
            let w = (0.0035 + 0.0011 * (PI * t).sin()) * (1. - 0.9 * t.powi(4));
            [front(x, y - w, 0.0015), front(x, y + w, 0.0015)]
        });
    }
    // Sculpt the bridge, alae and tip out of the facial surface. Matching
    // the boundary normals avoids the hard seam of a separate nose cone.
    let contour = [
        (1.582, 0.013, 0.),
        (1.587, 0.016, 0.006),
        (1.592, 0.019, 0.012),
        (1.597, 0.019, 0.016),
        (1.604, 0.016, 0.014),
        (1.619, 0.013, 0.009),
        (1.64, 0.014, 0.003),
        (1.655, 0.019, 0.),
    ];
    let sample = |j: usize, i: i32| {
        let (y, w, d) = contour[j];
        let u = i as f32 / 6. - 1.;
        let wing = if j == 2 || j == 3 {
            0.004 * (1. - ((u.abs() - 0.66) * 3.3).powi(2)).max(0.)
        } else {
            0.
        };
        front(u * w, y, (d * (1. - u * u).powi(3) + wing) - 0.0004)
    };
    let point = |j: usize, i: i32| {
        let p = sample(j, i);
        let tx = sample(j, i + 1) - sample(j, i - 1);
        let ty = sample((j + 1).min(7), i) - sample(j.saturating_sub(1), i);
        (p, ty.cross(tx).normalize_or_zero())
    };
    for j in 0..7 {
        for i in 0..12 {
            let q = [
                point(j, i),
                point(j + 1, i),
                point(j + 1, i + 1),
                point(j, i + 1),
            ];
            s.tailored(q.map(|v| v.0), q.map(|v| v.1), skin);
        }
    }
    for side in [-1., 1.] {
        s.ball(
            front(side * 0.0089, 1.590, 0.006),
            vec3(0.0026, 0.0013, 0.0017),
            dim_hex(skin, 0.59),
        );
    }
    // Curved upper and lower vermilion follow the jaw, with a separate
    // opening and tooth strip for the broad smile.
    let lip =
        |u: f32| 1.559 + smile * awake * u * u + if mood == 5 { u * 0.004 * awake } else { 0. };
    let half = |u: f32| 0.5 * gap * awake * (1. - u * u).max(0.).sqrt();
    let width = 0.024 + (width - 0.024) * awake;
    let lip_tint = if look.get(Skin) >= 3 {
        0x6f3936
    } else {
        0xb8645b
    };
    feature(s, lip_tint, 16, |t| {
        let u = t * 2. - 1.;
        let h = half(u) + 0.0046 * (1. - u * u);
        [
            front(width * u, lip(u) - h, 0.0016),
            front(width * u, lip(u) + h * 0.86, 0.0018),
        ]
    });
    feature(s, 0x5c3332, 16, |t| {
        let u = t * 2. - 1.;
        let h = half(u) + 0.0015 - 0.0009 * u.abs();
        [
            front(width * u, lip(u) - h, 0.0026),
            front(width * u, lip(u) + h, 0.0027),
        ]
    });
    if mood == 4 && awake > 0.5 {
        feature(s, 0xffebd8, 12, |t| {
            let u = 1.7 * t - 0.85;
            [
                front(width * u, lip(u), 0.0032),
                front(width * u, lip(u) + half(u), 0.0033),
            ]
        });
    }
}
fn crown(s: &mut Scene, look: Look) {
    let hair = look.hair();
    let style = look.get(Hair);
    let loft = if style == 1 { 0.019 } else { 0. };
    let tint = |k: f32| {
        let channel = |n: u32| ((((hair >> n) & 255) as f32 * k).min(255.)) as u32;
        (channel(16) << 16) | (channel(8) << 8) | channel(0)
    };
    // Angle zero is the nape. Blend the close cut above the ears into the
    // longer fringe, then move the crown across from the left-hand parting.
    let ring = |a: f32, j: usize| {
        let (sn, cs) = a.sin_cos();
        let front = (-cs).max(0.).powi(2);
        let hairline = if style >= 3 {
            0.015 * front
        } else if style == 2 {
            0.023 * front.powi(4)
        } else {
            0.
        };
        let line = (1.56 + 0.079 * sn.abs() + 0.141 * front + 0.003 * (a * 7.).sin() + hairline)
            .min(1.729);
        let (y, radius, sweep, slope) = [
            (line - 0.012, 0.69 + 0.105 * front, 0., -1.),
            (line, 0.86 + 0.094 * front, 0., -0.34),
            (line * 0.54 + 1.735 * 0.46, 0.965 + 0.025 * front, 0., -0.11),
            (1.734, 1., 0., 0.09),
            (1.772, 0.94, 0.004, 0.44),
            (1.799, 0.742, 0.01, 0.92),
            (1.816, 0.427, 0.013, 2.22),
            (1.822, 0., 0.011, 10.),
        ][j];
        let p = vec3(
            sn * 0.111 * radius + sweep,
            y + loft * (j as f32 / 7.).powi(2) + radius * (0.004 * sn + 0.005 * front),
            -0.045 + cs * radius * (0.139 + 0.009 * front),
        );
        let n = vec3(sn * 1.2, slope, cs).normalize();
        (p, n)
    };
    let contours = |i: i32| std::array::from_fn::<_, 8, _>(|j| ring(TAU * i as f32 / 28., j));
    let mut a = contours(0);
    for i in 1..=28 {
        let b = contours(i);
        for j in 0..7 {
            let q = [a[j], b[j], b[j + 1], a[j + 1]];
            s.tailored(
                q.map(|p| p.0),
                q.map(|p| p.1),
                if j < 2 { tint(0.74) } else { hair },
            );
        }
        a = b;
    }
    // Broad, tapered locks roll off the same surface. Their edges sink
    // back into the cap so they read as a haircut rather than separate rods.
    let mut lock = |end: f32, bend: f32, length: f32, width: f32, tint: u32| {
        let row = |j: usize| {
            let (along, span) = [
                (0., 0.),
                (0.18, 0.76),
                (0.39, 1.),
                (0.66, 1.02),
                (0.88, 0.95),
                (1., 0.34),
            ][j - 1];
            [-1., 0., 1.].map(|u| {
                let theta = end + along * bend + width * span * u;
                let (p, n) = ring(theta, j);
                let edge = vec3(theta.cos(), 0., -theta.sin());
                let lift = if j == 1 {
                    -0.004
                } else {
                    span * (0.009 - 0.011 * u * u)
                };
                let p = p + n * lift - Vec3::Y * if j == 1 { length } else { 0. };
                (p, (n + edge * (0.52 * span * u)).normalize())
            })
        };
        let mut lo = row(1);
        for j in 2..=6 {
            let hi = row(j);
            for k in 0..2 {
                let q = [lo[k], lo[k + 1], hi[k + 1], hi[k]];
                s.tailored(q.map(|p| p.0), q.map(|p| p.1), tint);
            }
            lo = hi;
        }
    };
    for i in -6..=6 {
        let t = i as f32;
        let angle = 0.293 * t + 0.039 * (2.23 * t).cos();
        let length = 0.009 + 0.006 * (1.85 * t).sin();
        lock(
            angle,
            0.31 + 0.14 * (t * 1.36).sin(),
            length,
            0.208,
            tint([1.12, 0.92, 1.21, 1.03][(i + 6) as usize % 4]),
        );
    }
    for i in -5..=5 {
        let u = i as f32;
        let offset = u * 0.234;
        let wave = (u * 2.43 + 0.58).sin();
        let (sweep, length, width) = match style {
            0 => (
                0.34 - 0.39 * offset + 0.14 * wave,
                0.026 + 0.011 * wave,
                0.19,
            ),
            1 => (0.28 * wave, 0.031 + 0.018 * wave, 0.163),
            2 => (-0.56 * offset.signum(), 0.009 + 0.041 * offset.abs(), 0.185),
            3 => (0.06 * wave, 0.031 + 0.004 * wave, 0.20),
            _ => (-0.14 * offset, 0.006 + 0.007 * wave, 0.202),
        };
        lock(PI + offset, sweep, length, width, tint(1.12 + wave * 0.135));
    }
}

pub(super) fn head(
    s: &mut Scene,
    walker: Option<Walker>,
    skin: u32,
    near: bool,
    look: Option<Look>,
    hat: bool,
    eye_closure: f32,
) -> bool {
    let player = look.is_some();
    let detail = if player {
        28
    } else if near {
        20
    } else {
        8
    };
    let faculty = matches!(walker, Some(Walker::Teacher(_)));
    let lecturer = matches!(walker, Some(Walker::Teacher(0)));
    let (id, bun, long) = match walker {
        Some(Walker::Teacher(i)) => (i, matches!(i, 1 | 3 | 4), false),
        Some(Walker::Student(i)) => (i, matches!(i % 14, 7 | 11), matches!(i % 10, 3 | 5 | 7 | 9)),
        None => (0, false, false),
    };
    let hair = if let Some(walker @ Walker::Student(_)) = walker {
        walker.hair_color()
    } else if lecturer {
        0x1d1817
    } else if faculty && id == 2 {
        0x66615b
    } else if bun || long {
        0x422d25
    } else {
        0x261f20
    };
    let mut profile = [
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
    ];
    if let Some(style) = look {
        // Change the contour before projecting the features, keeping the
        // temples, ear attachment, occiput and helmet fitting surface fixed.
        let (chin, widths) = [
            (0., [1.; 5]),
            (0.009, [1.28, 1.20, 1.107, 1.055, 1.026]),
            (0.003, [0.73, 0.82, 0.86, 0.93, 0.97]),
            (-0.004, [1.32, 1.24, 1.135, 1.07, 1.01]),
        ][style.get(Face)];
        for (j, w) in widths.into_iter().enumerate() {
            profile[j].2 *= w;
            profile[j].0 += chin * (1. - j as f32 / 4.);
        }
    }
    let face = street::mark(s);
    s.loft(0., &profile, skin, detail);
    if let Some(look) = look {
        // Tint the cheek vertices on the face itself. Smooth interpolation
        // follows the chosen contour, including at grazing view angles.
        let local = Quat::from_rotation_y(s.yaw);
        let warmth = if matches!(look.get(Expression), 1 | 4) {
            1.
        } else {
            0.46
        };
        let rgb = c(skin);
        for (i, mesh) in s.parts[face.0..].iter_mut().enumerate() {
            let start = if i == 0 { face.1 } else { 0 };
            for v in &mut mesh.vertices[start..] {
                let p = local * (v.position - s.origin);
                if p.z > -0.098 {
                    continue;
                }
                let u = (p.x.abs() - 0.052) / 0.039;
                let v1 = (p.y - 1.606) / 0.031;
                let k = warmth * (1. - u * u - v1 * v1).max(0.);
                v.color = Color::new(
                    rgb.r * (1. + 0.02 * k),
                    rgb.g * (1. - 0.112 * k),
                    rgb.b * (1. - 0.045 * k),
                    1.,
                )
                .into();
            }
        }
        student_face(s, skin, &profile, eye_closure, look);
        if !hat {
            crown(s, look);
            super::hair::finish(s, look);
        } else {
            // Tuck loose hair and ornaments under the riding helmet.
            s.ball(
                vec3(0., 1.635, 0.038),
                vec3(0.097, 0.089, 0.061),
                look.hair(),
            );
        }
        if look.get(Eyewear) != 0 {
            glasses(s, look.get(Eyewear) == 2);
        }
        return false;
    }
    if near {
        let clock = s.actor_time + walker.map_or(0., Walker::offset);
        let blink = (1. - ((clock % 3.83) - 2.65).abs() / 0.088).max(0.);
        let open = 1. - (blink * blink).max(eye_closure);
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
            glasses(s, false);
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
    let (lift, part, taper) = match walker {
        Some(Walker::Student(i)) if !long && !bun => [
            (0., 0.016, 0.),
            (0.025, -0.022, 0.012),
            (0.012, 0.032, 0.025),
            (0.036, 0., 0.006),
        ][(i / 2) % 4],
        _ => (0., 0.016, 0.),
    };
    let strand = |(sin, cos): (f32, f32)| {
        let fringe = (-cos).max(0.).powi(2);
        let start = 1.566
            + (0.052 + taper) * sin.abs()
            + fringe * (if faculty { 0.141 } else { 0.12 })
            + sin * 0.012
            + 0.006 * (5. * sin + id as f32).cos();
        let profile = [
            (start - 0.013, 0.72 + 0.13 * fringe, 0.),
            (start, 0.89 + 0.08 * fringe, 0.),
            (1.723, 1., 0.),
            (1.767 + lift * 0.3, 0.89, part * 0.375),
            (1.798 + lift * 0.8, 0.55, part * 0.8125),
            (1.808 + lift, 0., part),
        ];
        std::array::from_fn::<_, 6, _>(|j| {
            let (y, r, shift) = profile[j];
            let n = vec3(sin, [-1., 0., 0.1, 0.6, 1.35, 8.][j], cos).normalize();
            (
                vec3(0.109 * r * sin + shift, y, -0.045 + cos * r * 0.146),
                n,
            )
        })
    };
    let mut strands = geometry::circle(detail).map(strand);
    let mut left = strands.next().unwrap();
    for (i, right) in strands.enumerate() {
        let color = if i % 4 == 0 {
            dim_hex(hair, 0.81)
        } else {
            hair
        };
        for j in 0..5 {
            let q = [left[j], right[j], right[j + 1], left[j + 1]];
            s.tailored(q.map(|p| p.0), q.map(|p| p.1), color);
        }
        left = right;
    }
    if !hat
        && !long
        && !bun
        && let Some(Walker::Student(i)) = walker
    {
        if i == 17 || i % 5 == 0 {
            for j in -2..=2 {
                let x = j as f32 * 0.04;
                s.ball(
                    vec3(x, 1.79 - x.abs() * 0.44, -0.082),
                    vec3(0.042, 0.054, 0.064),
                    hair,
                );
            }
        } else if i % 3 == 1 || i == 86 {
            for side in [-1., 1.] {
                s.rod(
                    vec3(0.01, 1.794, -0.103),
                    vec3(side * 0.096, 1.715, -0.094),
                    0.046,
                    0.019,
                    hair,
                    8,
                );
            }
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
