//! Buildings on either side of the library. See docs/SURVEY.md for registration.
use super::*;

const WHITE_WALL: u32 = 0xedeae1;
const CREAM_OCHRE: u32 = 0xe3d1a8;
const SANDSTONE: u32 = 0xd9c3aa;
const PLINTH: u32 = 0x8f8a82;
const ROOF: u32 = 0x7b756c;
const GLASS: u32 = 0x36637a;
const GLASS_DARK: u32 = 0x244860;
const GLASS_TEAL: u32 = 0x45748a;
const STONE: u32 = 0xe9deca;
const STONE_DARK: u32 = 0x9c978e;
const GRASS: u32 = 0x94c876;
const HEDGE: u32 = 0x4b652f;

/// Wing masonry shell whose `s.wall` covers `(w, d)` while recessing specified
/// faces by `inset = [west (-X), east (+X), north (-Z), south (+Z)]`.
fn wing_shell_inset(
    s: &mut Scene,
    center: Vec2,
    size: Vec2,
    h: f32,
    wall_col: u32,
    inset: [f32; 4],
) {
    let (cx, cz) = (center.x, center.y);
    let (w, d) = (size.x, size.y);
    s.wall(cx, cz, w, d);

    let x0 = cx - w * 0.5 + inset[0];
    let x1 = cx + w * 0.5 - inset[1];
    let z0 = cz - d * 0.5 + inset[2];
    let z1 = cz + d * 0.5 - inset[3];
    let mc_x = (x0 + x1) * 0.5;
    let mc_z = (z0 + z1) * 0.5;
    let mw = (x1 - x0).max(1.);
    let md = (z1 - z0).max(1.);

    s.cube(mc_x, h * 0.5, mc_z, mw, h, md, wall_col);
    s.cube(mc_x, 0.42, mc_z, mw + 0.12, 0.84, md + 0.12, PLINTH);
    s.cube(cx, h + 0.38, cz, w + 0.36, 0.76, d + 0.36, WHITE_WALL);
    s.floor(cx, cz, (w - 0.7).max(1.), (d - 0.7).max(1.), h + 0.77, ROOF);
}

/// 5-story architectural facade along `Z = z_face` (`normal_z = +1` south, `-1` north)
/// assuming the wing's masonry core stops `0.75m` behind `z_face`.
#[allow(clippy::too_many_arguments)]
fn wing_facade_z(
    s: &mut Scene,
    x0: f32,
    x1: f32,
    z_face: f32,
    normal_z: f32,
    levels: i32,
    floor_h: f32,
    bays: i32,
    progressive_slits: bool,
    glass_col: u32,
) {
    let w = x1 - x0;
    let cx = (x0 + x1) * 0.5;
    let h = levels as f32 * floor_h;
    let bay_w = w / bays as f32;

    s.cube(
        cx,
        h * 0.5,
        z_face - normal_z * 0.58,
        w - 0.2,
        h - 0.25,
        0.24,
        glass_col,
    );
    s.cube(cx, 0.35, z_face - normal_z * 0.34, w, 0.7, 0.74, PLINTH);

    for f in 1..=levels {
        let y = if f == levels {
            h - 0.25
        } else {
            f as f32 * floor_h
        };
        let apron = if f == levels { 0.52 } else { 0.72 };
        let depth = if f == 3 || f == levels { 0.94 } else { 0.82 };
        s.cube(
            cx,
            y,
            z_face - normal_z * (0.30 + (0.88 - depth) * 0.2),
            w,
            apron,
            depth,
            WHITE_WALL,
        );
    }
    for b in 0..=bays {
        let px = x0 + b as f32 * bay_w;
        s.cube(
            px,
            h * 0.5,
            z_face - normal_z * 0.28,
            0.62,
            h,
            0.88,
            WHITE_WALL,
        );
        if b < bays {
            let bcx = px + bay_w * 0.5;
            if progressive_slits {
                // 1F dense vertical slits, 2F-3F paired vertical mullions, 4F-5F open ribbon bays.
                for k in 1..=2 {
                    let mx = px + bay_w * k as f32 / 3.;
                    s.cube(
                        mx,
                        floor_h * 0.5,
                        z_face - normal_z * 0.35,
                        0.32,
                        floor_h - 0.2,
                        0.62,
                        WHITE_WALL,
                    );
                }
                for f in 1..=2 {
                    s.cube(
                        bcx,
                        (f as f32 + 0.5) * floor_h,
                        z_face - normal_z * 0.35,
                        0.34,
                        floor_h - 0.45,
                        0.6,
                        WHITE_WALL,
                    );
                }
                for f in 3..levels {
                    s.cube(
                        bcx,
                        (f as f32 + 0.5) * floor_h,
                        z_face - normal_z * 0.44,
                        0.16,
                        floor_h - 0.5,
                        0.22,
                        0x3b4449,
                    );
                }
            } else {
                s.cube(
                    bcx,
                    h * 0.5,
                    z_face - normal_z * 0.35,
                    0.32,
                    h - 0.35,
                    0.6,
                    WHITE_WALL,
                );
            }
        }
    }
}

