//! Physics and Mechanics. East-facing paired photograph, street references
//! and the two elevated crossings are documented in docs/SCIENCE.md.
use super::*;

const TILE: u32 = 0xebe9df;
const FRAME: u32 = 0x364b51;
const STEEL: u32 = 0x709092;
const STOREY: f32 = 3.9;
const H: f32 = STOREY * 5.;

// Flush window bars and railing infill share the wall's collision volume.
// Draw only the visible plane instead of creating a collider per thin bar.
fn strip(s: &mut Scene, center: Vec3, span: Vec3, h: f32, tone: u32) {
    let u = span * 0.5;
    let v = Vec3::Y * (h * 0.5);
    s.face(
        [
            center - u - v,
            center + u - v,
            center + u + v,
            center - u + v,
        ],
        c(tone),
    );
}

fn rail(s: &mut Scene, base: Vec3, span: Vec3, panels: usize, col: u32) {
    for j in 0..6 {
        strip(
            s,
            base + Vec3::Y * (0.19 + j as f32 * 0.165),
            span,
            if j == 5 { 0.074 } else { 0.042 },
            col,
        );
    }
    let post = span.normalize() * 0.058;
    for j in 0..=panels {
        strip(
            s,
            base + Vec3::Y * 0.54 + span * (j as f32 / panels as f32 - 0.5),
            post,
            1.02,
            col,
        );
    }
}

fn gallery(s: &mut Scene, x0: f32, x1: f32, z: f32, k: f32, bays: usize, shutter: bool) {
    let w = x1 - x0;
    let mid = (x0 + x1) * 0.5;
    let pitch = w / bays as f32;
    let behind = z - k * 1.32;
    s.cube(mid, H * 0.5, behind, w, H - 0.36, 0.16, GLASS_DARK);
    for j in 0..=bays {
        let x = x0 + pitch * j as f32;
        s.cube(x, H * 0.5, z - k * 0.72, 0.39, H, 1.54, TILE);
        if j == bays {
            break;
        }
        let m = x + pitch * 0.5;
        // The upper floors open up into wider spans above the close-set posts.
        let bottom = if shutter && j == 1 { STOREY } else { 0. };
        let top = STOREY * 3.;
        s.cube(
            m,
            (top + bottom) * 0.5,
            z - k * 0.72,
            0.32,
            top - bottom,
            1.52,
            TILE,
        );
        for dx in [-0.25, 0., 0.25] {
            strip(
                s,
                vec3(m + dx * pitch, H * 0.5, behind + k * 0.098),
                Vec3::X * 0.09,
                H,
                STEEL,
            );
        }
        if bottom > 0. {
            s.cube(m, 1.8, z - k * 0.56, pitch - 0.34, 3.6, 0.15, 0xb2a580);
            for t in 1..26 {
                strip(
                    s,
                    vec3(m, t as f32 * 0.135, z - k * 0.47),
                    Vec3::X * (pitch - 0.36),
                    0.027,
                    0x817860,
                );
            }
        }
    }
    for f in 0..5 {
        let y = f as f32 * STOREY;
        s.cube(mid, y + 0.22, z - k * 0.71, w, 0.47, 1.53, TILE);
        strip(
            s,
            vec3(mid, y + 2.75, behind + k * 0.105),
            Vec3::X * w,
            0.11,
            STEEL,
        );
        if f != 0 {
            rail(
                s,
                vec3(mid, y + 0.44, z - k * 0.11),
                Vec3::X * w,
                bays * 4,
                STEEL,
            );
        }
    }
}

