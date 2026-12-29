//! Low-poly solo equipment. Model space uses thousandths of the pose unit.
//! Grips, optic line and bolt clearance are shared with the two base poses.
use super::*;
use crate::armory::GUNS;
mod finish;

const RAW: [f32; 4] = [-2.; 4];
const DARK: u32 = 0x17212a;
const STEEL: u32 = 0x344550;
const EDGE: u32 = 0x81919f;
const GRIP: u32 = 0x252e36;
const LIGHT: u32 = 0x8ce9cb;
const BRASS: u32 = 0xd69f4b;
const LEFT: Vec3 = vec3(-405., -14., -6.);

// Forward extent of each silhouette, shared by the barrel end and flash.
const LENGTH: [f32; GUNS.len()] = [
    144., 151., 320., 174., 155., 174., 270., 168., 227., 248., 361., 402., 431., 564., 491., 389.,
    497., 765., 693., 460., 438., 832., 774., 727., 694., 846., 582., 682., 596., 699., 1118.,
    1240., 1025., 985., 96.,
];

pub(super) fn muzzle(id: usize) -> Vec3 {
    vec3(
        0.,
        if (30..=33).contains(&id) { 60. } else { 55. },
        -LENGTH[id],
    ) * 0.001
}

struct Magazine {
    center: Vec3,
    size: Vec3,
    angle: f32,
}

fn magazine(id: usize, t: f32) -> Magazine {
    let slide = smoothstep_f32(0.17, 0.46, t) - smoothstep_f32(0.54, 0.82, t);
    let bend = (slide * PI).sin();
    let (home, size, angle) = match id {
        6 => (vec3(0., -91., -72.), vec3(44., 198., 56.), 0.03),
        9 => (vec3(0., 40., 55.), vec3(103., 98., 105.), 0.),
        0..=8 | 34 => (vec3(0., -90., 148.), vec3(43., 152., 58.), -0.13),
        10..=12 | 19 => (vec3(0., -119., 153.), vec3(44., 237., 62.), -0.1),
        15 => (vec3(0., 75., -34.), vec3(83., 34., 391.), 0.),
        16 => (vec3(0., -41., -186.), vec3(78., 78., 346.), 0.),
        17 | 18 | 20 => (vec3(0., -27., -73.), vec3(37., 37., 96.), 0.),
        21 | 22 => (vec3(-22., -96., -33.), vec3(144., 179., 172.), 0.),
        26 | 28 => (vec3(0., -96., 295.), vec3(53., 190., 87.), -0.12),
        23 | 27 => (vec3(0., -102., -61.), vec3(55., 217., 96.), 0.26),
        30 | 31 => (vec3(0., -55., -34.), vec3(63., 113., 114.), 0.),
        32 | 33 => (vec3(0., -88., -65.), vec3(65., 193., 112.), 0.12),
        _ => (
            vec3(0., -107., -64.),
            vec3(48., 221., if id <= 14 { 65. } else { 88. }),
            0.09,
        ),
    };
    let movement = match id {
        9 => vec3(-119., -26., 0.),
        15 => vec3(-131., 144., -24.),
        0..=8 | 34 => vec3(-52., -142., -65.),
        _ => vec3(-73., -159., 8.),
    };
    Magazine {
        center: home + slide * movement - Vec3::X * bend * 21.,
        size,
        angle: angle + slide * 0.25,
    }
}

pub(super) fn hand(pose: &WeaponPose, id: usize, reload: f32) -> Vec3 {
    let world = |p| pose.origin + pose.rot * (p * (pose.scale * 0.001));
    let home = match id {
        3 => return world(LEFT + vec3(-17., -63., 140.)),
        0..=9 | 34 => world(vec3(-33., -66., 97.)),
        16 => world(vec3(-22., -84., -229.)),
        _ => pose.grip_l - pose.rot * vec3(0.022, 0.026, 0.),
    };
    let reach = smoothstep_f32(0., 0.18, reload) - smoothstep_f32(0.82, 1., reload);
    let mag = magazine(id, reload);
    let grip = mag.center + vec3(-0.5 * mag.size.x - 13., -0.24 * mag.size.y, 0.);
    home.lerp(world(grip), reach)
}

