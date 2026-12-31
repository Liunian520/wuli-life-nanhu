//! Nanhu engineering centre. Roof traces and design references in docs/SURVEY.md.
use super::*;
mod access;
pub(crate) use access::hall_grade;

const SHELL: u32 = 0xe7e5de;
const REVEAL: u32 = 0x858887;
const GLASS: u32 = 0x36637a;
const BRONZE: u32 = 0xad6743;
const DARK: u32 = 0x3c4143;
const H: f32 = 23.4;

// The long walls use inset groups in a pale concrete grid, with a lower
// spandrel and a fine mullion within each bay.
fn ribbon(s: &mut Scene, span: f32, bays: i32, side: f32) {
    let pitch = (span - 1.96) / bays as f32;
    for floor in 0..6 {
        let y = 2.0 + 3.9 * floor as f32;
        s.cube(0., y, side, span - 1.96, 2.85, 0.1, GLASS);
        s.cube(0., y - 1.19, side + 0.08, span - 1.96, 0.48, 0.13, DARK);
        s.cube(0., y - 1.54, side + 0.18, span - 1.66, 0.22, 0.55, REVEAL);
    }
    for j in 0..=bays {
        let x = (j as f32 - bays as f32 * 0.5) * pitch;
        s.cube(x, H * 0.5, side + 0.15, 0.54, H - 0.65, 0.55, SHELL);
        if j < bays {
            for m in 1..=2 {
                s.cube(
                    x + pitch * m as f32 / 3.,
                    H * 0.5,
                    side + 0.055,
                    0.07,
                    H - 0.8,
                    0.09,
                    REVEAL,
                );
            }
        }
    }
}

// On the completed northern block the glass turns the corner, framed on
// two sides. The red fins occupy the far end of each face, not the corner.
fn teaching_corner(s: &mut Scene, w: f32, d: f32) {
    for front in [true, false] {
        let (span, edge, sign) = if front {
            (w, d * 0.5, 1.)
        } else {
            (d, w * 0.5, -1.)
        };
        s.yaw = if front { 0. } else { PI * 0.5 };
        let half = span * 0.5;
        let end = if front { 0. } else { 12. };
        let pane = span - end;
        s.cube(
            sign * -end * 0.5,
            2.38,
            edge + 0.08,
            pane,
            4.76,
            0.21,
            GLASS,
        );
        for i in 0..=(pane * 0.5) as i32 {
            s.cube(
                sign * (-half + i as f32 * 2.),
                2.38,
                edge + 0.2,
                0.09,
                4.76,
                0.12,
                DARK,
            );
        }
        for y in [0.42, 1.82, 3.32] {
            s.cube(-sign * end * 0.5, y, edge + 0.2, pane, 0.095, 0.14, DARK);
        }
        s.cube(0., 13.63, edge + 0.25, span, 16.8, 0.54, 0x244860);
        for j in 1..(span / 1.5) as i32 {
            s.cube(
                j as f32 * 1.5 - half,
                13.64,
                edge + 0.57,
                0.055,
                16.8,
                0.12,
                DARK,
            );
        }
        for j in 0..=10 {
            s.cube(
                0.,
                5.62 + j as f32 * 1.61,
                edge + 0.59,
                span,
                0.075,
                0.16,
                DARK,
            );
        }
        for (y, height) in [(5.05, 1.24), (22.98, 2.66)] {
            s.cube(
                -sign * 0.84,
                y,
                edge + 0.85,
                span + 1.68,
                height,
                1.76,
                SHELL,
            );
        }
        s.cube(
            sign * (half - 0.58),
            13.68,
            edge + 0.88,
            1.16,
            16.1,
            1.78,
            SHELL,
        );
        let n = if front { 13 } else { 26 };
        let pitch = if front { 0.73 } else { 0.59 };
        for j in 0..n {
            for row in 0..5 {
                let depth = if !front && (row * 2 + j) % 9 < 4 {
                    1.48
                } else {
                    1.19
                };
                s.cube(
                    sign * (half - 1.57 - j as f32 * pitch),
                    7.27 + 3.2 * row as f32,
                    edge + depth,
                    0.21,
                    3.2,
                    0.85,
                    0x823f30,
                );
            }
        }
    }
    s.yaw = 0.;
    for j in 0..5 {
        for level in 0..4 {
            s.cube(
                -w * 0.5 - 0.06,
                level as f32 * 1.01 + 0.76,
                -d * 0.5 + 2.4 + j as f32 * 1.46,
                0.14,
                0.48,
                0.52,
                DARK,
            );
        }
    }
}