/// Full-height crisp white portal frame projecting along X at `x` spanning `z_span = (z0, z1)`.
fn end_portal_frame(
    s: &mut Scene,
    x: f32,
    z_span: Vec2,
    h: f32,
    thickness: f32,
    levels: i32,
    floor_h: f32,
) {
    let (z0, z1) = (z_span.x, z_span.y);
    let d = z1 - z0;
    let cz = (z0 + z1) * 0.5;
    s.wall(x, cz, thickness, d);
    s.cube(x, h * 0.5, z1 - 0.9, thickness, h, 1.8, WHITE_WALL);
    s.cube(x, h * 0.5, z0 + 0.9, thickness, h, 1.8, WHITE_WALL);
    s.cube(x, h + 0.38, cz, thickness + 0.2, 0.76, d + 0.2, WHITE_WALL);
    s.cube(x, 0.42, cz, thickness + 0.14, 0.84, d + 0.14, PLINTH);
    for f in 1..levels {
        s.cube(
            x,
            f as f32 * floor_h,
            cz,
            thickness * 0.85,
            0.48,
            d - 1.6,
            WHITE_WALL,
        );
    }
}

/// Helper: solid 3D clipped hedge segment.
fn hedge_box(s: &mut Scene, cx: f32, cz: f32, w: f32, d: f32, h: f32) {
    s.floor(cx, cz, w, d, h, HEDGE);
    let ax = vec3(w * 0.5, 0., 0.);
    let az = vec3(0., 0., d * 0.5);
    let up = vec3(0., h, 0.);
    for k in [-1., 1.] {
        let pz = vec3(cx, 0., cz + k * d * 0.5);
        s.quad(
            [pz - ax, pz + ax, pz + ax + up, pz - ax + up],
            shade(HEDGE, if k > 0. { 1. } else { 0.84 }),
            13.,
        );
        let px = vec3(cx + k * w * 0.5, 0., cz);
        s.quad(
            [px - az, px + az, px + az + up, px - az + up],
            shade(HEDGE, if k > 0. { 0.92 } else { 0.8 }),
            13.,
        );
    }
}