// The same parts are used in first person, the observer pass and inspect.
struct Body<'a> {
    b: &'a mut VfxBatch,
    origin: Vec3,
    r: Quat,
    unit: f32,
    accent: u32,
}
impl Body<'_> {
    fn point(&self, local: Vec3) -> Vec3 {
        self.origin + self.r * (local * self.unit)
    }
    fn part(&mut self, pos: Vec3, size: Vec3, tint: u32) {
        self.tilt(pos, size, 0., tint)
    }
    fn tilt(&mut self, p: Vec3, size: Vec3, a: f32, tint: u32) {
        self.b.push_box_uv(
            self.point(p),
            size * self.unit,
            self.r * Quat::from_rotation_x(a),
            RAW,
            c(tint),
        );
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, tint: u32) {
        self.b.push_cyl_uv(
            self.point(a),
            self.point(b),
            self.unit * r,
            self.unit * s,
            RAW,
            c(tint),
            12,
        );
    }
    fn barrel(&mut self, y: f32, start: f32, end: f32, r: f32, v: f32, tint: u32) {
        self.tube(vec3(0., y, start), vec3(0., y, end), r, v, tint)
    }
    fn band(&mut self, y: f32, z: f32, r: f32, w: f32, tint: u32) {
        self.barrel(y, z + w * 0.5, z - w * 0.5, r, r, tint)
    }
    fn grip(&mut self, z: f32) {
        self.tilt(vec3(0., -62., z), vec3(59., 155., 79.), -0.14, GRIP);
        for k in 0..4 {
            self.tilt(
                vec3(0., -52. - k as f32 * 20., z + k as f32 * 3.),
                vec3(61., 8., 81.),
                -0.14,
                STEEL,
            )
        }
        self.part(vec3(0., -49., z - 73.), vec3(31., 12., 91.), DARK);
        self.tilt(vec3(0., -23., z - 112.), vec3(31., 60., 12.), 0.18, DARK);
        self.tilt(vec3(0., -14., z - 67.), vec3(12., 43., 13.), -0.25, EDGE);
    }
    fn feed(&mut self, id: usize, t: f32) {
        let m = magazine(id, t);
        let p = m.center;
        let s = m.size;
        let dir = Quat::from_rotation_x(m.angle);
        let accent = self.accent;
        match id {
            9 => {
                self.tube(p + Vec3::Z * 48., p - Vec3::Z * 48., 53., 53., self.accent);
                self.tube(p + Vec3::Z * 48., p + Vec3::Z * 49., 53., 0., DARK);
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.;
                    let q = p + vec3(a.cos() * 32., a.sin() * 32., 50.);
                    self.tube(q, q + Vec3::Z, 10., 0., BRASS);
                    let rib = p + vec3(a.cos() * 49., a.sin() * 49., 0.);
                    self.tube(rib - Vec3::Z * 34., rib + Vec3::Z * 34., 6., 6., DARK);
                }
                self.part(
                    vec3(p.x * 0.5, p.y, 0.),
                    vec3(p.x.abs() + 20., 18., 22.),
                    EDGE,
                );
            }
            16..=18 | 20 => {
                let axis = dir * Vec3::Z * s.z * 0.5;
                let r = s.x * 0.5;
                self.tube(
                    p + axis,
                    p - axis,
                    r,
                    r,
                    if id == 16 { GRIP } else { 0xb84937 },
                );
                for k in [-0.93, 0.89] {
                    self.tube(
                        p + axis * k,
                        p + axis * k + dir * Vec3::Z * 8.,
                        r + 2.,
                        r + 2.,
                        if id == 16 { accent } else { BRASS },
                    )
                }
                self.tube(p + axis, p + axis + Vec3::Z, r, 0., DARK);
                self.tube(p - axis, p - axis - Vec3::Z, r, 0., STEEL);
            }
            15 => {
                self.tilt(p, s, m.angle, 0x775836);
                for i in 0..13 {
                    self.tilt(
                        p + dir * vec3(0., 7., i as f32 * 29. - 174.),
                        vec3(86., 18., 9.),
                        m.angle,
                        BRASS,
                    )
                }
                self.tilt(p + dir * Vec3::Y * 16., vec3(80., 6., 393.), m.angle, STEEL)
            }
            23 | 27 => {
                let mut cursor = p + dir * Vec3::Y * (s.y * 0.5);
                for i in 0..4 {
                    let a = m.angle + (i as f32 - 1.5) * 0.145;
                    let axis = Quat::from_rotation_x(a);
                    let d = axis * Vec3::Y * (s.y * 0.25);
                    self.tilt(cursor - d * 0.5, vec3(53., 62., 91.), a, GRIP);
                    for side in [-1., 1.] {
                        self.tilt(
                            cursor - d * 0.5 + axis * Vec3::Z * (side * 22.),
                            vec3(56., 58., 6.),
                            a,
                            STEEL,
                        );
                    }
                    cursor -= d;
                }
                self.tilt(cursor, vec3(60., 13., 97.), m.angle + 0.22, accent);
            }
            _ => {
                self.tilt(
                    p,
                    s,
                    m.angle,
                    if matches!(id, 21 | 22) { accent } else { STEEL },
                );
                self.tilt(
                    p - dir * Vec3::Y * (s.y * 0.48),
                    s * vec3(1.14, 0.14, 1.09),
                    m.angle,
                    DARK,
                );
                self.tilt(
                    p - dir * Vec3::Y * (s.y * 0.36),
                    s * vec3(1.04, 0.053, 1.025),
                    m.angle,
                    accent,
                );
                for offset in [-0.23, 0., 0.23] {
                    self.tilt(
                        p + dir * Vec3::Z * (s.z * offset),
                        s * vec3(1.05, 0.55, 0.084),
                        m.angle,
                        DARK,
                    );
                }
            }
        }
    }
    fn pistol(&mut self, id: usize, load: f32) {
        let tip = -LENGTH[id];
        let heavy = matches!(id, 8 | 9);
        let front = match id {
            2 => -161.,
            6 => -134.,
            34 => -45.,
            _ => tip + 15.,
        };
        let width = if heavy { 80. } else { 66. };
        let len = 197. - front;
        let z = 197. - 0.5 * len;
        self.grip(140.);
        self.shell(vec3(0., 16., z), vec3(width - 6., 45., len - 11.), 7., DARK);
        self.shell(
            vec3(0., 54., z),
            vec3(width, 52., len),
            9.,
            if id == 9 { STEEL } else { self.accent },
        );
        self.shell(vec3(0., 83., z), vec3(width - 19., 12., len - 5.), 4., GRIP);
        self.shell(vec3(0., 60., 83.), vec3(width + 2., 25., 70.), 4., STEEL);
        self.slide_trim(width, front);
        for j in 0..(3 + id % 4) {
            self.tilt(
                vec3(0., 55., 180. - j as f32 * 10.),
                vec3(width + 3., 32., 5.),
                0.22,
                DARK,
            )
        }
        if id == 34 {
            for side in [-1., 1.] {
                self.part(vec3(22. * side, 52., -71.), vec3(22., 38., 53.), STEEL);
                self.part(vec3(22. * side, 52., -99.), vec3(13., 26., 13.), LIGHT);
                self.part(vec3(side * 34., 44., -1.), vec3(7., 13., 61.), LIGHT);
            }
        } else {
            self.barrel(
                55.,
                front + 8.,
                tip,
                if id == 2 { 27. } else { 21. },
                if id == 2 { 27. } else { 18. },
                DARK,
            );
            self.band(55., tip + 7., if id == 2 { 29. } else { 20. }, 9., EDGE);
            self.barrel(55., tip, tip - 1., 18., 0., 0x10171b);
        }
        match id {
            1 => self.tilt(vec3(0., 29., -71.), vec3(67., 17., 103.), 0.07, EDGE),
            2 => self.band(55., tip + 56., 28., 17., self.accent),
            4 => {
                for k in 0..4 {
                    self.tilt(
                        vec3(0., 52., -108. + k as f32 * 17.),
                        vec3(69., 37., 8.),
                        0.36,
                        DARK,
                    );
                }
            }
            5 => {
                self.part(vec3(0., 18., -76.), vec3(69., 24., 151.), STEEL);
                self.part(vec3(0., 15., -86.), vec3(70., 7., 117.), LIGHT);
            }
            6 => {
                for k in 0..5 {
                    self.band(55., tip + 24. + k as f32 * 21., 26., 12., STEEL)
                }
            }
            7 => self.tilt(vec3(0., -57., -88.), vec3(43., 149., 53.), 0.33, GRIP),
            8 => self.tilt(
                vec3(0., 15., -115.),
                vec3(72., 38., 171.),
                0.11,
                self.accent,
            ),
            9 => self.part(vec3(0., 12., -121.), vec3(66., 43., 198.), self.accent),
            _ => (),
        }
        for side in [-1., 1.] {
            self.shell(vec3(24. * side, 100., 162.), vec3(13., 28., 28.), 3., DARK);
            self.part(vec3(24. * side, 108., 177.), vec3(7., 7., 4.), LIGHT);
        }
        self.part(vec3(0., 98., front + 16.), vec3(10., 26., 15.), STEEL);
        self.part(vec3(0., 106., front + 24.), vec3(6., 7., 2.), LIGHT);
        self.feed(id, load);
    }
    fn scope(&mut self, id: usize) {
        let radius = match id {
            30 => 40.,
            31 => 54.,
            32 => 43.,
            _ => 47.,
        };
        let y = 155.;
        for z in [-165., 41.] {
            self.part(vec3(0., 105., z), vec3(48., 67., 35.), STEEL);
            self.band(y, z, 38., 27., self.accent);
        }
        self.barrel(y, 135., -280., 31., 33., DARK);
        // Follow the taper on every optic size. The pinstripes are part
        // of the bell itself, with shared boundaries instead of overlays.
        let taper = |z: f32| 33. + (radius - 29.) * ((-208. - z) / 84.);
        let mut start = -208.;
        for (end, tint) in [
            (-254., STEEL),
            (-258., DARK),
            (-268., STEEL),
            (-273., DARK),
            (-292., STEEL),
        ] {
            self.barrel(y, start, end, taper(start), taper(end), tint);
            start = end;
        }
        self.band(y, -304., radius + 5., 26., DARK);
        self.barrel(y, -317., -318., radius + 4., 0., 0x173240);
        self.barrel(y, 71., 107., 34., radius, STEEL);
        self.band(y, 108., radius, 2., DARK);
        self.band(y, 112., radius, 6., self.accent);
        self.band(y, 121.5, radius, 13., DARK);
        self.band(y, 130., radius, 4., STEEL);
        self.band(y, 136., radius, 8., DARK);
        self.glass(y, radius);
        self.tube(vec3(0., 169., -53.), vec3(0., 188., -53.), 27., 27., STEEL);
        self.tube(
            vec3(0., 188., -53.),
            vec3(0., 192., -53.),
            27.,
            27.,
            self.accent,
        );
        self.tube(vec3(0., 192., -53.), vec3(0., 204., -53.), 27., 27., GRIP);
        self.tube(vec3(0., 204., -53.), vec3(0., 205., -53.), 27., 0., DARK);
        self.tube(
            vec3(-18., 155., -53.),
            vec3(-53., 155., -53.),
            22.,
            22.,
            STEEL,
        );
        self.tube(
            vec3(-53., 155., -53.),
            vec3(-54., 155., -53.),
            22.,
            0.,
            self.accent,
        );
        self.tube(vec3(-54., y, -53.), vec3(-55., y, -53.), 16., 0., DARK);
        self.tube(vec3(-55., y, -53.), vec3(-56., y, -53.), 8., 0., STEEL);
    }
    fn sight(&mut self, id: usize) {
        if matches!(id, 28 | 29) {
            self.part(vec3(0., 79., -42.), vec3(43., 33., 132.), STEEL);
            self.band(117., -42., 34., 141., DARK);
            self.band(117., 23., 36., 13., self.accent);
            self.band(117., -111., 36., 13., EDGE);
        } else if id == 26 {
            for z in [-166., 121.] {
                self.part(vec3(0., 89., z), vec3(53., 38., 41.), STEEL);
            }
            for x in [-29., 29.] {
                self.part(vec3(x, 116., -20.), vec3(9., 54., 307.), GRIP);
            }
            self.part(vec3(0., 143., -20.), vec3(66., 11., 307.), self.accent);
        } else if matches!(id, 10 | 17 | 20 | 23 | 27) {
            // Low open irons keep the central dot clear in the aiming pose.
            for x in [-21., 21.] {
                self.part(vec3(x, 102., 65.), vec3(11., 33., 26.), STEEL);
                self.part(vec3(x, 109., 79.), vec3(8., 7., 4.), self.accent);
            }
            self.part(vec3(0., 85., -LENGTH[id] + 102.), vec3(9., 43., 16.), DARK);
        } else {
            let scale = self.unit * 1000.;
            draw_reflex_frame(
                self.b,
                self.origin,
                self.r,
                scale,
                vec3(0., 0.117, -0.02),
                c(self.accent),
            );
        }
    }
    fn stock(&mut self, id: usize) {
        let rear = match id {
            10 => 315.,
            11 | 12 | 20 => 356.,
            26 | 28 | 30..=33 => 431.,
            _ => 389.,
        };
        let start = 169.;
        let len = rear - start;
        let z = start + len * 0.5;
        if matches!(id, 10..=13 | 30) {
            self.part(vec3(0., 46., z), vec3(41., 26., len), STEEL);
            self.tilt(vec3(0., -3., z), vec3(32., 16., len), 0.35, DARK);
        } else {
            let color = if matches!(id, 17 | 20 | 23 | 26 | 28 | 31 | 33) {
                self.accent
            } else {
                GRIP
            };
            self.shell(vec3(0., 33., z), vec3(64., 70., len), 10., color);
            self.tilt(
                vec3(0., -9., z + 24.),
                vec3(63., 54., len - 36.),
                0.22,
                color,
            );
            self.shell(vec3(0., 68., z + 36.), vec3(54., 18., len - 85.), 6., DARK);
            self.shell(vec3(0., 75., z + 36.), vec3(50., 12., len - 89.), 4., STEEL);
            self.enamel(vec3(32.8, 50., rear - 79.), 110., 8., 0., DARK);
            self.enamel(vec3(33.4, 50., rear - 60.), 54., 3., 0., self.accent);
            for j in 0..4 {
                self.tilt(
                    vec3(0., 6., rear - 27. - j as f32 * 14.),
                    vec3(68., 44., 7.),
                    -0.28,
                    DARK,
                );
            }
        }
        self.shoulder_trim(rear);
    }
    fn long(&mut self, id: usize, load: f32) {
        let sniper = id >= 30;
        let y = if sniper { 60. } else { 55. };
        let tip = -LENGTH[id];
        let front = if sniper { -275. } else { -168. };
        let rear = if sniper { 293. } else { 187. };
        let w = match id {
            21 | 22 => 110.,
            30..=33 => 86.,
            13..=16 => 87.,
            _ => 78.,
        };
        let len = rear - front;
        let mid = (front + rear) * 0.5;
        self.stock(id);
        self.grip(if sniper { 220. } else { 140. });
        self.shell(vec3(0., 29., mid), vec3(w, 101., len), 11., self.accent);
        self.shell(vec3(0., 75., mid), vec3(w - 12., 21., len + 4.), 7., STEEL);
        self.part(vec3(0., 2., mid), vec3(w + 3., 14., len - 8.), GRIP);
        self.shell(vec3(0., 45., mid + 23.), vec3(w + 4., 37., 110.), 5., DARK);
        self.part(vec3(0., 47., mid + 38.), vec3(w + 6., 18., 73.), EDGE);
        let side = w * 0.5;
        self.enamel(vec3(side + 4., 47., mid + 27.), 42., 10., 0., STEEL);
        self.enamel(vec3(side + 1., 16., mid), len - 26., 3., 0., STEEL);
        self.enamel(vec3(side + 1., 45., front + 79.), 51., 16., 6., GRIP);
        self.enamel(vec3(side + 2., 45., front + 69.), 16., 8., 4., BRASS);
        for i in 0..3 {
            self.enamel(
                vec3(side + 2., 45., front + 84. + i as f32 * 6.),
                3.,
                8.,
                4.,
                EDGE,
            );
        }
        self.shell(vec3(0., 84., rear - 18.), vec3(w - 20., 8., 33.), 3., DARK);
        self.part(vec3(0., 88., rear - 18.), vec3(24., 2., 14.), STEEL);
        self.part(vec3(0., 89., rear - 18.), vec3(12., 2., 4.), self.accent);
        // Rails, lock pins and a pair of chevrons survive at hip-fire distance.
        for k in 0..7 {
            self.part(vec3(0., 88., 66. + k as f32 * 15.), vec3(48., 8., 9.), DARK)
        }
        for z in [front + 36., rear - 43.] {
            self.tube(
                vec3(-w * 0.5 - 2., 34., z),
                vec3(w * 0.5 + 2., 34., z),
                8.,
                8.,
                DARK,
            );
            self.tube(
                vec3(-w * 0.5 - 2., 34., z),
                vec3(-w * 0.5 - 3., 34., z),
                8.,
                0.,
                EDGE,
            );
        }
        for z in [104., 126.] {
            self.tilt(vec3(0., 42., z), vec3(w + 3., 43., 11.), 0.32, GRIP)
        }
        let nose = if id == 25 || id == 13 {
            tip + 186.
        } else {
            tip + 75.
        };
        let radius = match id {
            17..=20 => 29.,
            21..=22 | 31 => 24.,
            _ => 18.,
        };
        self.barrel(y, front + 22., tip, radius + 4., radius, DARK);
        if matches!(id, 13 | 25) {
            self.barrel(y, nose, tip, 34., 34., GRIP);
            for z in [tip + 15., nose - 34.] {
                self.band(y, z, 35., 8., self.accent)
            }
        } else if matches!(id, 21 | 22 | 31 | 33) {
            self.part(vec3(0., y, tip + 54.), vec3(78., 68., 108.), DARK);
            for k in 0..3 {
                self.tilt(
                    vec3(0., y, tip + 26. + k as f32 * 26.),
                    vec3(80., 42., 13.),
                    0.29,
                    STEEL,
                )
            }
        } else {
            self.band(y, tip + 25., radius + 6., 50., STEEL);
            self.band(y, tip + 41., radius + 8., 10., self.accent)
        }
        self.barrel(y, tip, tip - 1., radius, 0., 0x0c131d);
        let guard = match id {
            10 => -274.,
            11 | 12 | 15 => -313.,
            13 => -363.,
            16 => -371.,
            20 => -347.,
            17..=19 => tip + 132.,
            21 | 22 => -533.,
            25 => -549.,
            30 | 32 => -511.,
            31 | 33 => -655.,
            _ => tip * 0.71,
        };
        let z = (front + guard) * 0.5;
        let d = front - guard;
        if matches!(id, 17 | 18 | 20) {
            self.barrel(-5., front + 21., tip + 66., 22., 22., STEEL);
            self.barrel(-5., tip + 66., tip + 65., 22., 0., GRIP);
            self.part(vec3(0., -22., -257.), vec3(82., 78., 171.), self.accent);
            for j in 0..7 {
                self.part(
                    vec3(0., -27., -193. - 21. * j as f32),
                    vec3(84., 72., 6.),
                    DARK,
                )
            }
        } else {
            let tint = if matches!(id, 14 | 15 | 23 | 28 | 31 | 33) {
                self.accent
            } else {
                GRIP
            };
            self.shell(vec3(0., 34., z), vec3(73., 79., d + 2.), 10., tint);
            self.enamel(vec3(37.3, 19., z), d - 18., 4., 0., DARK);
            let n = (d / 36.).floor() as usize;
            for k in 0..n {
                let x = front - 20. - k as f32 * 36.;
                self.part(vec3(0., 43., x), vec3(75., 21., 21.), DARK);
                self.part(vec3(0., 75., x), vec3(55., 7., 23.), STEEL)
            }
            if id < 30 && id != 16 {
                self.tilt(
                    vec3(0., -59., -223.),
                    vec3(53., 130., 67.),
                    if id == 28 { 0.24 } else { 0.05 },
                    DARK,
                );
                self.part(vec3(0., -101., -222.), vec3(54., 14., 72.), self.accent);
            }
        }
        if matches!(id, 21 | 22) {
            for i in 0..7 {
                let a = i as f32 * 0.21;
                let p = vec3(-43. - 78. * a.sin(), -31. + 77. * a.cos(), -36.);
                self.tube(p + Vec3::Z * 44., p - Vec3::Z * 16., 7., 7., BRASS);
                self.tube(p - Vec3::Z * 16., p - Vec3::Z * 36., 7., 1., 0xab6737);
            }
        }
        if matches!(id, 21 | 22 | 31 | 32 | 33) {
            for x in [-35., 35.] {
                self.tube(
                    vec3(x, 12., guard + 35.),
                    vec3(x, -18., guard - 173.),
                    11.,
                    7.,
                    STEEL,
                );
                self.part(vec3(x, -18., guard - 174.), vec3(25., 35., 27.), GRIP)
            }
        }
        self.feed(id, load);
        if sniper {
            self.scope(id)
        } else {
            self.sight(id)
        }
    }
}

