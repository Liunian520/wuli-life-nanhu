//! Hui's stepped tennis apron and the separate block south of the tree walk.
//! The plan is taken from the aerial view, dimensions fitted to the campus roads.
use super::*;
use enclosures::hoop;

pub(super) const EAST: f32 = -51.;
const PITCH: f32 = 16.;
pub(super) const TOP: f32 = -29.;
pub(super) const ROW: f32 = 35.;
const BLUE: u32 = 0x345891;
const PAINT: u32 = 0xf1f2e8;
const BEAM: u32 = 0x315450;
const WALK: u32 = 0xb1a998;
// Shared north edge, shorter west block. Fit the measured depth ratio
// between the two walks. Allow for the existing cycle rack at z=326.7,
// the 14.9 m hoop-base offset and a clear aisle between the backboards.
pub(super) const NORTH: f32 = 329.;
pub(super) const SHORT_END: f32 = 380.;
pub(super) const LONG_END: f32 = 391.;
const SEAM: f32 = -372.;
const COURT_ROWS: [f32; 2] = [NORTH + 15.12, LONG_END - 15.12];
const BASKET: [f32; 6] = [-362.75, -344.25, -325.75, -307.25, -288.75, -270.25];

// Offset the gate and approach from each net post.
// The two visible west approaches run right along the north fence of
// the next (wider) row. There is no such reference at the last row.
fn west_entry(z: f32, n: i32) -> f32 {
    if n < 4 {
        z + ROW - 3.65
    } else {
        inner_entry(z)
    }
}
fn inner_entry(z: f32) -> f32 {
    z + ROW * 0.5 - 5.6
}
fn field(p: Vec2) -> Vec2 {
    life::FIELD + Vec2::from_angle(life::FIELD_ANGLE).rotate(p)
}
fn rows(mut emit: impl FnMut(f32, f32, i32)) {
    for n in 2..=4 {
        emit(EAST - n as f32 * PITCH, TOP + (n - 2) as f32 * ROW, n);
    }
}
pub(super) fn tennis_fence(mut draw: impl FnMut(Vec2, Vec2)) {
    let mut edge = |x, z, u, v| draw(field(pt(x, z)), field(pt(u, v)));
    rows(|x, z, n| {
        // One enclosure per row with a hedge-lined walk at the west end.
        let mid = west_entry(z, n);
        edge(x, z, x, mid - 2.25);
        edge(x, mid + 2.25, x, z + ROW);
        let mid = inner_entry(z);
        // From above, a second north-south partition separates the three
        // western courts from the six beside the track. Leave a passage.
        if n > 2 {
            let spine = EAST - 2. * PITCH;
            edge(spine, z, spine, mid - 1.7);
            edge(spine, mid + 1.7, spine, z + ROW);
        }
        edge(EAST, z, EAST, mid - 1.84);
        edge(EAST, mid + 1.84, EAST, z + ROW);
        edge(x, z, EAST, z);
        if n == 4 {
            edge(x, z + ROW, EAST, z + ROW);
        }
    });
}
pub(super) fn south_fence(mut edge: impl FnMut(Vec2, Vec2)) {
    // The dividing fence becomes an exterior edge past the last small court.
    // Retain the playable gaps. The aerial footprint does not locate the gates.
    for (left, right, gate, half, end) in [
        (-424., SEAM, -398.5, 2.5, SHORT_END),
        (SEAM, -261., -316.5, 2.65, LONG_END),
    ] {
        for z in [NORTH, end] {
            edge(pt(left, z), pt(gate - half, z));
            edge(pt(gate + half, z), pt(right, z));
        }
    }
    for (x, end) in [(-424., SHORT_END), (SEAM, LONG_END), (-261., LONG_END)] {
        edge(pt(x, NORTH), pt(x, 358.));
        edge(pt(x, 367.), pt(x, end));
    }
}

// Map and scene must agree on both floor extents and all ten sets of lines.
fn surfaces(mut draw: impl FnMut(f32, f32, f32, f32, u32)) {
    for (left, right, end, color) in [
        (-424., SEAM, SHORT_END, 0x365682),
        (SEAM, -261., LONG_END, 0x397866),
    ] {
        draw(
            (left + right) * 0.5,
            (NORTH + end) * 0.5,
            right - left,
            end - NORTH,
            color,
        );
    }
}