/// 管理学院 (School of Management, West of Nanhu Library):
/// Symmetrical 5-story U-courtyard complex with far-east & far-west white portal frames,
/// central recessed curved glass atrium + 6th-story punch-window crown, cantilevered
/// 2-story pilotis entrance pavilion, and warm sandstone east stair tower.
pub fn management_school(s: &mut Scene) {
    let h = 19.5;
    let fh = 3.9;

    // 1. Two symmetrical 5-story south wings flanking the recessed central atrium.
    wing_shell_inset(
        s,
        pt(-205.75, 45.),
        pt(39.5, 14.),
        h,
        WHITE_WALL,
        [0., 0., 0., 0.75],
    );
    wing_shell_inset(
        s,
        pt(-138.25, 45.),
        pt(39.5, 14.),
        h,
        WHITE_WALL,
        [0., 0., 0., 0.75],
    );
    wing_facade_z(s, -225.5, -186.0, 52.0, 1., 5, fh, 7, true, GLASS_TEAL);
    wing_facade_z(s, -158.0, -118.5, 52.0, 1., 5, fh, 7, true, GLASS_TEAL);

    // Bold far-west & far-east full-height projecting portal frames (Z = 50.0..56.2).
    end_portal_frame(s, -226.2, pt(50.0, 56.2), h, 1.5, 5, fh);
    end_portal_frame(s, -117.8, pt(50.0, 56.2), h, 1.5, 5, fh);
    for (x, z0) in [(-225.5, 52.0), (-118.5, 52.0)] {
        let dir_x = if x < -170. { 1. } else { -1. };
        s.cube(
            x + dir_x * 1.4,
            h + 0.38,
            z0 + 2.1,
            4.2,
            0.76,
            4.2,
            WHITE_WALL,
        );
    }

    // Ochre stair tower seen from the southwest. The north return is obscured.
    s.cube(-225.77, 10., 45.43, 0.46, 20., 9.11, 0xce995c);
    s.cube(-225.96, 10., 41.47, 0.35, 19.8, 1.13, GLASS_DARK);
    for j in 1..=10 {
        s.cube(
            -226.055,
            j as f32 * 1.95,
            45.43,
            0.12,
            0.059,
            9.12,
            0xe1be8b,
        );
    }
    for z in [42.2, 44.1, 46., 47.9, 49.8] {
        s.cube(-226.066, 10., z, 0.13, 19.98, 0.048, 0xe1be8b);
    }
    // 2. North rear wing + side connectors + central courtyard.
    wing_shell_inset(
        s,
        pt(-172.0, 16.0),
        pt(107., 12.),
        h,
        WHITE_WALL,
        [0., 0., 0.75, 0.],
    );
    wing_facade_z(s, -224.0, -120.0, 10.0, -1., 5, fh, 12, false, GLASS);
    wing_shell_inset(
        s,
        pt(-219.5, 30.),
        pt(12., 16.),
        h,
        WHITE_WALL,
        [0.75, 0., 0., 0.],
    );
    wing_shell_inset(s, pt(-172.0, 34.), pt(20., 24.), h, WHITE_WALL, [0.; 4]);
    // Recessed windows on West side face (X = -225.5) and interior U-courtyard faces.
    s.cube(-225.3, h * 0.5, 30., 0.3, h - 0.5, 13.5, GLASS);
    for f in 1..5 {
        s.cube(-225.18, f as f32 * fh, 30., 0.7, 0.44, 15.8, WHITE_WALL);
    }
    for cx in [-197.5, -146.5] {
        // Interior courtyard facades (north wall Z=22, south wall Z=38, inner cheek walls).
        s.cube(cx, h * 0.5, 22.08, 29., h - 0.8, 0.22, GLASS);
        s.cube(cx, h * 0.5, 37.92, 29., h - 0.8, 0.22, GLASS);
        for f in 1..5 {
            s.cube(cx, f as f32 * fh, 22.14, 30., 0.4, 0.36, WHITE_WALL);
            s.cube(cx, f as f32 * fh, 37.86, 30., 0.4, 0.36, WHITE_WALL);
        }
    }
    // Interior east side of management courtyard (facing -X along X = -123) + central connector sides.
    for x in [-213.42, -182.08, -161.92, -123.08] {
        s.cube(x, h * 0.5, 30., 0.18, h - 0.8, 15., GLASS);
        for f in 1..5 {
            s.cube(x, f as f32 * fh, 30., 0.34, 0.4, 15.6, WHITE_WALL);
        }
    }
    // Circular/octagonal glazed roof lightwell over the central wing.
    s.oval(-172.0, h + 0.85, 34., 6.2, 6.2, WHITE_WALL);
    s.oval(-172.0, h + 1.05, 34., 5.2, 5.2, GLASS_TEAL);

    // 3. Central recessed curved glass atrium + 6-story crown with 5 punch windows (X = -186..-158).
    s.wall(-172.0, 44.0, 28.0, 8.0);
    s.cube(-172.0, 11.4, 42.8, 28., 22.8, 5.6, WHITE_WALL);
    for k in [-1., 1.] {
        s.cube(-172. + k * 13.0, 11.5, 47.4, 2.0, 23.0, 4.2, WHITE_WALL);
        s.cube(-172. + k * 11.1, 11.5, 47.8, 1.4, 23.0, 2.4, GLASS_TEAL);
    }
    s.cube(-172.0, 21.3, 47.6, 26., 3.4, 3.8, WHITE_WALL);
    s.cube(-172.0, 23.15, 47.6, 28.4, 0.55, 4.2, WHITE_WALL);
    s.floor(-172.0, 47.6, 27.2, 3.4, 23.43, ROOF);
    // The south elevation has six glazed lights above the curved curtain wall.
    for i in 0..6 {
        s.cube(
            -172. + (i as f32 - 2.5) * 4.22,
            21.50,
            49.51,
            3.78,
            2.34,
            0.12,
            GLASS,
        );
    }
    for (x, z, w, d) in [
        (-202., 16., 29., 11.),
        (-200., 45., 28., 13.),
        (-126., 45., 11.5, 13.),
    ] {
        s.floor(x, z, w, d, 20.33, GLASS_DARK);
        let n = (w / 0.68) as i32;
        for j in 0..=n {
            s.cube(
                x + w * (j as f32 / n as f32 - 0.5),
                20.68,
                z,
                0.24,
                0.68,
                d,
                WHITE_WALL,
            );
        }
        for k in [-1., 1.] {
            s.cube(x, 20.67, z + k * d * 0.5, w + 0.35, 0.75, 0.35, WHITE_WALL);
        }
    }
    // Recessed cylindrical faceted glass atrium bay curving outward to Z = 49.5.
    s.cube(-172.0, 9.8, 45.8, 21.5, 19.6, 0.4, GLASS_DARK);
    for seg in -2..=2 {
        let a = seg as f32 * 0.28;
        let ax = -172.0 + a.sin() * 9.8;
        let az = 45.5 + a.cos() * 3.8;
        s.origin = vec3(ax, 0., az);
        s.yaw = a;
        s.cube(0., 9.8, 0., 3.4, 19.2, 0.55, 0x58849a);
        for local in [-1.48, 0., 1.48] {
            s.cube(local, 14.26, 0.31, 0.054, 10.56, 0.12, 0x2d5169);
        }
        for row in 0..9 {
            s.cube(
                0.,
                9.45 + row as f32 * 1.21,
                0.31,
                3.42,
                0.048,
                0.08,
                0x2b5570,
            );
        }
        for f in 1..=4 {
            s.cube(0., f as f32 * fh, 0.26, 3.48, 0.12, 0.21, GLASS_DARK);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;

    // 4. Projecting 2-story cantilevered entrance pavilion (Z = 48.0..60.0).
    s.wall(-172.0, 52.0, 22., 6.5);
    s.cube(-172.0, 2.1, 52.0, 21.6, 4.2, 6.2, GLASS_DARK);
    for px in [-180.5, -177.5, -166.5, -163.5] {
        s.wall(px, 58.6, 0.8, 0.8);
        s.cube(px, 2.1, 58.6, 0.78, 4.2, 0.78, WHITE_WALL);
    }
    s.cube(-172.0, 6.2, 54.0, 23.6, 3.9, 11.4, GLASS_TEAL);
    s.cube(-172.0, 4.35, 54.0, 24.4, 0.42, 12.2, WHITE_WALL);
    s.cube(-172.0, 8.65, 54.0, 24.6, 1.1, 12.4, WHITE_WALL);
    s.floor(-172.0, 54.0, 23.8, 11.6, 9.21, ROOF);
    s.oval(-172.0, 9.26, 49.0, 7.2, 3.0, GLASS_TEAL);

    campus::features::management(s);

    // 5. Warm sandstone east elevator/stair tower + recessed floor balconies on east face (X = -117..-113).
    s.wall(-118.2, 22.0, 9.5, 20.0);
    s.cube(-118.2, 10.7, 22.0, 9.5, 21.4, 20.0, SANDSTONE);
    s.cube(-118.2, 21.65, 22.0, 9.7, 0.5, 20.2, WHITE_WALL);
    s.floor(-118.2, 22.0, 8.9, 19.4, 21.91, ROOF);
    s.cube(-113.42, 10.7, 17.5, 0.24, 20.2, 7.2, GLASS_DARK);
    for f in 1..6 {
        s.cube(-113.38, f as f32 * 3.7, 17.5, 0.34, 0.32, 7.4, SANDSTONE);
    }
    // East wing open cantilevered balcony strips facing east (X = -118.5, Z = 32..50).
    s.cube(-118.4, h * 0.5, 41., 0.35, h - 0.5, 16., GLASS_DARK);
    for f in 1..=5 {
        let y = if f == 5 { h - 0.25 } else { f as f32 * fh };
        s.cube(-117.7, y, 41., 1.8, 0.45, 18., WHITE_WALL);
    }
    for (px, pz, pw, pd) in [(-220., 14., 8.5, 6.2), (-151., 13., 9.0, 5.8)] {
        s.cube(px, h + 2.0, pz, pw, 2.5, pd, SANDSTONE);
        s.cube(px, h + 3.35, pz, pw + 0.3, 0.24, pd + 0.3, WHITE_WALL);
    }

    // 6. Gridded stone forecourt, wider chamfered planters matching nh_mgmt_1to1 & perimeter trees.
    s.floor(-172.0, 62.0, 122., 22., 0.015, STONE);
    for i in -4..=4 {
        s.floor(-172.0 + i as f32 * 13., 62.0, 0.35, 21., 0.02, STONE_DARK);
    }
    for k in [-1., 1.] {
        let px = -172.0 + k * 21.5;
        s.floor(px, 60.5, 15.6, 5.2, 0.022, GRASS);
        hedge_box(s, px, 60.5, 15.6, 5.2, 0.48);
    }
}

/// Shared helper to render one 5-story teaching bar with inset north/south walls,
/// optional recessed stairwell bay, and clean white structural grid + teal glazing.
fn teaching_section(
    s: &mut Scene,
    x_span: Vec2,
    z_span: Vec2,
    h: f32,
    bays: i32,
    progressive: bool,
) {
    let (x0, x1) = (x_span.x, x_span.y);
    let (z0, z1) = (z_span.x, z_span.y);
    let cx = (x0 + x1) * 0.5;
    let cz = (z0 + z1) * 0.5;
    let w = x1 - x0;
    let d = z1 - z0;
    wing_shell_inset(s, pt(cx, cz), pt(w, d), h, WHITE_WALL, [0., 0., 0.75, 0.75]);
    wing_facade_z(
        s,
        x0 + 0.3,
        x1 - 0.3,
        z1,
        1.,
        5,
        3.9,
        bays,
        progressive,
        GLASS_TEAL,
    );
    wing_facade_z(s, x0 + 0.3, x1 - 0.3, z0, -1., 5, 3.9, bays, false, GLASS);
}

/// Elevated 1-story glazed connector bridge between two East-of-Library teaching bars.
fn bar_bridge(s: &mut Scene, x: f32, z0: f32, z1: f32) {
    let cz = (z0 + z1) * 0.5;
    let d = z1 - z0;
    s.cube(x, 4.5, cz, 6.2, 0.48, d, WHITE_WALL);
    s.cube(x, 8.2, cz, 6.4, 0.42, d, WHITE_WALL);
    s.floor(x, cz, 5.8, d - 0.2, 8.42, ROOF);
    for k in [-1., 1.] {
        s.cube(x + k * 2.95, 6.35, cz, 0.18, 3.3, d, GLASS_TEAL);
        for j in -2..=2 {
            s.cube(
                x + k * 3.02,
                6.35,
                cz + j as f32 * (d * 0.22),
                0.24,
                3.55,
                0.28,
                WHITE_WALL,
            );
        }
    }
}

// Match each map hit area to a stepped wing or recessed connector.
// These are footprints; the facing entrances share a separate paved court.
const HALL: [usize; 4] = zhiyuan::SCIENCE;
// The first two bars have aligned west gables. Their eastern sections
// project south, with a narrow stair core beyond each end. There is open
// ground between Mechanics and Maths, not a second wing of Maths.
pub const TEACHING: [(usize, f32, f32, f32, f32); 12] = [
    (HALL[0], 116., 165., 20., 39.),
    (HALL[0], 165., 171., 20., 38.),
    (HALL[0], 171., 202., 20., 45.),
    (HALL[0], 202., 205., 30., 35.5),
    (HALL[1], 117., 165., -28., -9.),
    (HALL[1], 165., 171., -28., -10.),
    (HALL[1], 171., 202., -28., -3.),
    (HALL[1], 202., 205., -18., -12.5),
    (HALL[2], 170., 221., -67., -48.),
    (HALL[3], 185., 192., -90.5, -80.),
    (HALL[3], 192., 199.5, -95., -80.),
    (HALL[3], 199.5, 243., -98.5, -80.),
];

// Use the same edge for the canopy, spawn, map and collision.
pub const fn science_arrival(i: usize) -> Vec2 {
    let (_, x0, x1, z0, z1) = TEACHING[i * 4];
    Vec2::new((x0 + x1) * 0.5, if i == 0 { z0 - 6. } else { z1 + 6. })
}

fn teaching_courts(s: &mut Scene) {
    // Four outdoor arrival points, not permissions to enter the labs.
    for (j, id) in HALL.into_iter().enumerate() {
        let p = zhiyuan::PLACES[id];
        let wide = j < 2;
        let front = p.approach() + dir(p.angle) * if j < 3 { 6. } else { 4. };
        s.origin = xyz(front, 0.);
        s.yaw = p.angle;
        let sign = if wide { 0x19555e } else { 0x304d70 };
        s.cube(0., 1.63, 0.06, 6.9, 3.26, 0.52, PLINTH);
        for k in -2..=2 {
            let x = k as f32 * 1.28;
            s.cube(x, 1.65, 0.34, 1.19, 3.08, 0.1, GLASS_DARK);
            s.cube(x, 2.85, 0.41, 1.18, 0.55, 0.09, GLASS_TEAL);
            s.cube(x, 1.06, 0.42, 1.17, 0.09, 0.06, CREAM_OCHRE);
        }
        for side in [-1., 1.] {
            s.cube(side * 0.75, 1.22, 0.48, 0.055, 0.74, 0.08, WHITE_WALL);
            s.cube(side * 3.55, 1.66, 0.23, 0.37, 3.32, 0.8, SANDSTONE);
        }
        s.cube(0., 3.38, 0.92, 9.6, 0.24, 2.32, WHITE_WALL);
        s.cube(0., 3.54, 1.99, 9.6, 0.15, 0.19, CREAM_OCHRE);
        // Keep the lettering visible from eye height in the narrow lane.
        let fascia = if wide { 0.31 } else { 1.77 };
        s.cube(0., 4.34, fascia, 8.86, 1.51, 0.56, sign);
        s.board(p.name, vec3(0., 4.34, fascia + 0.30), 8.74, 1.43, sign);
        s.floor(0., 1.67, 8.8, 3.32, 0.037, STONE_DARK);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    // Keep the centre of both courts open under the elevated bridges.
    for (x0, x1, z, w) in [(103., 212., 6., 8.), (147., 235., -42., 6.)] {
        campus::road(s, pt(x0, z), pt(x1, z), 4.6);
        s.floor((x0 + x1) * 0.5, z, x1 - x0, w, 0.027, STONE);
        for k in 0..=((x1 - x0) / 3.) as i32 {
            s.floor(x0 + k as f32 * 3., z, 0.085, w, 0.029, STONE_DARK);
        }
        for side in [-1., 1.] {
            s.floor(
                (x0 + x1) * 0.5,
                z + side * (w * 0.5 - 0.45),
                x1 - x0,
                0.22,
                0.031,
                CREAM_OCHRE,
            );
        }
    }
    for x in [123., 155.] {
        for side in [-1., 1.] {
            let z = 6. + side * 7.5;
            s.floor(x, z, 4.3, 2.55, 0.047, PLINTH);
            s.floor(x, z, 4., 2.3, 0.054, GRASS);
            s.tree(x, z, 4);
        }
    }
}

// The two long teaching buildings share stairs and a roof well, but
// their doorways are on opposite sides of the lane.
fn science_bar(s: &mut Scene, i: usize) {
    let h = 19.5;
    let fh = 3.9;
    let a = &TEACHING[i * 4..i * 4 + 4];
    for (k, &(_, x0, x1, z0, z1)) in a.iter().enumerate() {
        match k {
            0 | 2 => {
                teaching_section(
                    s,
                    pt(x0, x1),
                    pt(z0, z1),
                    h,
                    if k == 0 { 8 } else { 5 },
                    true,
                );
                let (x, side) = if k == 0 { (x0, -1.) } else { (x1, 1.) };
                let depth = z1 - z0;
                let cz = (z0 + z1) * 0.5;
                s.cube(
                    x + side * 0.06,
                    h * 0.5,
                    cz,
                    0.17,
                    h - 0.5,
                    depth - 1.6,
                    GLASS_DARK,
                );
                for f in 1..=5 {
                    s.cube(
                        x + side * 0.25,
                        f as f32 * fh,
                        cz,
                        0.68,
                        0.4,
                        depth - 0.4,
                        WHITE_WALL,
                    );
                }
                for j in -3..=3 {
                    s.cube(
                        x + side * 0.17,
                        h * 0.5,
                        cz + j as f32 * (depth - 1.6) / 6.,
                        0.29,
                        h,
                        0.21,
                        WHITE_WALL,
                    );
                }
                if k == 2 {
                    end_portal_frame(s, x + 0.42, pt(z0, z1), h, 1.4, 5, fh);
                } else {
                    let x = x0 + 11.;
                    s.cube(x, h * 0.5, z1 - 0.18, 6.8, h - 0.4, 0.31, GLASS_DARK);
                    for f in 1..5 {
                        s.cube(x, f as f32 * fh, z1, 7.1, 0.38, 0.65, WHITE_WALL);
                    }
                }
            }
            1 => {
                let cx = (x0 + x1) * 0.5;
                wing_shell_inset(
                    s,
                    pt(cx, (z0 + z1) * 0.5),
                    pt(x1 - x0, z1 - z0),
                    h,
                    WHITE_WALL,
                    [0., 0., 0.6, 0.6],
                );
                for (z, k) in [(z0, -1.), (z1, 1.)] {
                    s.cube(cx, h * 0.5, z - 0.32 * k, 5.76, h - 0.5, 0.3, GLASS_DARK);
                    for f in 1..5 {
                        s.cube(cx, f as f32 * fh, z - 0.18 * k, 6., 0.42, 0.7, WHITE_WALL);
                    }
                }
                s.cube(cx, 3.6, z1 + 1.6, 6.2, 0.36, 3.45, WHITE_WALL);
            }
            _ => {
                let x = (x0 + x1) * 0.5;
                let z = (z0 + z1) * 0.5;
                s.wall(x, z, x1 - x0, z1 - z0);
                s.cube(x, 10.6, z, x1 - x0, 21.2, z1 - z0, CREAM_OCHRE);
                s.cube(x, 21.38, z, 3.4, 0.36, 5.89, WHITE_WALL);
                s.cube(x1 + 0.04, 10.55, z, 0.13, 20.56, 3.74, GLASS_TEAL);
                for j in -2..=2 {
                    s.cube(
                        x1 + 0.13,
                        10.5,
                        z + j as f32 * 0.92,
                        0.21,
                        21.,
                        0.13,
                        PLINTH,
                    );
                }
                for f in 1..=5 {
                    s.cube(x1 + 0.12, f as f32 * fh, z, 0.26, 0.34, 3.98, WHITE_WALL);
                }
            }
        }
    }
    let z = a[2].3 + 6.8;
    s.cube(185., h + 0.86, z, 22., 0.2, 7.2, GLASS_DARK);
    for k in [-1., 1.] {
        s.cube(185., h + 1.4, z + k * 3.55, 22.4, 1.34, 0.42, WHITE_WALL);
        s.cube(185. + k * 11., h + 1.4, z, 0.4, 1.34, 6.96, WHITE_WALL);
    }
    for j in 0..6 {
        let x = 176.5 + 3.4 * j as f32;
        s.cube(x, h + 1.26, z, 2.3, 0.74, 3.48, PLINTH);
        s.oval(x, h + 1.64, z, 0.85, 0.85, GLASS_DARK);
    }
    for j in 0..=8 {
        s.cube(
            198. + j as f32 * 0.43,
            h + 1.,
            a[2].4 - 3.5,
            0.15,
            0.41,
            6.5,
            WHITE_WALL,
        );
    }
}

// From the street the oblique shelter overlaps the mechanics end wall.
// The second island is south of the crossing, with no matching roof.
fn science_gardens(s: &mut Scene) {
    for z in [-14., 28.] {
        s.floor(223., z, 18., 24., 0.027, STONE_DARK);
        s.floor(223., z, 17.52, 23.55, 0.036, GRASS);
        for k in [-1., 1.] {
            hedge_box(s, 223., z + k * 11.34, 17.6, 0.9, 0.59);
            hedge_box(s, 223. + k * 8.32, z, 0.91, 23., 0.59);
        }
        s.tree(217., z - 7., 2);
        s.tree(218., z + 7., 5);
    }
    s.tree(226., 26., 3);
    s.tree(227., 35., 4);
    s.origin = vec3(225.6, 0., -13.5);
    s.yaw = -0.44;
    for x in [-3.65, 3.65] {
        for z in [-4.2, 4.2] {
            let p = pt(225.6, -13.5) + Vec2::from_angle(s.yaw).rotate(pt(x, z));
            s.wall(p.x, p.y, 0.41, 0.41);
            s.cube(x, 1.86, z, 0.32, 3.72, 0.32, 0x635947);
        }
        s.cube(x, 3.68, 0., 0.22, 0.29, 10.9, 0x584d40);
    }
    for i in -5..=5 {
        s.cube(0., 3.86, i as f32 * 1.04, 9.47, 0.21, 0.14, 0x665c4e);
    }
    for i in -3..=3 {
        s.cube(i as f32 * 1.34, 4., 0., 0.115, 0.14, 10.98, 0x62584e);
    }
    s.cube(0., 4.09, 0., 9.59, 0.09, 11.03, 0x9eaba0);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    // Wire panels front only the visible section. Keep the cross path open.
    s.wall(232.19, -14., 0.1, 22.);
    for i in -5..=5 {
        for k in 0..8 {
            s.cube(
                232.19,
                1.32,
                -14.97 + i as f32 * 2. + k as f32 * 0.25,
                if k == 0 { 0.1 } else { 0.025 },
                2.62,
                if k == 0 { 0.09 } else { 0.025 },
                0xd9ded7,
            );
        }
    }
    for i in 0..10 {
        s.cube(
            232.19,
            0.71 + i as f32 * 0.21,
            -14.,
            0.034,
            0.028,
            22.,
            0xd9ded7,
        );
    }
    // End elevations read differently from the central road.
    for z in [-15.25, 32.75] {
        s.cube(205.18, 9.75, z, 0.38, 19.5, 5.42, GLASS_DARK);
        s.cube(205.4, 9.75, z, 0.12, 19.5, 0.09, WHITE_WALL);
        for j in 1..=5 {
            s.cube(205.42, j as f32 * 3.9, z, 0.19, 0.21, 5.53, WHITE_WALL);
        }
    }
    s.origin = vec3(202.96, 0., -26.71);
    s.yaw = -std::f32::consts::FRAC_PI_2;
    s.cube(0., 9.81, 0., 2.73, 19.62, 1.13, WHITE_WALL);
    for (j, ch) in ["力", "学", "楼"].iter().enumerate() {
        s.lettering(
            ch,
            vec3(0., 10.6 - j as f32 * 1.83, 0.59),
            1.26,
            1.45,
            0x483831,
        );
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

pub fn east_library_complex(s: &mut Scene) {
    let h = 19.5;
    let fh = 3.9;
    science_bar(s, 0);
    science_bar(s, 1);
    let (_, x0, x1, z0, z1) = TEACHING[8];
    // Stop the classroom windows at the recessed maths stair. The
    // east wall and balcony returns meet campus::courts::corner here.
    wing_shell_inset(
        s,
        pt((x0 + x1) * 0.5, (z0 + z1) * 0.5),
        pt(x1 - x0, z1 - z0),
        h,
        WHITE_WALL,
        [0., 0., 0.75, 0.75],
    );
    wing_facade_z(s, x0 + 0.3, 214.3, z1, 1., 5, fh, 6, false, GLASS_TEAL);
    wing_facade_z(s, x0 + 0.3, x1 - 0.3, z0, -1., 5, fh, 7, false, GLASS);
    for f in 1..5 {
        for j in 0..4 {
            s.cube(
                192.3,
                f as f32 * fh + 0.43 + j as f32 * 0.186,
                z1 + 0.04,
                43.9,
                0.053,
                0.06,
                0x84999b,
            );
        }
    }
    s.cube(
        x1 + 0.38,
        h + 0.38,
        (z0 + z1) * 0.5,
        1.54,
        0.76,
        z1 - z0 + 0.2,
        WHITE_WALL,
    );
    s.cube(x1 + 0.38, h * 0.5, z0 + 2.38, 1.04, h, 4.76, WHITE_WALL);
    s.wall(x1 + 0.38, (z0 + z1) * 0.5, 1.04, z1 - z0);
    for x in [x0 + 1.5, x1 - 1.5] {
        for j in -2..=2 {
            s.cube(
                x + j as f32 * 0.62,
                h + 1.,
                -57.5,
                0.18,
                0.55,
                18.6,
                WHITE_WALL,
            );
        }
    }
    // Stepped rear elevation of the former science offices, north of the service lane.
    for &(_, x0, x1, z0, z1) in &TEACHING[9..] {
        teaching_section(
            s,
            pt(x0, x1),
            pt(z0, z1),
            h,
            ((x1 - x0) / 5.).round() as i32,
            false,
        );
    }
    for x in [190., 234.] {
        s.cube(x, h * 0.5, -79.91, 3.8, h, 0.3, GLASS_DARK);
        for k in [-1., 0., 1.] {
            s.cube(x + 1.7 * k, h * 0.5, -79.7, 0.18, h, 0.24, WHITE_WALL);
        }
        for f in 1..=5 {
            s.cube(x, fh * f as f32, -79.7, 3.7, 0.22, 0.29, SANDSTONE);
        }
    }
    s.cube(215., h + 1.28, -92., 9., 2.52, 6.2, CREAM_OCHRE);
    s.cube(215., h + 2.62, -92., 9.6, 0.22, 6.8, WHITE_WALL);
    // One raised link near the change of width. Leave the court passable underneath.
    bar_bridge(s, 167.8, TEACHING[5].4, TEACHING[1].3);
    // Recessed walk along the former duplicate building's footprint.
    s.floor(141., -38., 47., 12.2, 0.021, GRASS);
    for x in [121., 129., 137., 145., 153., 161.] {
        s.tree(x, -38., 2);
        s.floor(x, -38., 3.45, 3.45, 0.046, HEDGE);
    }
    // 5. East courtyard plaza, hedged rectangular pergola island & landscaped buffers.
    s.floor(222., 8., 34., 96., 0.014, STONE);
    for z in [-28., -12., 4., 20., 36., 52.] {
        s.floor(222., z, 32., 0.35, 0.019, STONE_DARK);
    }
    science_gardens(s);

    // Neat landscape shade trees along south buffer, west walkway & inner court.
    for (i, x) in (108..=208).step_by(12).enumerate() {
        s.tree(x as f32, 62.5, i as i32 + 1);
    }
    for (i, z) in [-4, 9, 35, 48].into_iter().enumerate() {
        s.tree(101.2, z as f32, i as i32 + 3);
    }
    teaching_courts(s);
    campus::courts::corner(s);
    campus::courts::plant(s);
    campus::courts::dining(s);
}