// Graduated openings and low rails on the south gallery, visible behind
// the glazed corner. The two upper rows span multiple lower bays.
fn teaching_gallery(s: &mut Scene, w: f32, d: f32) {
    let edge = d * 0.5;
    for level in 0..6 {
        let y = 1.99 + level as f32 * 3.9;
        let n = [18, 18, 12, 12, 6, 6][level];
        let pitch = (w - 1.66) / n as f32;
        for j in 0..n {
            let x = (j as f32 + 0.5 - n as f32 * 0.5) * pitch;
            s.cube(x, y, edge + 0.34, pitch - 0.44, 3., 0.62, REVEAL);
            s.cube(x, y + 0.05, edge + 0.67, pitch - 0.7, 2.67, 0.06, GLASS);
            for k in 1..=level / 2 + 1 {
                let offset = k as f32 / (level / 2 + 2) as f32 - 0.5;
                s.cube(
                    x + (pitch - 0.7) * offset,
                    y,
                    edge + 0.73,
                    0.075,
                    2.68,
                    0.08,
                    DARK,
                );
            }
            for k in 0..3 {
                s.cube(
                    x,
                    y - 1.26 + k as f32 * 0.22,
                    edge + 1.06,
                    pitch - 0.38,
                    0.066,
                    0.092,
                    0x694738,
                );
            }
        }
        for j in 0..=n {
            let x = (j as f32 - n as f32 * 0.5) * pitch;
            s.cube(x, y, edge + 0.58, 0.55, 3.9, 1.26, SHELL);
        }
        s.cube(0., y - 1.87, edge + 0.58, w, 0.79, 1.25, SHELL);
    }
}

// Facing the central lawn. The projecting screen stops above a glazed lobby.
fn west(s: &mut Scene, i: usize, b: Wing) {
    s.yaw = PI * 0.5;
    let z = b.size.x * 0.5;
    let w = b.size.y;
    s.cube(0., 11.7, z + 0.09, w - 2., 21.7, 0.24, GLASS);
    for j in 1..=6 {
        s.cube(0., j as f32 * 3.6, z + 0.24, w - 2., 0.14, 0.16, DARK);
    }
    for j in 1..(w as i32 / 2) {
        s.cube(
            -w * 0.5 + j as f32 * 2.,
            11.7,
            z + 0.23,
            0.095,
            21.7,
            0.18,
            DARK,
        );
    }
    for y in [4.85, 22.45] {
        s.cube(0., y, z + 0.78, w - 0.7, 1.15, 2.04, SHELL);
    }
    for j in 0..(w as i32) {
        s.cube(
            -w * 0.5 + 0.6 + j as f32,
            21.05,
            z + 1.,
            0.27,
            1.83,
            0.7,
            BRONZE,
        );
    }
    // Deep inclined border on the courtyard wing.
    if i == 17 {
        for x in [-10., 8.] {
            s.rod(
                vec3(x + 3., 5.35, z + 0.86),
                vec3(x - 1., 21.8, z + 0.86),
                0.74,
                0.74,
                REVEAL,
                4,
            );
        }
    }
    s.yaw = 0.;
}

