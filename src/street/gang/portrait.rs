//! Portrait study in the local eye-line frame. The closed rings carry the
//! sculpted cheek, eyelid and lip relief, with patina sampled at the vertices
//! from the supplied portrait. No billboard or camera-dependent face texture.
use super::*;

const HAIR: u32 = 0x392b23;
const FACE: u32 = 0xdfad72;

// Each horizontal ring has 80 points, tightly spaced at the front. A point
// is XYZ in hundredths of a millimetre (little-endian i16), then one byte
// of tonal relief. The seam closes behind the head.
const COLS: usize = 80;
const ROWS: usize = 98;
const HEAD: &[u8; COLS * ROWS * 7] = include_bytes!("../../../assets/wuli-gang-face.mesh");

impl Cast<'_> {
    pub(super) fn portrait(&mut self) {
        self.face();
        for k in [-1, 1] {
            self.oval(FACE, 12, [k * 124, -42, -3], [18, 37, 23]);
            self.oval(0x986137, 10, [k * 130, -40, 10], [10, 25, 14]);
            self.line(
                0xd9a46c,
                7,
                &[
                    [k * 124, -64, 18, 3],
                    [k * 137, -44, 18, 5],
                    [k * 138, -23, 10, 5],
                    [k * 130, -10, 5, 4],
                    [k * 119, -14, 11, 1],
                ],
            );
        }
        self.hair();
    }

    fn face(&mut self) {
        let sample = |i: usize, j: usize| {
            let index = (i * COLS + j) * 7;
            let coord =
                |k: usize| i16::from_le_bytes([HEAD[index + k], HEAD[index + k + 1]]) as f32 * 0.01;
            vec3(coord(0), coord(2), coord(4))
        };
        let mut previous = [(Vec3::ZERO, Vec3::ZERO, [0; 4]); COLS];
        let mut current = previous;
        for i in 0..ROWS {
            for (j, v) in current.iter_mut().enumerate() {
                let p = sample(i, j);
                let dx = sample(i, (j + 1) % COLS) - sample(i, (j + COLS - 1) % COLS);
                let dy = sample((i + 1).min(ROWS - 1), j) - sample(i.saturating_sub(1), j);
                let n = dx.cross(dy).normalize();
                let t = HEAD[(i * COLS + j) * 7 + 6] as f32;
                let pigment = [(1.20 * t) as u8, (0.89 * t) as u8, (0.55 * t) as u8, 255];
                *v = (
                    (self.offset + self.rotation * p) * 0.001,
                    self.rotation * n,
                    pigment,
                );
            }
            if i > 0 {
                for j in 0..COLS {
                    let right = (j + 1) % COLS;
                    let face = [previous[j], previous[right], current[right], current[j]];
                    // Satin face against the polished metal on the hair and coat.
                    self.s.emit_colored_quad(
                        face.map(|v| v.0),
                        face.map(|v| v.2),
                        0.,
                        face.map(|v| v.1),
                    );
                }
            }
            std::mem::swap(&mut current, &mut previous);
        }
    }

    // Corner cutting on position and radius keeps the locks curved even
    // when inspecting the silhouette from the rear of the seat.
    fn lock(&mut self, color: u32, path: &[[i32; 4]]) {
        let mut smooth = Vec::with_capacity(2 * path.len());
        smooth.push(path[0]);
        for pair in path.windows(2) {
            for j in [1, 3] {
                smooth.push(std::array::from_fn(|i| {
                    ((4 - j) * pair[0][i] + j * pair[1][i]) / 4
                }));
            }
        }
        smooth.push(path[path.len() - 1]);
        self.line(color, 8, &smooth);
    }

    fn hair(&mut self) {
        self.loft(
            HAIR,
            28,
            &[
                [0, -87, -91, 62, 28],
                [0, -63, -76, 104, 63],
                [0, -30, -61, 124, 90],
                [0, 2, -52, 131, 111],
                [0, 30, -43, 139, 125],
                [0, 73, -27, 149, 152],
                [0, 93, -19, 146, 158],
                [0, 114, -16, 138, 161],
                [-4, 137, -19, 123, 154],
                [-8, 153, -22, 108, 142],
                [-14, 171, -20, 86, 116],
                [-20, 186, -15, 50, 81],
                [-20, 191, -18, 3, 3],
            ],
        );
        for k in [-1, 1] {
            self.lock(
                HAIR,
                &[
                    [k * 118, -44, 41, 3],
                    [k * 127, 3, 42, 15],
                    [k * 123, 54, 47, 25],
                    [k * 116, 95, 50, 36],
                    [k * 87, 117, 77, 41],
                    [k * 55, 130, 79, 41],
                    [8, 134, 81, 21],
                ],
            );
            // Round the temples underneath the fringe, then sweep the ends
            // sideways above the ears.
            self.lock(
                0x3e2c21,
                &[
                    [k * 119, 3, 46, 5],
                    [k * 120, 34, 70, 21],
                    [k * 113, 56, 90, 24],
                    [k * 91, 73, 116, 26],
                    [k * 56, 100, 123, 28],
                    [k * 28, 119, 110, 20],
                ],
            );
            // Short taper at the ears and a longer nape, swept back.
            for i in 0..6 {
                let z = 81 - i * 34;
                let h = i * i * 3;
                let x = if i == 5 { 15 } else { 0 };
                self.lock(
                    if i % 2 == 0 { 0x473327 } else { 0x3c2d25 },
                    &[
                        [k * 24, 156, z - 8, 9],
                        [k * 70, 152 - i * 2, z, 23],
                        [k * (107 - x), 126 - i * 2, z + 7, 26],
                        [k * (130 - x), 92 - i * 3, z + 13, 20],
                        [k * (139 - x), 54 - h / 2, z + 4, 14],
                        [k * (133 - x), 37 - h, z - 14, 9],
                        [k * (111 - x), 13 - h, z - 25, 2],
                    ],
                );
            }
        }
        // Left fringe crosses the brow, the shorter wave opens to the right.
        for k in [-1, 1] {
            for i in (0..5).rev() {
                let x = 8 * i;
                let z = i * 8;
                let shift = if k < 0 { -15 } else { 1 };
                self.lock(
                    [0x432e23, 0x51392a, 0x453125, 0x49362b, HAIR][i as usize],
                    &[
                        [18 + k * x, 136 + i * 3, 54 - z, 9],
                        [15 + k * (8 + x), 148 + i * 3 - 5 * k, 95 - z, 22],
                        [17 + k * (21 + x), 131 + i * 5 - 7 * k, 131 - z, 26],
                        [17 + k * (25 + x), 101 + i * 6, 149 - z, 27],
                        [17 + k * (38 + x), 77 + i * 5 + shift / 2, 146 - z, 23],
                        [17 + k * (63 + x), 65 + i * 3 + shift, 131 - z, 21],
                        [17 + k * (89 + x), 61 + shift, 103 - z, 16],
                        [17 + k * (112 + x / 2), 62 + shift - i * 6, 61 - z, 2],
                    ],
                );
            }
        }
        self.lock(
            0x4b3326,
            &[
                [-22, 122, 141, 8],
                [-36, 84, 161, 11],
                [-54, 60, 153, 10],
                [-76, 46, 133, 9],
                [-98, 44, 111, 6],
                [-115, 53, 82, 1],
            ],
        );
        // Loose forelock and the small turn at the part in the photograph.
        self.lock(
            0x493126,
            &[
                [20, 144, 106, 8],
                [19, 119, 150, 12],
                [3, 82, 161, 12],
                [-20, 61, 154, 10],
                [-50, 48, 136, 6],
                [-75, 50, 109, 1],
            ],
        );
        self.lock(
            0x563826,
            &[
                [14, 137, 143, 4],
                [10, 97, 163, 5],
                [-8, 76, 165, 4],
                [-22, 65, 164, 3],
                [-43, 58, 142, 1],
            ],
        );
    }
}