fn small_courts(mut draw: impl FnMut(f32, f32, f32, f32, f32, f32, f32)) {
    for (start, n, pitch, w, d, rise, drop, attack) in [
        (-418., 3, 10.1, 6.1, 13.4, 1.55, 0.76, 1.98),
        (-396., 2, 15., 9., 18., 2.32, 1., 3.),
    ] {
        for x in [start, start + pitch] {
            for j in 0..n {
                let z = NORTH + (j as f32 + 0.5) * (SHORT_END - NORTH) / n as f32;
                draw(x, z, w, d, rise, drop, attack);
            }
        }
    }
}

fn rectangle(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, y: f32) {
    for k in [-0.5, 0.5] {
        s.floor(x + w * k, z, 0.078, d, y, PAINT);
        s.floor(x, z + d * k, w, 0.078, y, PAINT);
    }
}
fn net(s: &mut Scene, x: f32, z: f32, span: f32, top: f32, drop: f32) {
    let half = span * 0.5;
    for u in [x - half, x + half] {
        s.rod(vec3(u, 0., z), vec3(u, top + 0.1, z), 0.062, 0.062, BEAM, 6);
    }
    s.oriented_wall(
        s.origin.xz() + Vec2::from_angle(s.yaw).rotate(pt(x, z)),
        s.yaw,
        span,
        0.08,
    );
    s.collider(vec3(x, top * 0.5, z), vec3(span, top, 0.07));
    for i in 0..3 {
        let u = x - half + i as f32 * span / 3.;
        let v = u + span / 3.;
        s.quad(
            [
                vec3(u, top - drop, z),
                vec3(v, top - drop, z),
                vec3(v, top, z),
                vec3(u, top, z),
            ],
            c(0x334048),
            27.,
        );
    }
    s.cube(x, top, z, span, 0.055, 0.045, PAINT);
}
// Only tennis has a white center restraint. Keep the conservative existing
// net top and all collision geometry; this is an exterior cloth detail.
fn tennis_strap(s: &mut Scene, x: f32, z: f32, top: f32) {
    for side in [-1., 1.] {
        let p = z + side * 0.024;
        let mut face = [
            vec3(x - 0.025, 0.025, p),
            vec3(x + 0.025, 0.025, p),
            vec3(x + 0.025, top, p),
            vec3(x - 0.025, top, p),
        ];
        if side < 0. {
            face.reverse();
        }
        s.face(face, c(PAINT));
    }
}

fn tennis_marks(x: f32, z: f32) -> [Vec2; 2] {
    // Existing baseline is a 0.078-wide painted strip centered at ±23.77/2.
    // Add a 0.1 m mark supplying the baseline midpoint, entirely inside.
    [-1., 1.].map(|side| pt(x, z + side * (23.77 * 0.5 - 0.039 - 0.05)))
}

fn tennis_centre_marks(s: &mut Scene, x: f32, z: f32) {
    for p in tennis_marks(x, z) {
        s.floor(p.x, p.y, 0.05, 0.10, 0.031, PAINT);
    }
}

fn lamp(s: &mut Scene, x: f32, z: f32) {
    s.rod(vec3(x, 0., z), vec3(x, 7.8, z), 0.105, 0.064, 0x577375, 7);
    s.cube(x, 7.72, z, 1.04, 0.062, 0.09, BEAM);
    for k in [-0.29, 0.29] {
        s.cube(x + k, 7.91, z, 0.45, 0.36, 0.27, 0x445052);
        s.cube(x + k, 7.79, z + 0.06, 0.39, 0.16, 0.22, 0xf0f2e6);
    }
}
fn gate(s: &mut Scene, x: f32, z: f32) {
    // The top of the enclosure continues across a framed opening.
    // Stay open for play. The camera cannot establish opening hours.
    for side in [-1., 1.] {
        let at = z + side * 2.25;
        s.cube(x, 1.33, at, 0.16, 2.66, 0.145, BEAM);
        for h in [0.3, 1.22, 2.32] {
            s.cube(x, h, at, 0.21, 0.11, 0.19, 0x789587);
        }
    }
    for y in [2.52, 4.31] {
        s.cube(x, y, z, 0.12, 0.094, 4.6, BEAM);
    }
    for j in 0..4 {
        let at = z + (j as f32 - 1.5) * 1.12;
        s.cube(x, 3.41, at, 0.055, 1.78, 0.062, BEAM);
    }
}
// Two joined wings beside the first tennis row. Dimensions and height are
// approximate. The long leg faces the track. Keep the NW recess open.
const WINGS: [(f32, f32, f32, f32); 2] = [(-54.5, -58.5, 11., 21.), (-66., -52.5, 12., 9.)];
pub(super) const APRON: f32 = -67.;
pub(super) const ROOF_EDGE: f32 = -48.;
pub(super) const ROOF_TOP: f32 = -69.;
const NORTH_START: f32 = -100.;
fn approach_length(n: i32) -> f32 {
    match n {
        2 => 34.5,
        3 => 19.5,
        _ => 13.,
    }
}
pub(super) const NORTH_WALK: f32 = TOP - 4.;
pub(super) const GATE_HALF: f32 = 1.85;