// The outer wall of a hall is a solid collider. Keep the fine reveals and
// steelwork visual only. The two lights are separated by a band of masonry.
fn west_light(s: &mut Scene, x: f32, z: f32, low: f32, high: f32, width: f32) {
    let y = (low + high) * 0.5;
    let h = high - low;
    s.cube(x - 0.05, y, z, 0.12, h, width, DARK);
    s.cube(x - 0.12, y, z, 0.04, h - 0.15, width - 0.14, 0x36637a);
    for side in [-1., 1.] {
        s.cube(
            x - 0.14,
            y,
            z + side * (width + 0.1) * 0.5,
            0.3,
            h,
            0.12,
            SHELL,
        );
    }
    s.cube(x - 0.16, low, z, 0.34, 0.12, width + 0.24, REVEAL);
    if width > 1.24 {
        s.cube(x - 0.16, y, z, 0.06, h, 0.066, DARK);
    }
    let panes = if h > 5. { 8 } else { 4 };
    for j in 1..panes {
        s.cube(
            x - 0.16,
            low + h * j as f32 / panes as f32,
            z,
            0.06,
            0.065,
            width,
            DARK,
        );
    }
}

// Registration of the first narrow light on the long hall. Both the low
// recess and the two visible roadside saplings are tied to this bay.
const FIRST_LIGHT: f32 = -27.86;
fn west_hall(s: &mut Scene, long: bool, w: f32, d: f32, h: f32) {
    let x = -0.5 * w;
    if long {
        // Only the first pair beyond the blind north return is in the
        // exterior photograph. The red-brown field is not a verified door.
        let z = FIRST_LIGHT;
        for (u, width) in [(z, 1.07), (z + 2.29, 1.51)] {
            west_light(s, x, u, 5.96, 15.22, width);
            west_light(s, x, u, 16.36, 20.48, width);
        }
        // The photograph cuts through the dark return at the right.
        // Model only the visible framing, with a continuous masonry foot.
        s.cube(x - 0.05, 2.53, z + 0.43, 0.12, 4.7, 2.61, 0x854335);
        s.cube(x - 0.18, 2.53, z - 0.97, 0.38, 4.7, 0.19, SHELL);
        s.cube(x - 0.08, 2.53, z + 2.24, 0.14, 4.7, 1.02, 0x244860);
        for u in [1.76, 2.23, 2.72] {
            s.cube(x - 0.16, 2.53, z + u, 0.08, 4.7, 0.06, DARK);
        }
        for y in [3.76, 4.56] {
            s.cube(x - 0.16, y, z + 2.24, 0.08, 0.07, 1.02, DARK);
        }
        s.cube(x - 0.19, 4.94, z + 0.84, 0.43, 0.17, 3.84, SHELL);
        let end = z + 2.76;
        s.cube(
            x - 0.12,
            0.1,
            (end - d * 0.5) * 0.5,
            0.26,
            0.2,
            end + d * 0.5,
            0xc7c0b1,
        );
        // Retain the earlier high windows only on the obscured stretch.
        let pitch = d / 15.;
        for j in 5..15 {
            let z = (j as f32 + 0.5) * pitch - d * 0.5;
            s.cube(x - 0.08, h - 3.37, z, 0.22, 2.64, pitch - 0.81, GLASS);
            s.cube(x - 0.08, h - 3.37, z, 0.32, 2.64, 0.12, DARK);
        }
    } else {
        // Both long sides in the wind tunnel panorama have alternating
        // groups of narrow and wide lights. Register against the roof ends.
        for i in 0..17 {
            let z = -21.5 + (i as f32 + 0.5) * (38.5 / 17.);
            let bottom = if matches!(i, 3..=9 | 14..=16) {
                1.46
            } else {
                0.86
            };
            let top = if i >= 8 { 1.38 } else { 0.86 };
            west_light(s, x, z, 5.92, 15.62, bottom);
            west_light(s, x, z, 16.56, 20.55, top);
        }
    }
}

