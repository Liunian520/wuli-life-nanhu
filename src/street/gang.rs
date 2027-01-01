//! 武理之岗 · Boxue Square. Local +Z faces the square, +X runs north along
//! the seat. This commemorative addition is not a surveyed campus feature.
use super::*;
mod portrait;

pub(super) const PLACE: Vec2 = bench_position(-1., 1);
const BOARD: f32 = -0.704;
pub(crate) const WIDTH: f32 = 0.808;
pub(crate) const CHAT: Vec3 = Vec3::new(BOARD, 0.833, 0.039);
pub(crate) const NAME: Vec3 = Vec3::new(BOARD, 1.097, 0.039);
pub(crate) fn world(p: Vec3) -> Vec3 {
    vec3(PLACE.x + p.z, p.y, PLACE.y - p.x)
}

fn plaque(s: &mut Scene) {
    let brass = 0xc79850;
    for side in [-1., 1.] {
        let leg = BOARD + 0.29 * side;
        s.cube(leg, 0.519, 0., 0.104, 0.038, 0.23, 0x4a3b2d);
        s.cube(leg, 0.572, 0., 0.052, 0.12, 0.052, brass);
    }
    s.cube(BOARD, 0.90, 0., 0.884, 0.59, 0.064, 0x253534);
    for side in [-1., 1.] {
        s.cube(
            BOARD,
            0.90 + side * 0.282,
            0.032,
            0.873,
            0.013,
            0.022,
            brass,
        );
        s.cube(BOARD + side * 0.43, 0.90, 0.032, 0.013, 0.552, 0.022, brass);
        for end in [-1., 1.] {
            let p = vec3(BOARD + side * 0.429, 0.90 + end * 0.282, 0.043);
            s.rod(p, p + Vec3::Z * 0.006, 0.011, 0.007, 0xffd88e, 8);
        }
    }
    s.cube(BOARD, 1.029, 0.035, WIDTH, 0.005, 0.008, brass);
}

pub(super) fn build(s: &mut Scene) {
    let old = (s.origin, s.yaw);
    s.origin = xyz(PLACE, 0.);
    s.yaw = PI;
    bench(s);
    s.yaw = -PI * 0.5;
    plaque(s);
    s.wall(PLACE.x, PLACE.y, 0.74, 2.4);
    let center = Vec3::new(0.145, 0., 0.);
    s.origin = world(center);
    // Keep the walk and projectile collision geometry independent of the
    // small sculpted features. Shoes and knees extend beyond the seat.
    s.wall(PLACE.x + 0.44, PLACE.y - center.x, 0.30, 0.55);
    s.collider(vec3(0., 0.82, 0.01), vec3(0.66, 0.64, 0.51));
    s.collider(vec3(-0.02, 1.307, 0.026), vec3(0.314, 0.38, 0.305));
    for side in [-1., 1.] {
        s.collider(vec3(side * 0.151, 0.55, 0.24), vec3(0.204, 0.226, 0.537));
        s.collider(vec3(side * 0.176, 0.266, 0.428), vec3(0.163, 0.475, 0.216));
    }
    let mut cast = Cast {
        s,
        offset: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };
    cast.legs();
    cast.parka();
    cast.parcel();
    cast.hands();
    // A slight tilt and turn towards the inscription, as in the portrait.
    cast.offset = vec3(-21., 1307., 38.);
    cast.rotation = Quat::from_rotation_z(0.119) * Quat::from_rotation_y(-0.154);
    cast.portrait();
    (s.origin, s.yaw) = old;
}

// Warm highlights on the rubbed areas, darker patina inside the recesses.
const BRONZE: u32 = 0xc9935b;
const COAT: u32 = 0x946440;
const GOLD: u32 = 0xe3ab60;
const SEAM: u32 = 0x4d3324;
const PANTS: u32 = 0x6d5741;
const LEATHER: u32 = 0x4b3b2d;
const FUR: [u32; 4] = [0x79573c, 0x5f432c, 0x694931, 0x584230];