// The film shows a barred gate between two light posts, just south of
// the building. Park the leaves open for play. The swing is approximate.
fn apron_gate(s: &mut Scene) {
    for sign in [-1., 1.] {
        let post_z = NORTH_WALK + sign * GATE_HALF;
        let post = vec3(APRON, 1.38, post_z);
        let leaf_z = post_z - sign * 0.22;
        let length = GATE_HALF - 0.21;
        let x = APRON + length * 0.5;
        let frame = 0x314e46;
        s.oriented_wall(field(post.xz()), life::FIELD_ANGLE, 0.44, 0.44);
        s.cube(post.x, post.y, post.z, 0.44, 2.76, 0.44, 0xb4ccd0);
        s.cube(APRON, 0.17, post_z, 0.49, 0.34, 0.49, 0x757f78);
        s.cube(APRON, 2.76, post_z, 0.5, 0.11, 0.5, 0xd4ded9);
        // A single collision panel per leaf, with gaps between the bars.
        s.oriented_wall(field(pt(x, leaf_z)), life::FIELD_ANGLE, length, 0.105);
        s.collider(vec3(x, 1.09, leaf_z), vec3(length, 2.1, 0.105));
        let saved = s.solids.take();
        for i in 0..=8 {
            let width = if i == 0 || i == 8 { 0.075 } else { 0.034 };
            s.cube(
                APRON + i as f32 * length / 8.,
                1.1,
                leaf_z,
                width,
                2.04,
                width,
                frame,
            );
        }
        for y in [0.15, 0.84, 2.08] {
            s.cube(x, y, leaf_z, length, 0.082, 0.073, frame);
        }
        for y in [0.34, 1.8] {
            s.cube(
                APRON + 0.17,
                y,
                post_z - sign * 0.25,
                0.13,
                0.19,
                0.105,
                0x7a8c86,
            );
        }
        s.solids = saved;
    }
}

// Keep both the route planner and the player's contacts out of the hedges.
fn hedge(s: &mut Scene, end: f32, z: f32, len: f32) {
    let x = end - len * 0.5;
    s.oriented_wall(field(pt(x, z)), life::FIELD_ANGLE, len, 0.86);
    s.cube(x, 0.41, z, len, 0.8, 0.86, 0x455933);
    s.cube(x, 0.085, z, len, 0.17, 0.99, 0xbcb9a9);
    let n = len.ceil() as i32;
    for i in 0..n {
        let u = end - (i as f32 + 0.5) * len / n as f32;
        s.ball(
            vec3(u, 0.77, z),
            vec3(0.72, 0.19, 0.51),
            [0x657e42, 0x758c4c, 0x6c8542][i as usize % 3],
        );
    }
}
fn approach_paving(s: &mut Scene, x: f32, z: f32, len: f32) {
    let mid = x - len * 0.5;
    s.floor(mid, z, len, 4.24, 0.035, WALK);
    for k in 1..(len * 2.) as i32 {
        s.floor(x - k as f32 * 0.5, z, 0.014, 4.2, 0.036, 0x938d81);
    }
    for j in -6..=6 {
        s.floor(mid, z + j as f32 * 0.31, len, 0.012, 0.037, 0x999387);
    }
    for side in [-1., 1.] {
        s.floor(mid, z + side * 2.05, len, 0.14, 0.038, 0xcac5b5);
    }
}