fn hall(s: &mut Scene, long: bool, w: f32, d: f32, h: f32) {
    let (span, run, offset) = if long {
        (w - 10., d - 1.9, 3.3)
    } else {
        (w - 13., d - 21., 0.)
    };
    s.cube(offset, h + 0.42, 0., span, 0.79, run, 0xf4f3e7);
    s.cube(offset, h + 0.87, 0., 0.37, 0.16, run, 0xbcbcb6);
    let panels: &[f32] = if long {
        &[-42., -34., -16., -6.5, 3., 12., 30., 39.]
    } else {
        &[-12., -4., 4., 12.]
    };
    for &z in panels {
        for sign in [-1., 1.] {
            s.floor(
                offset + sign * span * 0.246,
                z,
                span * 0.405,
                1.45,
                h + 0.84,
                0xb5b9b7,
            );
        }
    }
    west_hall(s, long, w, d, h);
    for side in [-1., 1.] {
        s.cube(side * (w * 0.5 + 0.08), h - 0.81, 0., 0.31, 0.23, d, REVEAL);
    }
    // Two registers of slots along the east wall. The long roof extends
    // well north of the glazing. The short hall has two solid end returns.
    let x = w * 0.5;
    let (start, len, count) = if long {
        (-29., 78., 34)
    } else {
        (-21.5, 38.5, 17)
    };
    let pitch = len / count as f32;
    let mid = start + len * 0.5;
    let split = h - 7.1;
    let sill = 5.92;
    for i in 0..count {
        let z = start + (i as f32 + 0.5) * pitch;
        let width = pitch * 0.53;
        // The short upper lights are distinct from the much taller lower row.
        for (base, top) in [(sill, split - 0.21), (split + 0.24, h - 2.8)] {
            let y = (base + top) * 0.5;
            s.cube(x + 0.055, y, z, 0.13, top - base, width, DARK);
            s.cube(x + 0.13, y, z, 0.04, top - base - 0.2, width - 0.17, GLASS);
        }
    }
    for y in [sill - 0.2, split, h - 2.6] {
        s.cube(x + 0.17, y, mid, 0.52, 0.23, len + 0.38, SHELL);
    }
    if long {
        // Solid north return, with small punched openings above the apron.
        for i in 0..6 {
            let z = -d * 0.5 + 3.6 + i as f32 * 2.5;
            for y in [8.7, 14.2, 19.7] {
                s.cube(x + 0.07, y, z, 0.18, 1.34, 1.07, GLASS);
            }
        }
    }
    for group in -2_i32..=2 {
        for k in -1..=1 {
            let x = 7.35 * group as f32 + 1.46 * k as f32;
            s.cube(x, h - 3.33, -d * 0.5 - 0.09, 1.17, 2.66, 0.2, GLASS);
        }
        // Narrower outer clusters on the south end. The two heights share
        // the same centres, leaving masonry between adjacent clusters.
        let panes = if group.abs() == 2 || (long && group == 1) {
            2
        } else {
            3
        };
        for k in 0..panes {
            let x = group as f32 * 7.65 + (k as f32 - (panes - 1) as f32 * 0.5) * 1.94;
            let z = d * 0.5 + 0.08;
            // Leave a lintel clear above the 6 m south shutter.
            let sill = if !long && group == 1 { 6.9 } else { sill };
            s.cube(x, split + 2.07, z, 1.01, 2.68, 0.2, GLASS);
            s.cube(
                x,
                (split + sill) * 0.5,
                z,
                1.22,
                split - sill - 0.58,
                0.2,
                GLASS,
            );
            s.cube(x, (split + sill) * 0.5, z + 0.09, 1.27, 0.11, 0.12, DARK);
        }
    }
}