// Dimensions below are millimetres, so a finger, a hem and a face can use
// the same profile tools. Bake the surfaces once with the rest of the square.
struct Cast<'a> {
    s: &'a mut Scene,
    offset: Vec3,
    rotation: Quat,
}

impl Cast<'_> {
    // Join elliptical sections with a continuous normal around the seam.
    // Cross the angular and longitudinal tangents to preserve folds and taper.
    fn skin(&mut self, color: u32, n: i32, rings: &[(Vec3, Vec3, Vec3)]) {
        // Keep the short fur ridges satin instead of catching mirror glints.
        let finish = if FUR.contains(&color) { 0. } else { 30. };
        let mut prev = [(Vec3::ZERO, Vec3::ZERO); geometry::CIRCLE_SAMPLES];
        let mut row = prev;
        for (i, &(p, a, b)) in rings.iter().enumerate() {
            let (p0, a0, b0) = rings[i.saturating_sub(1)];
            let (p1, a1, b1) = rings[(i + 1).min(rings.len() - 1)];
            for (j, (sn, cs)) in geometry::circle(n).enumerate() {
                let point = p + a * sn + b * cs;
                let tangent = p1 - p0 + (a1 - a0) * sn + (b1 - b0) * cs;
                let normal = (a * cs - b * sn).cross(tangent).normalize_or_zero();
                row[j] = (
                    (self.offset + self.rotation * point) * 0.001,
                    self.rotation * normal,
                );
                if i > 0 && j > 0 {
                    let face = [prev[j - 1], prev[j], row[j], row[j - 1]];
                    self.s
                        .emit_quad(face.map(|v| v.0), c(color), finish, face.map(|v| v.1));
                }
            }
            std::mem::swap(&mut row, &mut prev);
        }
    }

    // [centre x, height, centre z, half width, half depth].
    fn loft(&mut self, color: u32, n: i32, rows: &[[i32; 5]]) {
        let rings: Vec<_> = rows
            .iter()
            .map(|r| {
                let [x, y, z, w, d] = r.map(|t| t as f32);
                (vec3(x, y, z), Vec3::X * w, Vec3::Z * d)
            })
            .collect();
        self.skin(color, n, &rings);
    }

    // A swept, tapered stroke. Transport the cross section along the spine
    // instead of picking a new reference axis at every bend.
    fn line(&mut self, color: u32, n: i32, path: &[[i32; 4]]) {
        let at = |i: usize| {
            let [x, y, z, _] = path[i].map(|v| v as f32);
            vec3(x, y, z)
        };
        let mut axis = (at(1) - at(0)).normalize().any_orthonormal_vector();
        let rings: Vec<_> = path
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let tangent =
                    (at((i + 1).min(path.len() - 1)) - at(i.saturating_sub(1))).normalize();
                let b = axis.cross(tangent).normalize();
                axis = tangent.cross(b);
                let r = p[3] as f32;
                (at(i), axis * r, b * r)
            })
            .collect();
        self.skin(color, n, &rings);
    }

    fn oval(&mut self, color: u32, n: i32, center: [i32; 3], r: [i32; 3]) {
        let [x, y, z] = center.map(|v| v as f32);
        let [w, h, d] = r.map(|v| v as f32);
        let rings = [-1.56_f32, -0.79, 0., 0.79, 1.56].map(|a| {
            (
                vec3(x, y + h * a.sin(), z),
                Vec3::X * w * a.cos(),
                Vec3::Z * d * a.cos(),
            )
        });
        self.skin(color, n, &rings);
    }

    fn legs(&mut self) {
        for side in [-1, 1] {
            let knee = side * 153;
            let foot = side * 183;
            let z = 425 + side * 34;
            // Weight on the slats, knees just beyond the front edge.
            self.line(
                PANTS,
                16,
                &[
                    [side * 94, 575, -182, 42],
                    [side * 102, 592, -92, 106],
                    [side * 110, 598, 47, 99],
                    [side * 128, 582, 210, 105],
                    [knee, 560, z - 60, 104],
                    [knee, 542, z, 104],
                    [knee, 499, z + 7, 98],
                    [side * 161, 442, z, 91],
                    [side * 164, 390, z - 6, 87],
                    [side * 177, 247, z - 21, 78],
                    [foot, 208, z - 25, 85],
                    [foot, 177, z - 19, 76],
                    [foot, 150, z - 18, 81],
                    [foot, 134, z - 19, 68],
                    [foot, 105, z - 19, 65],
                ],
            );
            for (h, d) in [(172, 55), (206, 55), (440, 87)] {
                let x = if h == 440 { side * 161 } else { foot };
                self.line(
                    0x70563e,
                    6,
                    &[
                        [x - 69, h - 13, z - 12, 2],
                        [x - 44, h + 5, z + d - 12, 7],
                        [x + 13, h + 9, z + d, 8],
                        [x + 62, h - 6, z + d - 34, 2],
                    ],
                );
            }
            // Out-turned shoes with a stacked sole, tongue and laces.
            self.loft(
                LEATHER,
                16,
                &[
                    [foot, 22, z + 30, 4, 5],
                    [foot + side * 15, 24, z + 29, 84, 161],
                    [foot + side * 15, 54, z + 29, 86, 163],
                    [foot + side * 15, 76, z + 28, 83, 159],
                    [foot + side * 10, 97, z + 18, 80, 145],
                    [foot, 119, z - 13, 77, 110],
                    [foot, 155, z - 26, 72, 84],
                    [foot, 159, z - 26, 44, 69],
                ],
            );
            self.loft(
                0x94724d,
                16,
                &[
                    [foot + side * 15, 44, z + 29, 87, 164],
                    [foot + side * 15, 55, z + 29, 88, 165],
                    [foot + side * 15, 60, z + 29, 86, 163],
                ],
            );
            for i in 0..4 {
                let y = 139 - i * 9;
                let depth = z + 76 + i * 19;
                self.line(
                    0xb78e56,
                    6,
                    &[
                        [foot - 43, y - 17, depth, 2],
                        [foot - 28, y - 4, depth, 5],
                        [foot, y, depth + 2, 5],
                        [foot + 27, y - 5, depth + 4, 5],
                        [foot + 45, y - 17, depth, 2],
                    ],
                );
            }
        }
    }

    fn parka(&mut self) {
        self.loft(
            COAT,
            24,
            &[
                [0, 512, -65, 180, 119],
                [0, 551, -53, 240, 187],
                [0, 633, -41, 253, 199],
                [0, 691, -39, 243, 196],
                [0, 727, -40, 254, 203],
                [0, 790, -41, 233, 195],
                [0, 937, -49, 242, 188],
                [0, 1015, -53, 254, 158],
                [0, 1067, -68, 204, 129],
                [0, 1096, -59, 114, 94],
                [0, 1092, -52, 37, 41],
            ],
        );
        self.loft(
            BRONZE,
            16,
            &[
                [0, 989, -18, 113, 102],
                [0, 1087, -11, 97, 91],
                [-12, 1178, 13, 96, 94],
                [-18, 1240, 14, 107, 95],
            ],
        );
        // Lighter shirt between the two rolled edges of the open jacket.
        self.loft(
            0xc69558,
            16,
            &[
                [0, 628, 103, 108, 70],
                [0, 720, 98, 121, 81],
                [0, 916, 100, 128, 69],
                [0, 1000, 68, 138, 76],
                [0, 1042, 56, 125, 45],
                [0, 1047, 48, 102, 32],
            ],
        );
        self.line(
            0xf2c57b,
            8,
            &[
                [-113, 1050, 64, 6],
                [-77, 1025, 109, 7],
                [-39, 1011, 132, 7],
                [6, 1009, 136, 7],
                [63, 1016, 122, 7],
                [110, 1046, 78, 6],
            ],
        );
        // The hood wraps behind the ears and slopes into wide, tufty lapels.
        self.loft(
            SEAM,
            20,
            &[
                [0, 915, -149, 129, 90],
                [0, 995, -139, 245, 141],
                [0, 1090, -118, 237, 180],
                [0, 1159, -131, 188, 142],
                [0, 1170, -136, 58, 68],
            ],
        );
        for k in [-1, 1] {
            self.line(
                SEAM,
                10,
                &[
                    [k * 124, 619, 140, 22],
                    [k * 112, 706, 149, 27],
                    [k * 126, 831, 136, 28],
                    [k * 145, 933, 114, 35],
                    [k * 174, 1028, 52, 44],
                    [k * 154, 1091, 32, 40],
                ],
            );
            self.line(
                GOLD,
                6,
                &[
                    [k * 101, 625, 159, 4],
                    [k * 92, 710, 168, 4],
                    [k * 110, 831, 159, 5],
                    [k * 129, 939, 143, 5],
                    [k * 142, 1000, 111, 4],
                ],
            );
            let trim = [
                [k * 112, 883, 146, 18],
                [k * 147, 972, 121, 40],
                [k * 171, 1031, 77, 59],
                [k * 182, 1092, -2, 63],
                [k * 172, 1137, -89, 53],
                [k * 122, 1160, -162, 51],
                [k * 40, 1168, -197, 46],
                [0, 1167, -205, 42],
            ];
            // Fur follows the curve of the hood. Overlap the tufts in the
            // direction of the nap and tuck both ends into the collar.
            self.line(0x523f32, 14, &trim);
            for (i, pair) in trim.windows(2).enumerate() {
                let [a, b, d, lower_r] = pair[0];
                let [x, y, z, r] = pair[1];
                for j in 0..10 {
                    let phase = (i as i32 * 31 + j * 13 + 5 * k + 37) % 23;
                    let f = (j % 5) * 15 - 31 + phase % 7;
                    let along = 7 + j / 5 * 12 + phase % 6;
                    let px = a + (x - a) * along / 24 + k * f;
                    let py = b + (y - b) * along / 24;
                    let pz = d + (z - d) * along / 24;
                    let depth = lower_r + (r - lower_r) * along / 24 - f.abs() / 3;
                    let height = if i < 2 { 18 } else { depth - 3 };
                    let front = if i < 2 { depth } else { depth / 2 };
                    let fall = if i < 2 { 46 } else { 24 };
                    self.line(
                        FUR[phase as usize % FUR.len()],
                        6,
                        &[
                            [px - k * 8, py + 7, pz + 4, 8],
                            [px, py + height, pz + front - 9, 14],
                            [px + k * 6, py + height - fall / 3, pz + front + 3, 13],
                            [px + k * 7, py + height - fall + 6, pz + front + 16, 9],
                            [
                                px + k * (phase - 5),
                                py + height - fall - phase,
                                pz + front + 22,
                                2,
                            ],
                        ],
                    );
                }
            }
            // Folds compress on the inside of the bent elbow.
            self.line(
                COAT,
                14,
                &[
                    [k * 163, 1005, -49, 89],
                    [k * 224, 974, -31, 115],
                    [k * 257, 912, -6, 118],
                    [k * 286, 856, 38, 103],
                    [k * 306, 787, 93, 120],
                    [k * 302, 756, 147, 116],
                    [k * 275, 763, 197, 111],
                    [k * 247, 795, 243, 120],
                    [k * 217, 829, 269, 96],
                    [k * 201, 846, 276, 85],
                ],
            );
            self.line(
                0x67462d,
                14,
                &[
                    [k * 227, 816, 265, 93],
                    [k * 203, 842, 276, 83],
                    [k * 179, 873, 286, 74],
                    [k * 174, 878, 286, 62],
                    [k * 170, 880, 286, 20],
                ],
            );
            for j in -4..=4 {
                let t = j as f32 * 0.31;
                let a = (t.sin() * 57.) as i32;
                let b = (t.cos() * 82.) as i32;
                self.line(
                    0x926540,
                    5,
                    &[
                        [k * (225 + a), 816 + a, 263 + b, 3],
                        [k * (201 + a), 842 + a, 280 + b, 5],
                        [k * (182 + a), 864 + a, 286 + b * 9 / 10, 3],
                    ],
                );
            }
            for h in [0, 37] {
                self.line(
                    0x8e6140,
                    6,
                    &[
                        [k * 347, 758 + h, 223 - h, 2],
                        [k * 321, 764 + h, 254 - h, 9],
                        [k * 299, 756 + h, 279 - h, 7],
                        [k * 285, 733 + h, 296 - h, 2],
                    ],
                );
            }
        }
    }
    fn parcel(&mut self) {
        // Two wrapped portions, the gathered folds and the loop handles seen
        // in the reference. Keep them in bronze rather than transparent film.
        for k in [-1, 1] {
            let x = k * 56;
            let h = k * 19;
            self.loft(
                if k < 0 { 0xab6938 } else { 0xd9a353 },
                10,
                &[
                    [x, 816 + h, 274, 2, 2],
                    [x, 825 + h, 274, 47, 40],
                    [x, 857 + h, 274, 72, 61],
                    [x, 947 + h, 265, 81, 68],
                    [x, 983 + h, 254, 69, 57],
                    [x, 1006 + h, 243, 48, 54],
                    [x, 1024 + h, 243, 17, 16],
                    [x + 5, 1026 + h, 243, 1, 1],
                ],
            );
            for j in -2..=2 {
                self.line(
                    0xeabd74,
                    5,
                    &[
                        [x + j * 26, 888 + h, 332 - j * j * 4, 2],
                        [x + j * 30, 951 + h, 329 - j * j * 5, 6],
                        [x + j * 17 + k * 9, 991 + h + j * 3, 306 - j * j * 4, 10],
                        [x + j * 13 - 9, 1018 + h + j * 7, 271, 2],
                    ],
                );
            }
            self.line(
                0xd5a76b,
                7,
                &[
                    [x - 54, 959 + h, 262, 10],
                    [x - 50, 1025 + h, 246, 6],
                    [x - 42, 1066 + h, 229, 5],
                    [x - 21, 1079 + h, 222, 5],
                    [x + 5, 1074 + h, 233, 5],
                    [x + 35, 1042 + h, 252, 5],
                    [x + 58, 973 + h, 272, 10],
                ],
            );
        }
    }

    fn hands(&mut self) {
        for k in [-1, 1] {
            let h = -k * 6;
            self.line(
                BRONZE,
                14,
                &[
                    [k * 202, 839, 274, 55],
                    [k * 166, 867 + h, 300, 60],
                    [k * 136, 883 + h, 322, 59],
                    [k * 111, 891 + h, 328, 55],
                    [k * 93, 896 + h, 328, 49],
                    [k * 73, 899 + h, 327, 26],
                ],
            );
            self.line(
                0xc58d52,
                9,
                &[
                    [k * 149, 915 + h, 309, 24],
                    [k * 127, 934 + h, 292, 19],
                    [k * 99, 951 + h, 282, 16],
                    [k * 88, 957 + h, 282, 7],
                ],
            );
            // Fingers curl inwards around the parcels. Offset the index fingers
            // and overlap the tips instead of mirroring two flat grips.
            for (i, len) in [23, 10, 11, 34].into_iter().enumerate() {
                let i = i as i32;
                let y = 928 + h - i * 24;
                let z = 362 - (i - 1).pow(2) * 4;
                let reach = if i == 0 { len - 10 * k } else { len + k * 5 };
                let lift = if i == 0 { 11 } else { 1 + i * 2 };
                self.line(
                    0xd19b5e,
                    10,
                    &[
                        [k * 146, y - 11, z - 29, 14],
                        [k * 118, y - 1, z - 1, 17],
                        [k * 94, y + 4, z + 9, 16],
                        [k * 73, y + 10, z + 9, 15],
                        [k * (reach + 19), y + lift + 6, z + 4, 14],
                        [k * (reach + 5), y + lift + 4, z - 1, 12],
                        [k * reach, y + lift + 1, z - 6, 9],
                        [k * (reach - 3), y + lift - 3, z - 12, 2],
                    ],
                );
            }
        }
    }
}