// On BOTH buildings the vertical name is on the south blade. The stair
// divides the open landings from two narrow, continuous window ribbons.
fn end_wall(s: &mut Scene, i: usize) {
    let (_, _, x, z0, z1) = TEACHING[4 * i + 2];
    let (_, _, _, north, south) = TEACHING[4 * i + 3];
    let blind = z1 - 3.55;
    s.cube(
        x - 1.6,
        H * 0.5,
        (z0 + 1.44 + south) * 0.5,
        3.24,
        H,
        south - z0 - 1.44,
        TILE,
    );
    for z in [z0 + 1.74, z0 + 5.42] {
        s.cube(x + 0.065, 9.71, z, 0.12, 18.96, 1.59, FRAME);
        s.cube(x + 0.135, 9.71, z, 0.05, 18.77, 1.37, GLASS);
        for j in 1..20 {
            let p = vec3(x + 0.178, 0.32 + j as f32 * 0.94, z);
            strip(
                s,
                p,
                Vec3::Z * 1.43,
                if j % 4 == 0 { 0.19 } else { 0.083 },
                FRAME,
            );
            if j % 4 == 2 {
                strip(s, p + Vec3::Y * 0.47, Vec3::Z * 0.074, 0.94, FRAME);
            }
        }
    }
    for j in 0..5 {
        let y = 2.02 + j as f32 * STOREY;
        let z = north - 1.97;
        s.cube(x + 0.056, y, z, 0.14, 1.11, 1.34, FRAME);
        for k in [-1., 1.] {
            s.cube(x + 0.139, y, z + k * 0.31, 0.056, 0.94, 0.54, GLASS_DARK);
        }
    }
    // The blade stands clear of the shadowed return behind the landings.
    let name_z = (z1 + blind) * 0.5;
    s.cube(x + 0.18, H * 0.5, name_z, 1.18, H + 0.03, z1 - blind, TILE);
    s.wall(x + 0.18, name_z, 1.18, z1 - blind);
    s.origin = vec3(x + 0.77, 0., name_z);
    s.yaw = -std::f32::consts::FRAC_PI_2;
    let glyphs = [["物", "理", "楼"], ["力", "学", "楼"]][i];
    for (j, ch) in glyphs.into_iter().enumerate() {
        s.lettering(
            ch,
            vec3(0., 10.38 - j as f32 * 2.08, 0.068),
            1.84,
            1.98,
            0x342c29,
        );
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    let mid = (blind + south) * 0.5;
    s.cube(x - 3.84, 9.68, mid, 0.18, 19.12, blind - south, 0x9e9687);
    for j in 0..5 {
        let y = j as f32 * STOREY;
        s.cube(
            x - 3.68,
            y + 1.72,
            south + 1.56,
            0.21,
            3.22,
            3.03,
            GLASS_DARK,
        );
        if j == 0 {
            continue;
        }
        let end = x + match j {
            2 => 1.2,
            1 | 3 => -1.04,
            _ => 0.21,
        };
        let left = if j == 2 { blind + 0.27 } else { blind };
        let span = left - south;
        let deep = end - x + 4.;
        s.cube(
            end - deep * 0.5,
            y,
            south + span * 0.5,
            deep,
            0.41,
            span,
            TILE,
        );
        s.cube(
            end - 0.16,
            y - 0.24,
            south + span * 0.5,
            0.35,
            0.14,
            span,
            0xbbb2a2,
        );
        rail(
            s,
            vec3(end - 0.05, y + 0.2, south + span * 0.5),
            Vec3::Z * span,
            5,
            FRAME,
        );
        rail(
            s,
            vec3(end - deep * 0.5, y + 0.2, left - 0.05),
            Vec3::X * deep,
            3,
            FRAME,
        );
    }
    s.cube(
        x + 0.24,
        H + 0.35,
        (z1 + south) * 0.5,
        1.12,
        0.78,
        z1 - south,
        TILE,
    );
    for j in 0..5 {
        s.cube(
            x - 1.94,
            H - 0.14,
            south + 0.6 + j as f32 * 1.2,
            3.59,
            0.36,
            0.17,
            0xc7c0b1,
        );
    }
    // Long roof light with pale transverse members, not a row of turbines.
    let rz = z0 + 6.8;
    s.cube(185., H + 0.86, rz, 22., 0.22, 7.2, GLASS_DARK);
    for k in [-1., 1.] {
        s.cube(185., H + 1.16, rz + k * 3.55, 22.4, 0.98, 0.42, TILE);
        s.cube(185. + k * 11., H + 1.16, rz, 0.45, 0.98, 6.96, TILE);
    }
    for j in 1..5 {
        s.cube(174. + 4.4 * j as f32, H + 1.08, rz, 0.21, 0.29, 6.91, TILE);
    }
}

pub(super) fn wing(s: &mut Scene, i: usize, k: usize) {
    let (_, x0, x1, z0, z1) = TEACHING[i * 4 + k];
    let east = k == 2;
    let back = if east { 4. } else { 0. };
    let bays = if east { 5 } else { 8 };
    wing_shell_inset(
        s,
        pt((x0 + x1) * 0.5, (z0 + z1) * 0.5),
        pt(x1 - x0, z1 - z0),
        H,
        TILE,
        [0., back, 1.44, 1.44],
    );
    gallery(s, x0 + 0.24, x1 - 0.24, z0, -1., bays, i == 1 && east);
    gallery(s, x0 + 0.24, x1 - back - 0.24, z1, 1., bays, false);
    if east {
        end_wall(s, i);
    } else {
        let d = z1 - z0;
        let z = (z0 + z1) * 0.5;
        s.cube(x0 - 0.06, H * 0.5, z, 0.17, H - 0.5, d - 1.6, GLASS_DARK);
        for f in 1..=5 {
            s.cube(x0 - 0.25, f as f32 * STOREY, z, 0.68, 0.4, d - 0.4, TILE);
        }
        for j in -3..=3 {
            s.cube(
                x0 - 0.17,
                H * 0.5,
                z + j as f32 * (d - 1.6) / 6.,
                0.29,
                H,
                0.21,
                TILE,
            );
        }
    }
}

pub(super) fn stair(s: &mut Scene, i: usize) {
    let (_, x0, x1, z0, z1) = TEACHING[i * 4 + 3];
    let z = (z0 + z1) * 0.5;
    let h = H + 3.94;
    s.wall((x0 + x1) * 0.5, z, x1 - x0, z1 - z0);
    s.cube((x0 + x1) * 0.5, h * 0.5, z, x1 - x0, h, z1 - z0, TILE);
    s.cube(x0 - 1.7, (h + H) * 0.5, z, 3.5, h - H, z1 - z0, TILE);
    s.cube(x1 - 3.18, h + 0.04, z, 6.62, 0.23, 5.72, TILE);
    s.cube(x1 + 0.06, h * 0.5, z, 0.16, h - 0.35, 4.27, FRAME);
    s.cube(x1 + 0.14, h * 0.5, z, 0.07, h - 0.58, 4.07, GLASS_TEAL);
    for side in [-1., 1.] {
        strip(
            s,
            vec3(x1 + 0.19, h * 0.5, z + side * 0.675),
            Vec3::Z * 0.108,
            h - 0.53,
            FRAME,
        );
        s.cube(x1 + 0.14, h * 0.5, z + side * 2.44, 0.4, h, 0.63, TILE);
        s.cube(
            x0 - 2.19,
            H + 1.84,
            z + side * 2.76,
            1.61,
            2.22,
            0.075,
            GLASS_DARK,
        );
    }
    for j in 1..24 {
        let y = j as f32 * STOREY / 4.;
        if j % 4 == 0 {
            s.cube(x1 + 0.2, y, z, 0.18, 0.195, 4.27, 0xbab9ad);
        } else {
            strip(s, vec3(x1 + 0.198, y, z), Vec3::Z * 4.12, 0.102, FRAME);
        }
    }
}

pub(super) fn bridges(s: &mut Scene) {
    // Both decks clear the east-west lanes. The link to Maths has three
    // glazed bays; the one between the labs has an open balustrade.
    for (x, a, b, glazed) in [
        (167.8, TEACHING[5].4, TEACHING[1].3, false),
        (173.25, TEACHING[8].4, TEACHING[6].3, true),
    ] {
        let z = (a + b) * 0.5;
        let d = b - a;
        s.cube(x, 4.47, z, 6.18, 0.73, d, TILE);
        s.cube(x, 8.13, z, 6.32, 0.66, d, TILE);
        s.floor(x, z, 5.82, d - 0.3, 8.47, ROOF);
        for k in [-1., 1.] {
            let sx = x + k * 2.78;
            let bays = if glazed { 3 } else { 5 };
            let span = (d - 0.64) / bays as f32;
            for j in 0..=bays {
                let q = a + 0.32 + j as f32 * span;
                s.cube(sx, 6.29, q, 0.53, 3.18, 0.62, TILE);
                if j == bays {
                    continue;
                }
                let m = q + span * 0.5;
                if glazed {
                    s.cube(sx - k * 0.29, 6.29, m, 0.18, 3.04, span, GLASS_DARK);
                    for t in 1..6 {
                        strip(
                            s,
                            vec3(sx - k * 0.17, 6.27, q + span * t as f32 / 6.),
                            Vec3::Z * 0.117,
                            2.98,
                            STEEL,
                        );
                    }
                    for y in [5.56, 7.01] {
                        strip(s, vec3(sx - k * 0.16, y, m), Vec3::Z * span, 0.122, STEEL);
                    }
                } else {
                    rail(s, vec3(sx, 4.8, m), Vec3::Z * span, 5, FRAME);
                }
            }
            for q in [a + 1.24, b - 1.24] {
                s.cube(sx, 2.08, q, 0.98, 4.16, 1.14, TILE);
                s.wall(sx, q, 0.98, 1.14);
                s.cube(sx, 0.21, q, 1.06, 0.42, 1.23, PLINTH);
            }
        }
    }
    // Planted edges of the service lanes. Leave the shutter and entrances open.
    for (a, b, z) in [
        (177., 197., -0.86),
        (176., 199., 17.76),
        (183., 200., -30.1),
        (119., 163., -30.1),
    ] {
        hedge_box(s, (a + b) * 0.5, z, b - a, 1.26, 0.76);
    }
    for x in [180., 188., 196.] {
        for z in [0.54, 16.34] {
            s.tree(x, z, 4);
        }
    }
}

pub(super) fn shelters(s: &mut Scene) {
    // Fenced island: one steel stem, a bracketed head and a divided panel roof.
    let p = pt(225.6, -13.5);
    s.origin = xyz(p, 0.);
    s.yaw = -0.44;
    s.wall(p.x, p.y, 0.76, 0.76);
    s.cube(0., 1.94, 0., 0.59, 3.88, 0.59, 0x737774);
    s.cube(0., 0.42, 0., 0.83, 0.84, 0.83, PLINTH);
    for y in [2.78, 3.23, 3.64] {
        s.cube(0., y, 0., 0.78, 0.13, 0.78, FRAME);
    }
    for k in [-1., 1.] {
        s.rod(
            vec3(0., 2.95, 0.),
            vec3(k * 2.96, 3.8, 0.),
            0.126,
            0.11,
            FRAME,
            6,
        );
        s.rod(
            vec3(0., 3.11, 0.),
            vec3(0., 3.8, k * 3.76),
            0.12,
            0.11,
            FRAME,
            6,
        );
    }
    for i in -2..=2 {
        s.cube(i as f32 * 2.33, 3.82, 0., 0.12, 0.22, 10.84, FRAME);
    }
    for j in -3..=3 {
        s.cube(0., 3.98, j as f32 * 1.8, 9.52, 0.18, 0.13, FRAME);
    }
    for i in -2..=2 {
        for j in 0..6 {
            let x = i as f32 * 1.9;
            let z = (j as f32 - 2.5) * 1.8;
            s.cube(x, 4.14, z, 1.88, 0.18, 1.78, 0xbac1bf);
            s.floor(x, z, 1.81, 1.69, 4.24, 0x374556);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    // The separate pale canopy is on the far side of the Physics service lane.
    for j in 0..=6 {
        let x = 135. + j as f32 * 4.8;
        s.wall(x, 60.7, 0.18, 0.18);
        s.cube(x, 1.27, 60.7, 0.17, 2.54, 0.17, 0x8c908c);
        s.rod(
            vec3(x, 1.74, 60.7),
            vec3(x, 2.53, 57.95),
            0.075,
            0.059,
            0x868a86,
            5,
        );
        s.cube(x, 2.54, 58.64, 0.12, 0.14, 5.12, 0x939997);
    }
    for j in 0..12 {
        let x = 136.2 + j as f32 * 2.4;
        s.cube(x, 2.69, 58.64, 2.4, 0.16, 5.18, TILE);
        s.cube(x - 1.16, 2.78, 58.64, 0.08, 0.053, 5.17, 0xc7c0b1);
    }
}