// The east end of the northern teaching bar has three files of small
// openings. Its return faces into the notch between the two roof levels.
fn teaching_rear(s: &mut Scene, w: f32, elbow: bool) {
    let x = w * 0.5;
    if elbow {
        for j in 0..4 {
            let z = 7.2 + j as f32 * 2.13;
            for level in 1..6 {
                let y = level as f32 * 3.9 + 1.88;
                s.cube(x + 0.07, y, z, 0.16, 2.37, 1.68, GLASS);
                s.cube(x + 0.18, y, z, 0.13, 2.45, 0.09, REVEAL);
            }
        }
        // The stepped roof has a narrow lower strip, not a second storey.
        s.cube(0., H + 0.35, 12.68, w - 1., 0.65, 3.66, REVEAL);
        s.cube(10.25, H + 1.18, -1.95, 3., 2.32, 4.3, SHELL);
    } else {
        for level in 0..6 {
            let y = 1.96 + level as f32 * 3.9;
            for (z, width) in [(-7.44, 0.94), (-3.24, 1.04), (0.19, 2.06)] {
                s.cube(x + 0.07, y, z, 0.17, 1.95, width, GLASS);
            }
        }
        s.cube(-24.9, H + 0.88, -1.91, 3.1, 1.68, 3.62, SHELL);
        s.cube(17.84, H + 1.07, -6., 4.18, 2.06, 7.4, SHELL);
    }
}

// A return continues the slab across the shared edge. Only the exposed
// part of the courtyard wall carries a parapet and an opening grid.
fn return_span(i: usize, sign: f32) -> f32 {
    match (i, sign > 0.) {
        (17, true) => ACADEMIC[19].size.x,
        (18, false) => ACADEMIC[20].size.x,
        _ => 0.,
    }
}

pub(super) fn build(s: &mut Scene, i: usize, b: Wing) {
    let (w, d) = (b.size.x, b.size.y);
    let workshop = matches!(i, 21 | 22);
    // The wind-tunnel hall is reported at 24 m. Both eastern roofs
    // show nearly equal relief displacement in two different views.
    // Reserve the upper metre for the parapet. See docs/SURVEY.md.
    let h = if workshop { 24. - 1. } else { H };
    s.oriented_wall(b.center, 0., w, d);
    s.cube(0., h * 0.5, 0., w, h, d, SHELL);
    let solids = s.solids.take();
    s.floor(0., 0., w - 0.66, d - 0.64, h + 0.026, 0xaba9a0);
    for sign in [-1., 1.] {
        if !((i == 19 && sign < 0.) || (i == 20 && sign > 0.)) {
            let cut = return_span(i, sign);
            s.cube(
                sign * cut * 0.5,
                h + 0.5,
                sign * (d * 0.5 - 0.12),
                w - cut,
                1.,
                0.24,
                SHELL,
            );
        }
        s.cube(
            sign * (w * 0.5 - 0.12),
            h + 0.5,
            0.,
            0.24,
            1.,
            d - 0.48,
            SHELL,
        );
    }
    if workshop {
        hall(s, i == 21, w, d, h);
    } else {
        if i == 16 {
            teaching_corner(s, w, d);
        } else if i == 32 {
            teaching_gallery(s, w, d);
        }
        if matches!(i, 16..=18 | 32) {
            for side in [0., PI] {
                if side == 0. && matches!(i, 16 | 32) {
                    continue;
                }
                s.yaw = side;
                // Keep the window grids off the two shared return walls.
                let sign = side.cos();
                let clip = return_span(i, sign);
                let prior = s.origin;
                s.origin.x += sign * clip * 0.5;
                ribbon(
                    s,
                    w - clip,
                    ((w - clip) / 5.).round() as i32,
                    d * 0.5 + 0.08,
                );
                s.origin = prior;
            }
            s.yaw = 0.;
        }
        if matches!(i, 16 | 32) {
            teaching_rear(s, w, i == 16);
        }
        if matches!(i, 17..=19) {
            west(s, i, b);
        }
        if i == 18 {
            // South elevation: recessed ground glazing and a deep lintel
            // beneath the light upper screen. Leave the upper slit exposed.
            for y in [9.2, 22.95] {
                s.cube(-13., y, d * 0.5 + 1.08, 54., 0.8, 2.45, SHELL);
            }
            for x in [-39.5, -17., 14.] {
                s.cube(x, 16., d * 0.5 + 1.14, 0.88, 14., 2.26, SHELL);
            }
            for (x, y, width, height) in [(-28., 16., 22., 12.8), (-1.6, 14., 30., 8.8)] {
                s.cube(x, y, d * 0.5 + 1.15, width, height, 0.36, 0xc9cdca);
                for j in 0..(width * 3.) as i32 {
                    s.cube(
                        x - width * 0.5 + 0.19 + j as f32 / 3.,
                        y,
                        d * 0.5 + 1.39,
                        0.127,
                        height,
                        0.11,
                        SHELL,
                    );
                }
            }
        }
        if matches!(i, 17 | 18) {
            s.floor(0., 0., w - 9., d * 0.46, h + 0.06, 0x7d9252);
            for side in [-1., 1.] {
                s.cube(0., h + 2.35, side * (d * 0.5 - 1.), w, 0.42, 0.38, SHELL);
                for j in -5..=5 {
                    s.cube(
                        j as f32 * 7.95,
                        h + 1.23,
                        side * (d * 0.5 - 1.),
                        0.38,
                        2.46,
                        0.38,
                        SHELL,
                    );
                }
                for j in 0..4 {
                    s.cube(
                        side * (w * 0.5 - 0.68 - j as f32 * 2.3),
                        h + 2.35,
                        0.,
                        0.32,
                        0.43,
                        d - 2.,
                        SHELL,
                    );
                }
            }
        }
    }
    s.solids = solids;
}