fn forecourt(s: &mut Scene) {
    for (x, z, w, d) in WINGS {
        s.oriented_wall(field(pt(x, z)), life::FIELD_ANGLE, w, d);
        s.cube(x, 3.8, z, w, 7.6, d, 0x244860);
        for y in [0.4, 3.9, 7.6] {
            s.cube(x, y, z, w, 0.56, d + 0.45, 0xece5d6);
        }
        s.floor(x, z, w - 0.4, d - 0.32, 7.89, 0xddd8c9);
        for side in [-1., 1.] {
            s.cube(
                x - w * 0.5,
                3.8,
                z + side * (d * 0.5 - 0.35),
                0.55,
                7.6,
                0.65,
                0xece5d6,
            );
        }
    }
    s.floor(
        (APRON - 45.) * 0.5,
        (ROOF_EDGE + TOP) * 0.5,
        -45. - APRON,
        TOP - ROOF_EDGE,
        0.018,
        0x709393,
    );
    approach_paving(s, APRON, NORTH_WALK, APRON - NORTH_START);
    for sign in [-1., 1.] {
        hedge(
            s,
            APRON - 0.54,
            NORTH_WALK + sign * 2.64,
            APRON - NORTH_START - 2.,
        );
    }
    apron_gate(s);
}
fn tennis(s: &mut Scene) {
    s.origin = xyz(life::FIELD, 0.);
    s.yaw = life::FIELD_ANGLE;
    forecourt(s);
    rows(|west, z, n| {
        let mid = z + ROW * 0.5;
        let path = approach_length(n);
        let approach = west_entry(z, n);
        gate(s, west, approach);
        approach_paving(s, west, approach, path);
        // Along the stepped rows the next enclosure is on the right.
        // Its green plinth has a narrow drain. Only the outer section
        // of this side of the walk has room for a hedge.
        hedge(s, west - 0.25, approach - 2.64, path - 1.5);
        if n < 4 {
            s.floor(
                west - PITCH * 0.5,
                z + ROW - 0.37,
                PITCH,
                0.39,
                0.039,
                0x575c53,
            );
            s.floor(
                west - PITCH * 0.5,
                z + ROW - 0.61,
                PITCH,
                0.085,
                0.04,
                0xbfb9a8,
            );
            hedge(s, west - PITCH - 0.35, approach + 2.64, path - PITCH - 1.5);
        } else {
            hedge(s, west - 0.25, approach + 2.64, path - 1.5);
        }
        for j in 0..n {
            let x = west + (j as f32 + 0.5) * PITCH;
            s.floor(x, mid, PITCH, ROW, 0.016, 0x55a3c3);
            s.floor(x, mid, 11.08, 23.9, 0.021, BLUE);
            rectangle(s, x, mid, 10.97, 23.77, 0.027);
            rectangle(s, x, mid, 8.23, 12.8, 0.029);
            s.floor(x, mid, 0.075, 12.8, 0.031, PAINT);
            for k in [-1., 1.] {
                s.floor(x + k * 4.115, mid, 0.078, 23.77, 0.031, PAINT);
            }
            net(s, x, mid, 12.7, 1.02, 0.95);
            tennis_strap(s, x, mid, 1.02);
            tennis_centre_marks(s, x, mid);
            if j > 0 {
                for k in [-1., 1.] {
                    lamp(s, x - PITCH * 0.5, mid + k * 9.);
                }
            }
        }
        // Blue covered seats and high umpire chairs are visible in the walk-through.
        for sign in [-1., 1.] {
            let x = EAST - PITCH;
            let v = mid + sign * 4.65;
            s.cube(x, 0.48, v, 0.64, 0.14, 2.8, 0x5f94ab);
            for dz in [-1.28, 1.28] {
                s.cube(x + 0.32, 0.91, v + dz, 0.06, 1.82, 0.064, BEAM);
                s.cube(x - 0.21, 0.24, v + dz, 0.06, 0.48, 0.06, BEAM);
            }
            s.cube(x, 1.86, v, 1.4, 0.096, 3.06, 0x368cbb);
            s.cube(x + 0.54, 1.51, v, 0.068, 0.68, 3.06, 0x368cbb);
        }
        let x = EAST - PITCH - 0.52;
        for sign in [-1., 1.] {
            for k in [-1., 1.] {
                s.rod(
                    vec3(x + sign * 0.46, 0., mid + k * 0.36),
                    vec3(x + sign * 0.24, 1.85, mid + k * 0.29),
                    0.031,
                    0.031,
                    0xf1bd48,
                    5,
                );
            }
        }
        for j in 1..=5 {
            s.cube(
                x + 0.46 - 0.036 * j as f32,
                j as f32 * 0.31,
                mid,
                0.077,
                0.045,
                0.7,
                0xf1bd48,
            );
        }
        s.cube(x, 1.7, mid, 0.6, 0.09, 0.62, 0xf0ae38);
    });
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
pub(super) fn build(s: &mut Scene) {
    tennis(s);
    surfaces(|x, z, w, d, color| s.floor(x, z, w, d, 0.014, color));
    for z in COURT_ROWS {
        for x in BASKET {
            s.floor(x, z, 15., 28., 0.019, BLUE);
            rectangle(s, x, z, 15., 28., 0.024);
            s.floor(x, z, 15., 0.095, 0.032, PAINT);
            s.oval(x, 0.026, z, 1.83, 1.83, PAINT);
            s.oval(x, 0.029, z, 1.75, 1.75, BLUE);
            for side in [-1., 1.] {
                s.floor(x, z + side * 11.1, 4.9, 5.8, 0.021, 0x418472);
                rectangle(s, x, z + side * 11.1, 4.9, 5.8, 0.025);
                hoop(s, x, z, side);
            }
        }
    }
    small_courts(|x, z, w, d, rise, drop, attack| {
        s.floor(x, z, w, d, 0.02, 0x448369);
        rectangle(s, x, z, w, d, 0.025);
        for sign in [-1., 1.] {
            s.floor(x, z + sign * attack, w, 0.08, 0.025, PAINT);
        }
        net(s, x, z, w + 1., rise, drop);
    });
    // Tree crowns line the recessed side. Leave the approach to the south gap open.
    for (i, x) in [-420., -413., -406., -391., -384., -377.]
        .into_iter()
        .enumerate()
    {
        s.scaled_tree(x, SHORT_END + 3., i as i32, 0.88);
    }
}
pub(super) fn map(mid: Vec2, k: f32) {
    let stripe = |x, z, u, w, color| {
        let a = mid + field(pt(x, z)) * k;
        let b = mid + field(pt(u, z)) * k;
        draw_line(a.x, a.y, b.x, b.y, w * k, c(color));
    };
    for (x, z, w, d) in WINGS {
        stripe(x - w * 0.5, z, x + w * 0.5, d, 0xddd8c9);
    }
    stripe(
        APRON,
        (ROOF_EDGE + TOP) * 0.5,
        -45.,
        TOP - ROOF_EDGE,
        0x709393,
    );
    stripe(NORTH_START, NORTH_WALK, APRON, 4.24, WALK);
    for sign in [-1., 1.] {
        stripe(
            NORTH_START + 1.46,
            NORTH_WALK + sign * 2.64,
            APRON - 0.54,
            0.86,
            0x657e42,
        );
        stripe(
            APRON,
            NORTH_WALK + sign * (GATE_HALF - 0.22),
            APRON + GATE_HALF - 0.21,
            0.14,
            BEAM,
        );
    }
    rows(|x, z, n| stripe(x - approach_length(n), west_entry(z, n), x, 4.24, WALK));
    let surface = |x, z, w, d, color| {
        let p = mid + pt(x - w * 0.5, z - d * 0.5) * k;
        draw_rectangle(p.x, p.y, w * k, d * k, c(color));
    };
    surfaces(surface);
    small_courts(|x, z, w, d, _, _, _| surface(x, z, w, d, 0x448369));
    for z in COURT_ROWS {
        for x in BASKET {
            surface(x, z, 15., 28., BLUE);
        }
    }
    rows(|west, z, n| {
        for j in 0..n {
            let x = west + (j as f32 + 0.5) * PITCH;
            let point = |v| mid + field(pt(x, v)) * k;
            for (inset, width, color) in [(0., PITCH, 0x55a3c3), (5.6, 10.97, BLUE)] {
                let (a, b) = (point(z + inset), point(z + ROW - inset));
                draw_line(a.x, a.y, b.x, b.y, width * k, c(color));
            }
        }
    });
}

// Local coordinates share the track's rotation, including the football goals.
pub(crate) fn pitch(s: &mut Scene) {
    for i in 0..24 {
        let z = (i as f32 - 11.5) * 4.375;
        s.floor(
            0.,
            z,
            64.,
            4.377,
            0.062,
            if i % 2 == 0 { 0x3d7748 } else { 0x50884d },
        );
    }
    rectangle(s, 0., 0., 64., 105., 0.068);
    s.floor(0., 0., 64., 0.14, 0.072, PAINT);
    for i in 0..48 {
        let at = |i, d| xyz(Vec2::from_angle(i as f32 * TAU / 48.) * d, 0.073);
        s.face(
            [at(i, 9.08), at(i, 9.22), at(i + 1, 9.22), at(i + 1, 9.08)],
            c(PAINT),
        );
    }
    for k in [-1., 1.] {
        rectangle(s, 0., 44.25 * k, 40.32, 16.5, 0.071);
        rectangle(s, 0., 49.75 * k, 18.32, 5.5, 0.074);
        s.oval(0., 0.075, k * 41.5, 0.16, 0.16, PAINT);
        let z = k * 52.5;
        let a = Vec3::X * 3.66;
        let b = vec3(0., 0.09, z + k * 1.96);
        let t = vec3(0., 2.43, z + k * 0.88);
        for v in [a, -a] {
            s.cube(v.x, 1.22, z, 0.12, 2.44, 0.12, PAINT);
            s.rod(b + v, t + v, 0.045, 0.045, PAINT, 6);
            s.cube(v.x, 2.43, z + k * 0.44, 0.095, 0.095, 0.88, PAINT);
            s.quad(
                [b + v, t + v, vec3(v.x, 2.43, z), vec3(v.x, 0.09, z)],
                c(PAINT),
                27.,
            );
        }
        s.cube(0., 2.44, z, 7.44, 0.12, 0.12, PAINT);
        s.quad([b - a, b + a, t + a, t - a], c(PAINT), 27.);
        s.quad(
            [t - a, t + a, vec3(3.66, 2.43, z), vec3(-3.66, 2.43, z)],
            c(PAINT),
            27.,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn south_block_has_a_recess_and_an_unbroken_cross_aisle() {
        let s = world();
        let solids = s.solids.as_ref().unwrap();
        // Check both collision systems at the two returns of the step.
        for p in [pt(-405., 380.), pt(-372., 385.), pt(-345., 391.)] {
            assert!(!clear(&s.walls, p, 0.25), "missing fence at {p:?}");
            assert!(
                solids
                    .iter()
                    .any(|b| b.gap(p) < 0.15 && b.top >= 3.95 && b.base <= 0.1)
            );
        }
        // No invisible extension of the west enclosure down to the road.
        for p in [pt(-405., 391.), pt(-424., 386.), pt(-375., 383.)] {
            assert!(clear(&s.walls, p, 0.54), "old return at {p:?}");
        }
        // Follow the aisle between the back-to-back hoop bases and both nets.
        let crossing: Vec<_> = solids
            .iter()
            .filter(|b| b.top > 0.2 && b.base < 1.9 && b.gap(pt(-342.5, 360.)) < 85.)
            .collect();
        for i in 0..=668 {
            let p = pt(-426. + i as f32 * 0.25, 360.);
            assert!(clear(&s.walls, p, 0.48), "crossing fence at {p:?}");
            assert!(
                !crossing.iter().any(|b| b.gap(p) < 0.48),
                "blocked at {p:?}"
            );
        }
        for i in 0..=148 {
            let p = pt(-398.5, 379. + i as f32 * 0.125);
            assert!(clear(&s.walls, p, 0.7), "south approach at {p:?}");
        }
    }
    #[test]
    fn north_walk_and_l_shaped_roof_are_separate() {
        let s = world();
        for j in 0..=64 {
            let p = field(pt(NORTH_START + j as f32 * 0.5, NORTH_WALK));
            assert!(clear(&s.walls, p, 0.5), "north walk at {p:?}");
        }
        assert!(clear(&s.walls, field(pt(-66., -63.)), 0.5));
        for (x, z, _, _) in WINGS {
            assert!(!clear(&s.walls, field(pt(x, z)), 0.5));
        }
    }
    #[test]
    fn north_gate_opens_only_onto_the_apron() {
        let s = world();
        for j in -12..=24 {
            let x = APRON + j as f32 * 0.25;
            assert!(clear(&s.walls, field(pt(x, NORTH_WALK)), 0.85));
        }
        for sign in [-1., 1.] {
            for (x, z) in [
                (APRON, NORTH_WALK + sign * GATE_HALF),
                (APRON + 0.81, NORTH_WALK + sign * (GATE_HALF - 0.22)),
                (APRON - 8., NORTH_WALK + sign * 2.64),
                (APRON, NORTH_WALK + sign * 3.2),
            ] {
                let p = field(pt(x, z));
                assert!(!clear(&s.walls, p, 0.15), "missing collision at {p:?}");
                assert!(
                    s.solids
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|b| b.gap(p) < 0.12 && b.top > 0.7 && b.base < 0.12)
                );
            }
        }
        assert!(!clear(&s.walls, field(pt(APRON + 5., TOP)), 0.22));
    }
    #[test]
    fn west_entrances_reach_all_three_tennis_aprons() {
        let s = world();
        let mut count = 0;
        rows(|x, z, n| {
            for j in 0..=(approach_length(n) * 2.) as i32 {
                let p = field(pt(x - j as f32 * 0.5, west_entry(z, n)));
                assert!(clear(&s.walls, p, 0.46), "link to street at {p:?}");
            }
            for i in 0..=26 {
                let p = field(pt(x - 10. + i as f32 * 0.5, west_entry(z, n)));
                assert!(clear(&s.walls, p, 0.46), "west approach at {p:?}");
            }
            for j in -6..=6 {
                let p = field(pt(EAST + j as f32 * 0.25, inner_entry(z)));
                assert!(clear(&s.walls, p, 0.46), "track passage at {p:?}");
            }
            if n < 4 {
                assert!(west_entry(z, n) > z + ROW - 5.);
                assert!(!clear(&s.walls, field(pt(x, z + 9.)), 0.35));
            }
            if n > 2 {
                let spine = EAST - 2. * PITCH;
                assert!(!clear(&s.walls, field(pt(spine, z + 5.)), 0.35));
                for dx in [-1., 0., 1.] {
                    assert!(clear(&s.walls, field(pt(spine + dx, inner_entry(z))), 0.46));
                }
            }
            count += n;
        });
        assert_eq!(count, 9);
        assert_eq!(BASKET.len() * COURT_ROWS.len(), 12);
    }
}

#[cfg(test)]
mod tennis_details_tests {
    use super::*;

    #[test]
    fn tennis_strap_is_50mm_wide_and_preserves_collision() {
        let mut s = Scene {
            solids: Some(Vec::new()),
            ..Default::default()
        };
        tennis_strap(&mut s, 2., 3., 1.02);
        let vertices = s
            .parts
            .iter()
            .flat_map(|part| &part.vertices)
            .collect::<Vec<_>>();
        assert_eq!(vertices.len(), 8);
        assert!(vertices.iter().all(|v| (v.position.x - 2.).abs() <= 0.02501
            && v.position.y <= 1.02
            && v.position.y >= 0.025));
        assert!(s.solids.unwrap().is_empty());
        assert!(s.walls.is_empty());
    }
    #[test]
    fn tennis_baseline_marks_are_centered_and_inside_the_paint() {
        let x = 12.5;
        let z = -3.7;
        let [a, b] = tennis_marks(x, z);
        assert_eq!(a.x, b.x);
        assert_eq!(a.x, x);
        assert!(((a.y + b.y) * 0.5 - z).abs() < 1e-5);
        for p in [a, b] {
            let distance = (p.y - z).abs();
            assert!((distance + 0.05 - (23.77 * 0.5 - 0.039)).abs() < 1e-5);
        }
        let mut scene = Scene {
            solids: Some(Vec::new()),
            ..Default::default()
        };
        tennis_centre_marks(&mut scene, x, z);
        assert_eq!(
            scene
                .parts
                .iter()
                .map(|p| p.vertices.len() / 4)
                .sum::<usize>(),
            2
        );
        assert!(scene.solids.unwrap().is_empty());
    }
}