pub(super) fn paint(batch: &mut VfxBatch, pose: &WeaponPose, id: usize, reload: f32) {
    let mut gun = Body {
        b: batch,
        origin: pose.origin,
        r: pose.rot,
        unit: pose.scale * 0.001,
        accent: GUNS[id].color,
    };
    if matches!(id, 0..=9 | 34) {
        gun.pistol(id, reload);
        if id == 3 {
            gun.origin = gun.point(LEFT);
            gun.pistol(id, reload);
        }
    } else {
        gun.long(id, reload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn armory_geometry_and_reload_share_a_pose() {
        for id in 0..GUNS.len() {
            let sniper = (30..=33).contains(&id);
            let k = if sniper {
                FirearmKind::SniperRifle
            } else {
                FirearmKind::Smg
            };
            let (right, left) = k.grip_locals();
            let pose = WeaponPose {
                origin: Vec3::ZERO,
                rot: Quat::IDENTITY,
                scale: 1.,
                grip_l: left,
                grip_r: right,
                muzzle: muzzle(id),
                optic: k.optic_local(),
                pump_slide: 0.,
            };
            let rest = hand(&pose, id, 0.);
            assert!(rest.distance(hand(&pose, id, 1.)) < 0.001);
            assert!(magazine(id, 0.).center.distance(magazine(id, 0.5).center) > 90.);
            for phase in [0., 0.5, 1.] {
                let mut b = VfxBatch::new_collector(None);
                paint(&mut b, &pose, id, phase);
                let meshes = b.finish_collected();
                assert_eq!(meshes.len(), 1);
                let mesh = &meshes[0];
                assert!(mesh.vertices.iter().all(|v| v.position.is_finite()));
                assert!(
                    mesh.indices
                        .iter()
                        .all(|i| (*i as usize) < mesh.vertices.len())
                );
                assert!(
                    mesh.vertices
                        .iter()
                        .any(|v| v.position.distance(pose.muzzle) < 0.030)
                );
            }
        }
    }
}