// Only the strip in front of the blank wall is visible in the exterior
// view. Keep the rest of the walk, including the other hall, unobstructed.
fn west_verge(s: &mut Scene) {
    let hall = ACADEMIC[21];
    let x = hall.center.x - hall.size.x * 0.5;
    let z = hall.center.y + FIRST_LIGHT;
    let lamp = vec3(x - 3.81, 0., z - 4.3);
    let trees = [(z - 7., 4.15, 0x627444), (z - 1.92, 5.05, 0x536c38)];
    let trunk_x = x - 1.38;
    s.wall(lamp.x, lamp.z, 0.15, 0.15);
    s.collider(lamp + Vec3::Y * 2.7, vec3(0.15, 5.4, 0.15));
    for (u, h, _) in trees {
        s.trees.push((pt(trunk_x, u), 1.32));
        s.wall(trunk_x, u, 0.19, 0.19);
        s.collider(vec3(trunk_x, h * 0.38, u), vec3(0.19, h * 0.76, 0.19));
    }
    let solids = s.solids.take();
    s.floor(x - 0.99, z - 5.9, 1.98, 9.7, 0.046, 0x94c876);
    s.cube(x - 1.98, 0.055, z - 5.9, 0.12, 0.11, 9.7, 0xc7c0b1);
    for (u, h, tone) in trees {
        let foot = vec3(trunk_x, 0.04, u);
        let joint = foot + Vec3::Y * 1.04;
        let lean = if u < lamp.z { 1. } else { -1. };
        let fork = foot + vec3(-0.06, h * 0.55, lean * 0.18);
        s.rod(foot, joint, 0.096, 0.084, 0x47746b, 7);
        s.rod(joint, fork, 0.084, 0.061, 0x625445, 7);
        // Leave daylight between the pruned boughs below the leaf clusters.
        for j in 0..5 {
            let axis = dir(j as f32 * 2.4 + lean);
            let elbow = fork + xyz(axis * 0.49, h * (0.08 + j as f32 * 0.024));
            let tip = elbow + xyz(axis * 0.28, h * 0.14);
            s.rod(fork, elbow, 0.043, 0.027, 0x625445, 5);
            s.rod(elbow, tip, 0.027, 0.014, 0x625445, 5);
            s.clipped_crown(tip, vec3(0.52, 0.37, 0.48), tone);
            let twig = elbow + xyz(axis.perp() * (0.43 * lean), h * 0.1);
            s.rod(elbow, twig, 0.023, 0.012, 0x625445, 4);
            s.clipped_crown(twig, vec3(0.38, 0.27, 0.32), 0x72844c);
        }
        s.clipped_crown(foot + Vec3::Y * (h - 0.49), vec3(0.58, 0.46, 0.65), tone);
    }
    let mast = 0xdde1dc;
    s.rod(lamp, lamp + Vec3::Y * 5.4, 0.084, 0.045, mast, 8);
    for (y, side, length) in [(5.32, -1., 1.14), (4.7, 1., 0.68)] {
        let elbow = lamp + vec3(side * length * 0.64, y + 0.27, 0.);
        s.rod(lamp + Vec3::Y * y, elbow, 0.046, 0.036, mast, 6);
        let head = elbow + Vec3::X * side * 0.25;
        s.cube(head.x, head.y, head.z, 0.55, 0.085, 0.18, mast);
        s.cube(head.x, head.y - 0.048, head.z, 0.45, 0.018, 0.12, 0xfff4cb);
    }
    s.solids = solids;
}

pub(super) fn approaches(s: &mut Scene) {
    west_verge(s);
    access::draw(s);
    // Phase II's upper gallery spans the west return, leaving daylight below.
    let west = ACADEMIC[19];
    let south = ACADEMIC[18];
    let start = west.center.y + west.size.y * 0.5;
    let end = south.center.y - south.size.y * 0.5;
    let z = (start + end) * 0.5;
    let w = west.size.x;
    s.cube(west.center.x, 13.82, z, w - 0.8, 17.7, end - start, GLASS);
    for j in 0..=5 {
        s.cube(
            west.center.x,
            5. + 3.56 * j as f32,
            z,
            w - 0.36,
            0.38,
            end - start,
            SHELL,
        );
    }
    for id in [zhiyuan::LABS[0], zhiyuan::CIVIL_SOUTH] {
        let p = PLACES[id];
        let front = p.frontage();
        s.origin = xyz(front, 0.);
        s.yaw = p.angle;
        s.floor(0., 3.6, 12., 7.2, 0.032, 0xd5d7cc);
        let w = if id == zhiyuan::LABS[0] { 10. } else { 7.2 };
        s.cube(0., 2.06, 0.34, w, 4.12, 0.22, GLASS);
        for j in -2..=2 {
            s.cube(w * j as f32 * 0.25, 2.06, 0.48, 0.095, 4.12, 0.16, REVEAL);
        }
        s.cube(0., 4.14, 0.73, w + 0.63, 0.19, 1.66, SHELL);
        s.yaw = 0.;
        s.origin = Vec3::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn west_elevations_leave_a_blind_return_and_clear_ground() {
        for i in [21, 22] {
            let mut scene = Scene::default();
            build(&mut scene, i, ACADEMIC[i]);
            let has = |z: f32, y: f32| {
                scene.parts.iter().flat_map(|m| &m.vertices).any(|v| {
                    let p = v.position;
                    p.x < -20.6 && (p.z - z).abs() < 1. && (p.y - y).abs() < 0.55
                })
            };
            let (blank, lights): (f32, &[f32]) = if i == 21 {
                (-40., &[-27.86, -25.57])
            } else {
                (-24., &[-20.37, -2.25, 15.87])
            };
            assert!(!has(blank, 9.));
            for &z in lights {
                assert!(has(z, 6.) && has(z, 16.3), "hall {i}, z={z}");
            }
        }
    }

    #[test]
    fn long_hall_verge_has_solid_stems_but_no_steps_across_the_walk() {
        let scene = world();
        for p in [pt(193.77, 138.14), pt(193.77, 143.22), pt(191.34, 140.84)] {
            assert!(!clear(&scene.walls, p, 0.08));
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|v| v.overlaps(p, 0.08, 0.25, 0.95))
            );
        }
        for x in [188., 192.2] {
            assert!(clear_segment(&scene.walls, pt(x, 128.), pt(x, 155.), 0.58));
        }
        assert!(clear_segment(
            &scene.walls,
            pt(188., 145.5),
            pt(194.5, 145.5),
            0.5
        ));
    }

    #[test]
    fn courtyard_returns_join_the_right_bar_without_sealing_the_yard() {
        let scene = world();
        for (bar, end, sign) in [(17, 19, 1.), (18, 20, -1.)] {
            let (a, b) = (ACADEMIC[bar], ACADEMIC[end]);
            assert_eq!(
                a.center.y + sign * a.size.y * 0.5,
                b.center.y - sign * b.size.y * 0.5
            );
            assert_eq!(
                a.center.x - sign * a.size.x * 0.5,
                b.center.x - sign * b.size.x * 0.5
            );
            assert_eq!(return_span(bar, sign), b.size.x);
            assert_eq!(return_span(bar, -sign), 0.);
            assert!(!clear(&scene.walls, b.center, 0.1));
        }
        for z in [187., 188.5, 190.] {
            assert!(clear_segment(&scene.walls, pt(125., z), pt(189., z), 1.));
        }
        for x in [108., 110., 112.] {
            assert!(clear_segment(&scene.walls, pt(x, 199.), pt(x, 201.5), 1.));
        }
    }

    #[test]
    fn east_hall_roofs_include_the_parapet_in_the_height() {
        for i in [21, 22] {
            let mut scene = Scene::default();
            build(&mut scene, i, ACADEMIC[i]);
            let top = scene
                .parts
                .iter()
                .flat_map(|m| &m.vertices)
                .map(|v| v.position.y)
                .fold(0., f32::max);
            assert!((top - 24.).abs() < 0.01, "wing {i}: {top}");
        }
    }

    #[test]
    fn loading_bays_align_with_map_targets_and_stay_clear_of_the_road() {
        let s = world();
        for (id, facade, edge) in [
            (zhiyuan::LABS[1], pt(236.85, 156.35), pt(254., 156.35)),
            (zhiyuan::LABS[2], pt(224., 290.3), pt(224., 298.)),
        ] {
            let p = PLACES[id];
            assert!(p.frontage().distance(facade) < 0.01);
            let reach = if id == zhiyuan::LABS[2] { 3.4 } else { 6. };
            assert!(p.approach().distance(facade + p.along().perp() * reach) < 0.01);
            assert!(!campus::on_road(&s, p.approach()));
            assert!(clear_segment(&s.walls, edge, p.approach(), 1.));
            for i in 0..=32 {
                let q = edge.lerp(p.approach(), i as f32 / 32.);
                assert!(
                    !s.contact_candidates(q)
                        .any(|v| v.overlaps(q, 0.46, 0.18, 1.85)),
                    "{q:?}"
                );
            }
        }
    }

    #[test]
    fn first_phase_alley_and_second_phase_court_are_distinct() {
        let s = world();
        for p in [pt(110., 151.), pt(142., 193.), pt(110., 201.)] {
            assert!(clear(&s.walls, p, 1.2), "{p:?}");
            assert!(
                !s.contact_candidates(p)
                    .any(|v| v.overlaps(p, 0.4, 0.12, 1.85)),
                "{p:?}"
            );
        }
        let under = pt(110., 201.);
        assert!(
            s.contact_candidates(under)
                .any(|v| v.overlaps(under, 0.4, 5.1, 6.))
        );
        for id in zhiyuan::LABS.into_iter().chain([zhiyuan::CIVIL_SOUTH]) {
            let p = PLACES[id];
            assert!(!clear(&s.walls, p.center, 0.15));
            assert!(clear(&s.walls, p.approach(), 1.2));
        }
    }
}
