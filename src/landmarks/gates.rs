//! Three distinct street entrances. Local +Z points towards the street,
//! +X to the right of a visitor looking in. References and limits in docs/GATES.md.
use super::*;
use zhiyuan::PLACES;

const STEEL: u32 = 0xbec6c8;
const FRAME: u32 = 0x36434a;
const GOLD: u32 = 0xffd474;
const WHITE: u32 = 0xf5f0dc;
const BLUE: u32 = 0x236598;

fn footprint(s: &mut Scene, x: f32, z: f32, w: f32, d: f32) {
    let p = s.origin.xz() + Vec2::from_angle(s.yaw).rotate(pt(x, z));
    s.oriented_wall(p, s.yaw, w, d);
}

fn gilt(s: &mut Scene, text: &str, p: Vec3, w: f32, h: f32) {
    // Reuse one alpha mask for the recessed shadow and raised gold face.
    s.lettering(text, p + vec3(0.025, -0.039, 0.), w, h, 0x593b22);
    s.lettering(text, p + Vec3::Z * 0.023, w, h, GOLD);
}

fn booth(s: &mut Scene, x: f32) {
    // A single axis-aligned box around the diagonal booth intrudes into
    // the driving lane. Keep the map slices close to the physical island.
    for i in 0..8 {
        footprint(s, x, (i as f32 - 3.5) * 0.57, 1.94, 0.57);
    }
    s.cube(x, 0.114, 0., 1.94, 0.23, 4.56, 0x686967);
    for i in -4..=4 {
        s.cube(
            x + i as f32 * 0.21,
            0.132,
            2.29,
            0.115,
            0.19,
            0.04,
            0xfac342,
        );
    }
    s.cube(x, 0.59, -0.48, 1.69, 0.76, 2.38, 0x828e93);
    s.cube(x, 1.73, -0.48, 1.62, 1.55, 2.31, 0x2c495b);
    for side in [-1., 1.] {
        for z in [-1.64, -0.48, 0.68] {
            s.cube(x + side * 0.82, 1.46, z, 0.09, 2.48, 0.09, STEEL);
        }
    }
    for y in [0.97, 2.19, 2.43] {
        s.cube(x, y, -0.48, 1.74, 0.078, 2.41, FRAME);
    }
    s.cube(x, 2.62, -0.48, 2.04, 0.22, 2.78, 0x4795ad);
    s.cube(x, 2.76, -0.48, 2.1, 0.09, 2.82, STEEL);
    s.cube(x, 1.08, 1.18, 0.44, 1.76, 0.4, BLUE);
    s.cube(x, 1.66, 1.394, 0.34, 0.32, 0.046, 0x182d39);
    let b = x - x.signum() * 0.5;
    s.cube(b, 0.8, 1.73, 0.39, 1.2, 0.46, 0xffa82b);
    s.cube(b, 1.22, 1.73, 0.44, 0.09, 0.51, FRAME);
    // Barriers stay raised in a free-roaming campus.
    s.cube(b, 2.9, 1.98, 0.08, 3.53, 0.074, WHITE);
    for y in [1.7, 2.6, 3.5, 4.4] {
        s.cube(b, y, 1.98, 0.091, 0.34, 0.087, 0xcd4337);
    }
}

fn pedestrian_entry(s: &mut Scene, x: f32) {
    s.floor(x, 0., 8.8, 23., 0.044, 0xcac9bf);
    for k in [-1., 1.] {
        let end = x + k * 3.56;
        for z in [-1.89, 1.89] {
            footprint(s, end, z, 0.22, 0.22);
            s.cube(end, 1.55, z, 0.22, 3.1, 0.22, FRAME);
        }
        s.cube(end, 1.53, 0., 0.14, 3.06, 1.48, 0x8d9c9f);
        footprint(s, end, 0., 0.14, 1.48);
    }
    s.cube(x, 3.19, 0., 7.68, 0.35, 4.39, FRAME);
    s.cube(x, 3.39, 0., 7.79, 0.07, 4.48, STEEL);
    s.cube(x, 3., 0., 7., 0.04, 4.18, 0xe0e1dc);
    s.lettering("入 口", vec3(x, 3.18, 2.22), 1.16, 0.38, GOLD);
    for i in -2..=2 {
        let px = x + i as f32 * 1.42;
        footprint(s, px, 0., 0.27, 1.39);
        s.cube(px, 0.54, 0., 0.27, 1.02, 1.39, STEEL);
        s.cube(px, 0.58, 0.699, 0.21, 0.87, 0.03, BLUE);
        s.cube(px, 1.05, 0., 0.29, 0.072, 1.4, FRAME);
        s.cube(px, 1.25, 0.29, 0.046, 0.42, 0.05, STEEL);
        s.cube(px, 1.43, 0.29, 0.175, 0.24, 0.066, 0x19282d);
        s.cube(px, 1.443, 0.33, 0.129, 0.18, 0.02, 0x5c909a);
    }
}

// Low white loops along the front of the planted bed. One continuous
// collider, with the fine wire drawn separately from the navigation mesh.
fn loops(s: &mut Scene, x: f32, z: f32, count: i32) {
    let w = count as f32 * 0.32;
    footprint(s, x, z, w, 0.075);
    s.collider(vec3(x, 0.48, z), vec3(w, 0.86, 0.075));
    s.cube(x, 0.13, z, w, 0.046, 0.045, WHITE);
    for i in 0..count {
        let px = x - w * 0.5 + (i as f32 + 0.5) * 0.32;
        for k in [-1., 1.] {
            s.cube(px + k * 0.132, 0.45, z, 0.021, 0.65, 0.023, WHITE);
        }
        let v = |j: i32, r| {
            let a = j as f32 * PI / 5.;
            vec3(px + r * a.cos(), 0.775 + r * a.sin(), z)
        };
        for j in 0..5 {
            s.face(
                [v(j, 0.12), v(j, 0.145), v(j + 1, 0.145), v(j + 1, 0.12)],
                c(WHITE),
            );
        }
    }
    for k in 0..=3 {
        let px = x + (k as f32 / 3. - 0.5) * w;
        s.cube(px, 0.097, z, 0.21, 0.106, 0.39, FRAME);
        s.cube(px, 0.51, z, 0.05, 0.81, 0.05, WHITE);
    }
}

fn name_wall(s: &mut Scene) {
    let x = 15.7;
    footprint(s, x, 0., 12., 1.14);
    s.cube(x, 0.28, 0., 12., 0.56, 1.14, 0x514c48);
    s.cube(x, 1.72, -0.2, 11.95, 2.54, 0.7, 0x9b9389);
    // Raked granite. The courses and their side returns follow the same incline.
    let v = |u, h| vec3(x + u, h, 0.68 - 0.162 * h);
    for k in [-1., 1.] {
        let bottom = v(6. * k, 0.45);
        let top = v(6. * k, 3.);
        s.face(
            [bottom, top, top.with_z(-0.55), bottom.with_z(-0.55)],
            c(0x968d82),
        );
    }
    s.face(
        [
            v(-6., 3.),
            v(6., 3.),
            vec3(x + 6., 3., -0.55),
            vec3(x - 6., 3., -0.55),
        ],
        c(0xddd6c5),
    );
    for i in 0..14 {
        let a = -6. + 12. * i as f32 / 14.;
        let b = a + 12. / 14.;
        for j in 0..3 {
            let y = 0.45 + j as f32 * 0.85;
            let stone = [0xc3b9a9, 0xcabfb1, 0xc6bdaf][(i + j * 2) % 3];
            s.face([v(a, y), v(b, y), v(b, y + 0.85), v(a, y + 0.85)], c(stone));
            let line = |u, h| v(u, h) + Vec3::Z * 0.005;
            s.face(
                [
                    line(a, y),
                    line(a + 0.014, y),
                    line(a + 0.014, y + 0.85),
                    line(a, y + 0.85),
                ],
                c(0x938a80),
            );
            s.face(
                [
                    line(a, y),
                    line(b, y),
                    line(b, y + 0.014),
                    line(a, y + 0.014),
                ],
                c(0x938a80),
            );
        }
    }
    for (i, g) in ["武", "汉", "理", "工", "大", "学"].iter().enumerate() {
        gilt(
            s,
            g,
            vec3(x + (i as f32 - 2.5) * 1.67, 2.04, 0.532),
            1.53,
            1.87,
        );
    }
    // Folded sliding gate at the end of the wall.
    footprint(s, 9.12, 0., 1.15, 0.7);
    for i in 0..9 {
        let px = 8.59 + i as f32 * 0.126;
        s.cube(px, 1.11, 0., 0.089, 1.85, 0.64, STEEL);
        if i % 2 == 0 {
            s.cube(px, 0.148, 0., 0.106, 0.19, 0.65, FRAME);
        }
    }
    s.cube(8.57, 1.58, 0.34, 0.29, 0.56, 0.08, FRAME);
    footprint(s, 16., 2.03, 12.48, 2.94);
    s.cube(16., 0.156, 2.03, 12.48, 0.27, 2.94, 0xb5afa2);
    for (row, z, h, colors) in [
        (0, 1.34, 1.29, [0x65323a, 0x6f3739, 0x733e42]),
        (1, 2.63, 0.91, [0x45642a, 0x547639, 0x516e2c]),
    ] {
        for i in 0..16 {
            let px = 10.3 + 0.76 * i as f32;
            let height = h + ((i * 7 + row) % 5) as f32 * 0.014;
            s.cube(
                px,
                height * 0.5,
                z,
                0.765,
                height,
                1.27,
                colors[(i + row) % 3],
            );
            s.ball(
                vec3(px, height - 0.065, z),
                vec3(0.51, 0.13, 0.66),
                colors[(i * 2 + row) % 3],
            );
        }
    }
    loops(s, 16., 3.68, 39);
    let (origin, yaw) = (s.origin, s.yaw);
    s.origin += xyz(Vec2::from_angle(yaw).rotate(pt(9.76, 2.08)), 0.);
    s.yaw += PI * 0.5;
    loops(s, 0., 0., 10);
    s.yaw = yaw;
    s.origin = origin;
}

fn yellow_box(s: &mut Scene) {
    // Clip both families of diagonals to the same rectangle.
    let (w, d) = (38., 8.);
    for z in [8., 16.] {
        s.floor(4., z, w, 0.126, 0.053, 0xeaba49);
    }
    for x in [-15., 23.] {
        s.floor(x, 12., 0.126, d, 0.053, 0xeaba49);
    }
    for k in [-1., 1.] {
        for j in -2..13 {
            let x = 3. * j as f32;
            let a = (-x).max(0.);
            let b = (w - x).min(d);
            let p = |t, dx| vec3(x + t - 15. + dx, 0.052, 12. + k * (t - 4.));
            s.face(
                [p(a, -0.073), p(a, 0.073), p(b, 0.073), p(b, -0.073)],
                c(0xeaba49),
            );
        }
    }
}

fn xiongchu(s: &mut Scene) {
    let outward = (GATE - pt(359., -323.)).normalize();
    s.origin = xyz(GATE, 0.);
    s.yaw = (-outward.x).atan2(outward.y);
    s.floor(4., 9.6, 38.4, 14., 0.036, 0x53565a);
    s.floor(15.5, -0.5, 15., 6.4, 0.038, 0x676863);
    yellow_box(s);
    for x in [-6., -2., 2., 6.] {
        s.floor(x, 3.91, 0.125, 7.96, 0.049, WHITE);
    }
    for (x, k) in [(-4., 1.), (4., -1.)] {
        s.floor(x, 5., 0.21, 2.42, 0.051, WHITE);
        let a = vec3(x, 0.051, 5. + 1.2 * k);
        s.face(
            [
                a + vec3(-0.56, 0., 0.),
                a + vec3(0., 0., k),
                a + vec3(0.56, 0., 0.),
                a,
            ],
            c(WHITE),
        );
    }
    for x in [-7.65, 7.65] {
        booth(s, x);
    }
    pedestrian_entry(s, -12.75);
    name_wall(s);
    // White split lines continue into the approach from the roundabout.
    for x in [-6., -2., 2., 6.] {
        s.floor(x, -5.8, 0.11, 11.6, 0.049, WHITE);
    }
    let side = -outward.perp();
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
    for (i, (x, z)) in [
        (12.6, -6.5),
        (17.6, -8.),
        (22.8, -5.),
        (-18.9, -4.1),
        (-18.8, -10.8),
    ]
    .into_iter()
    .enumerate()
    {
        let p = GATE + side * x + outward * z;
        s.scaled_tree(p.x, p.y, i as i32 + 1, 0.76);
    }
}

// The two adjoining pieces have different roof lines. Keep the clipped
// faces solid up to the angled crowns, including the view from campus.
fn stone_cap(s: &mut Scene, left: Vec3, right: Vec3, h: f32, depth: f32) {
    let a = left.with_y(h);
    let b = right.with_y(h);
    let back = Vec3::Z * depth;
    s.face([a, b, right, left], c(0xb9b7b4));
    s.face([b - back, a - back, left - back, right - back], c(0xaaa8a5));
    s.face([a - back, a, left, left - back], c(0x989895));
    s.face([b, b - back, right - back, right], c(0x8f8f8f));
    s.face([left, right, right - back, left - back], c(0xd5d3cf));
}

fn wenhui_east(s: &mut Scene) {
    s.origin = xyz(PLACES[36].center, 0.);
    s.yaw = -PI * 0.5;
    let x = 9.72;
    let stone = 0xcac8c6;
    // The door foundation and apron stop short of the traffic lanes.
    s.cube(7.08, 0.075, 0., 2.06, 0.15, 5.1, 0xb7b5ae);
    for side in [-1., 1.] {
        s.cube(7.08, 0.047, 2.87 * side, 2.06, 0.094, 0.64, 0xa4a29f);
        s.cube(7.08, 0.113, 2.48 * side, 2.06, 0.092, 0.12, 0xe3dfd4);
    }
    s.cube(11.19, 0.083, 0., 6.14, 0.166, 3.06, 0xa4a29f);
    s.cube(11.19, 0.19, 0., 5.82, 0.104, 2.72, 0x858584);
    footprint(s, x, 0., 2.56, 1.78);
    // A series of shallow reveals breaks the outer edge of the tall pier.
    s.cube(x - 0.095, 4.65, 0., 2.37, 9.3, 1.78, stone);
    s.cube(x + 1.185, 2.07, 0., 0.19, 4.14, 1.78, stone);
    s.cube(x + 1.185, 8.64, 0., 0.19, 1.32, 1.78, stone);
    let l = x - 1.28;
    let r = x + 1.28;
    s.cube(x - 0.24, 9.68, 0., 2.08, 0.76, 1.78, stone);
    stone_cap(
        s,
        vec3(r - 0.48, 10.06, 0.89),
        vec3(r, 9.3, 0.89),
        9.3,
        1.78,
    );
    for i in 1..10 {
        let y = 0.3 + i as f32 * 0.96;
        s.cube(x, y, 0., 2.569, 0.017, 1.792, 0x777679);
        if (4..8).contains(&i) {
            let v = |dx, dy| vec3(r + dx, y + dy, 0.89);
            for (a, b) in [(v(0., 0.), v(-0.15, 0.34)), (v(-0.15, 0.34), v(0., 0.96))] {
                let c1 = a.with_x(r - 0.19);
                let d1 = b.with_x(r - 0.19);
                let back = Vec3::Z * 1.78;
                s.face([c1, a, b, d1], c(0xb9b7b4));
                s.face([d1 - back, b - back, a - back, c1 - back], c(0xa7a39c));
                s.face([a, a - back, b - back, b], c(0x888681));
            }
        }
    }
    s.cube(l + 0.38, 1.24, 0.912, 0.76, 2., 0.07, 0xb3b1af);
    // Round crest mount. No local seal artwork is embedded in the mesh.
    let center = vec3(x - 0.17, 9.19, 0.918);
    for (dz, radius, tint) in [
        (0., 0.523, 0x555362),
        (0.025, 0.486, 0xb7b6bb),
        (0.048, 0.445, 0x4c506b),
        (0.066, 0.342, 0xb7b6bb),
    ] {
        s.ball(center + Vec3::Z * dz, vec3(radius, radius, 0.024), tint);
    }
    for (i, g) in ["武", "汉", "理", "工", "大", "学"].iter().enumerate() {
        gilt(
            s,
            g,
            vec3(x - 0.19, 8.036 - 0.763 * i as f32, 0.935),
            0.845,
            1.06,
        );
    }
    // Recessed join and lower return on the dining-hall side.
    footprint(s, 12.15, 0.24, 2.98, 1.98);
    s.cube(11.045, 1.5, 0.7, 0.51, 2.98, 0.45, FRAME);
    s.cube(12.39, 2., 0.22, 2.6, 4., 1.98, stone);
    stone_cap(s, vec3(11.09, 4., 1.21), vec3(13.69, 6.9, 1.21), 4., 1.98);
    for y in [0.46, 1.83, 2.97] {
        s.cube(12.39, y, 0.22, 2.612, 0.016, 1.994, 0x777679);
    }
    for y in [5.74, 5.99, 6.24] {
        let w = (6.81 - y) * 2.6 / 2.9;
        s.cube(13.69 - w * 0.5, y, 0.22, w + 0.008, 0.098, 1.993, FRAME);
    }
    for (name, y) in [("南湖校区", 1.46), ("文荟东门", 0.84)] {
        gilt(s, name, vec3(12.39, y, 1.249), 2.32, 0.66);
    }
    // Stop at the cross path to Yueyuan. The fence is independent of the
    // campus-name marker and does not run through the dining entrance.
    footprint(s, 17.6, 0., 7.8, 0.18);
    s.cube(17.6, 0.175, 0., 7.8, 0.31, 0.39, 0x858583);
    for y in [0.46, 1.69, 1.89] {
        s.cube(17.6, y, 0., 7.8, 0.065, 0.105, 0x25282c);
    }
    for i in 0..=40 {
        let post = i % 10 == 0;
        let w = if post { 0.108 } else { 0.035 };
        s.cube(
            13.7 + i as f32 * 0.195,
            1.15,
            0.,
            w,
            if post { 1.94 } else { 1.7 },
            w,
            0x24292e,
        );
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

// The square building across Wenhui Street has a much wider overhang
// than its upper storey. The inscription on its belt is unresolved.
fn east_corner(s: &mut Scene) {
    s.origin = xyz(PLACES[36].center + pt(-9., 20.), 0.);
    let stone = 0xbfbebe;
    let dark = 0x283f49;
    footprint(s, 0., 0., 6.4, 6.4);
    // The paved corner connects to the crossing. Keep the road-facing
    // approach open, with the railings returning down the side street.
    s.floor(2.8, -5.3, 16.6, 19.6, 0.032, 0xa09e98);
    s.floor(7.1, 9.9, 8., 11., 0.032, 0xa09e98);
    s.floor(0., 0., 7.52, 7.52, 0.039, 0xb8b7b4);
    s.yaw = PI * 0.5;
    for i in 1..=4 {
        let x = 3.2 + i as f32 * 3.;
        pier(s, x, -3.18);
        railing(s, x - 1.6, -3.18, 2.77, 0.49);
    }
    s.yaw = 0.;
    s.cube(0., 0.33, 0., 6.58, 0.66, 6.58, 0x646467);
    s.cube(0., 4.03, 0., 6.4, 6.74, 6.4, stone);
    for i in 1..=7 {
        s.cube(
            0.,
            0.66 + i as f32 * 0.84,
            0.,
            6.414,
            0.018,
            6.414,
            0x8a8b8b,
        );
    }
    for (y, w, h, t) in [
        (6.43, 6.58, 0.14, 0x888988),
        (7.38, 6.84, 0.17, 0xd2d1cd),
        (7.52, 6.17, 0.13, FRAME),
        (8.58, 5.92, 2.04, stone),
        (9.63, 7.98, 0.16, FRAME),
        (9.78, 8.14, 0.16, 0xc1bfbc),
    ] {
        s.cube(0., y, 0., w, h, w, t);
    }
    // North-facing tall window. The shorter slots on the side are split
    // by a projecting hood, below the corner glazing of the upper room.
    s.cube(0., 3.48, -3.24, 2.18, 5.72, 0.11, dark);
    for i in -2..=2 {
        s.cube(i as f32 * 0.52, 3.48, -3.31, 0.054, 5.72, 0.054, FRAME);
    }
    for i in 0..=6 {
        s.cube(0., 0.64 + i as f32 * 0.94, -3.31, 2.15, 0.055, 0.054, FRAME);
    }
    for y in [1.67, 4.93] {
        s.cube(3.24, y, 0., 0.11, 2.28, 1.96, dark);
        for z in [-0.94, 0., 0.94] {
            s.cube(3.31, y, z, 0.054, 2.29, 0.064, FRAME);
        }
        s.cube(3.31, y + 0.44, 0., 0.054, 0.061, 1.93, FRAME);
    }
    s.cube(3.71, 3.13, 0., 1.2, 0.25, 3.96, 0x979693);
    s.cube(3.76, 3.3, 0., 1.28, 0.1, 4.08, 0xd5d3cf);
    for k in [-1., 1.] {
        s.cube(k * 2.97, 8.71, 0., 0.07, 1.53, 4.76, dark);
        s.cube(0., 8.71, k * 2.97, 4.76, 1.53, 0.07, dark);
        for i in -3..=3 {
            let a = i as f32 * 0.78;
            s.cube(k * 3.02, 8.71, a, 0.06, 1.54, 0.08, 0x898a8c);
            s.cube(a, 8.71, k * 3.02, 0.08, 1.54, 0.06, 0x898a8c);
        }
    }
    s.origin = Vec3::ZERO;
    for (i, z) in [119.5, 125.6].into_iter().enumerate() {
        if clear(&s.walls, pt(408., z), 1.27) {
            s.scaled_tree(408., z, 2 + i as i32, 0.87);
        }
    }
}

// Short masonry returns and black vertical bars. Use continuous physical
// strips for the railings so the fine spacing is independent of player radius.
fn railing(s: &mut Scene, x: f32, z: f32, w: f32, base: f32) {
    footprint(s, x, z, w, 0.25);
    s.collider(vec3(x, 1., z), vec3(w, 2., 0.12));
    if base > 0. {
        s.cube(x, base * 0.5, z, w, base, 0.32, 0x999a98);
        s.cube(x, base, z, w, 0.075, 0.38, 0xd4d3cb);
        for j in 0..4 {
            let dx = x + (j as f32 - 1.5) * w * 0.25;
            s.cube(
                dx,
                base * 0.5,
                z,
                w * 0.25 - 0.018,
                base - 0.054,
                0.345,
                0xadadab,
            );
        }
    }
    let metal = 0x262c2c;
    for y in [base + 0.12, 1.71, 1.92] {
        s.cube(x, y, z, w, 0.049, 0.073, metal);
    }
    let n = (w / 0.174).round() as usize;
    for j in 0..n {
        let u = x + w * ((j as f32 + 0.5) / n as f32 - 0.5);
        let h = 2.06 - base;
        s.cube(u, base + h * 0.5, z, 0.034, h, 0.038, metal);
    }
}

fn pier(s: &mut Scene, x: f32, z: f32) {
    footprint(s, x, z, 0.57, 0.57);
    s.cube(x, 1.16, z, 0.57, 2.32, 0.57, 0xb5b7b7);
    for j in 1..8 {
        s.cube(x, 0.26 * j as f32, z, 0.582, 0.019, 0.582, 0x919494);
    }
    for (y, w, h, t) in [
        (2.32, 0.63, 0.12, 0xd6d4ce),
        (2.5, 0.47, 0.24, FRAME),
        (2.66, 0.68, 0.09, 0xc5c6c4),
        (2.74, 0.46, 0.08, 0xaaa9a7),
    ] {
        s.cube(x, y, z, w, h, w, t);
    }
}

fn west_name_wall(s: &mut Scene) {
    // Face the side street on the south bank. The diagonal road begins
    // at (-516,110.7); its junction and both campus lanes stay open.
    s.origin = vec3(-509., 0., 115.);
    s.yaw = PI * 0.5;
    for x in [0., 3.12, 6.24, 14.8, 17.92] {
        pier(s, x, 0.);
    }
    railing(s, 1.56, 0., 2.66, 0.51);
    railing(s, 4.68, 0., 2.66, 0.);
    railing(s, 16.36, 0., 2.66, 0.51);
    let x = 10.52;
    footprint(s, x, 0., 8.02, 0.5);
    s.cube(x, 0.27, 0., 8.06, 0.54, 0.52, 0x888b8a);
    s.cube(x, 1.36, 0., 8.04, 1.74, 0.4, 0x909393);
    for i in 0..8 {
        let u = x + i as f32 - 3.5;
        s.cube(
            u,
            1.36,
            0.,
            0.99,
            1.71,
            0.424,
            [0xc5c5c0, 0xcac9c5, 0xc2c3c2][i % 3],
        );
        s.cube(u, 0.26, 0., 0.984, 0.47, 0.54, 0xa1a19e);
    }
    s.cube(x, 2.25, 0., 8.04, 0.08, 0.47, 0xd6d4cb);
    for (i, g) in ["武", "汉", "理", "工", "大", "学"].iter().enumerate() {
        gilt(
            s,
            g,
            vec3(x + (i as f32 - 2.5) * 1.23, 1.56, 0.24),
            1.15,
            1.28,
        );
    }
    gilt(
        s,
        "WUHAN UNIVERSITY OF TECHNOLOGY",
        vec3(x, 0.812, 0.24),
        7.28,
        0.39,
    );
    s.yaw = 0.;
    for i in 0..5 {
        let end = (i + 1) as f32 * 3.1;
        pier(s, end, 0.);
        railing(s, end - 1.55, 0., 2.64, 0.51);
    }
    s.origin = Vec3::ZERO;
    // The planted side of the fence is on campus.
    for (i, x) in [-506.6, -501.6, -495.8].into_iter().enumerate() {
        if clear(&s.walls, pt(x, 117.7), 1.25) {
            s.scaled_tree(x, 117.7, 2 + i as i32, 0.82);
        }
    }
}

fn wenhui_west(s: &mut Scene) {
    west_name_wall(s);
    // The long light strip lies ALONG the edge of the forecourt. It does
    // not span the campus lane or stand on the tunnel parapet.
    let p = PLACES[38].center;
    let x = p.x - 10.3;
    // The apron widens towards the walkway by the supermarket.
    s.face(
        [
            vec3(-489., 0.013, 65.7),
            vec3(-421., 0.013, 54.1),
            vec3(-421., 0.013, 77.8),
            vec3(-484., 0.013, 77.8),
        ],
        c(0x92918c),
    );
    let z = p.y - 9.;
    // Leave breaks at the diagonal approach and beside the parking row.
    for (a, b) in [
        (-528., -505.),
        (-490., -474.),
        (-469., -454.),
        (-434., -421.),
    ] {
        let mid = (a + b) * 0.5;
        s.cube(mid, 0.076, 81.28, b - a, 0.148, 0.25, 0xbab7af);
        s.floor(mid, 81.59, b - a, 0.35, 0.043, 0x858580);
        let count = ((b - a) / 1.16).ceil() as i32;
        for j in 1..count {
            s.floor(
                a + j as f32 * (b - a) / count as f32,
                81.28,
                0.019,
                0.25,
                0.153,
                0x787976,
            );
        }
    }
    s.floor(x, z, 28., 6.9, 0.032, 0xb9b5ab);
    s.floor(x, z, 17., 4.4, 0.041, 0x999994);
    // Glazed shopfront and dark continuous fascia under the pale eaves.
    // Keep the pedestrian strip unobstructed in front of the columns.
    s.wall(x, z - 2.87, 15.92, 3.46);
    s.cube(x, 1.45, z - 2.87, 15.92, 2.9, 3.46, 0xbdb7a7);
    for i in -2..2 {
        let u = x + (i as f32 + 0.5) * 3.89;
        s.cube(u, 1.21, z - 1.1, 3.54, 2.27, 0.11, 0x334b53);
        for j in [-1., 0., 1.] {
            s.cube(u + j * 0.89, 1.19, z - 1.03, 0.05, 2.27, 0.06, 0x90989b);
        }
        s.cube(u, 1.95, z - 1.03, 3.55, 0.05, 0.06, FRAME);
    }
    s.cube(x, 2.59, z - 0.87, 15.93, 0.49, 0.49, 0x342f2e);
    for i in 0..=5 {
        let end = x - 7.8 + i as f32 * 3.12;
        pier(s, end, 81.26);
        if i > 0 {
            railing(s, end - 1.56, 81.26, 2.66, 0.49);
        }
    }
    s.cube(x, 2.91, z, 16., 0.15, 2.73, 0xbab6aa);
    s.cube(x, 3.02, z, 16.13, 0.093, 2.83, 0xe2ded1);
    for k in [-1., 1.] {
        s.cube(x, 2.79, z + k * 1.24, 15.93, 0.15, 0.13, FRAME);
        s.cube(x + k * 7.81, 2.79, z, 0.13, 0.15, 2.48, FRAME);
    }
    for i in -2..=2 {
        let a = x + i as f32 * 3.89;
        s.cube(a, 1.44, z - 1.05, 0.14, 2.85, 0.14, FRAME);
        s.cube(a, 2.71, z, 0.11, 0.14, 2.64, FRAME);
        s.wall(a, z - 1.05, 0.14, 0.14);
    }
    for (i, (dx, dz)) in [
        (-25., -10.),
        (-19., -11.4),
        (-13.2, -14.4),
        (-4., -14.1),
        (13., -16.2),
    ]
    .into_iter()
    .enumerate()
    {
        let q = p + pt(dx, dz);
        if clear(&s.walls, q, 1.25) {
            s.scaled_tree(q.x, q.y, 3 + i as i32, 0.76);
        }
    }
    // Keep the path between the roof and the curb open to the supermarket.
    {
        let a = x - 10.68;
        s.cube(a, 0.122, z - 1.35, 4.76, 0.24, 2.82, 0x98968e);
        s.cube(a, 0.253, z - 1.35, 4.49, 0.03, 2.54, 0x757f43);
        for i in -2..=2 {
            s.ball(
                vec3(a + i as f32 * 0.84, 0.56, z - 1.35),
                vec3(0.78, 0.49, 1.13),
                if i % 2 == 0 { 0x4c692f } else { 0x657839 },
            );
        }
        s.wall(a, z - 1.35, 4.48, 2.54);
        s.collider(vec3(a, 0.51, z - 1.35), vec3(4.48, 0.91, 2.54));
    }
}

pub(crate) fn build(s: &mut Scene) {
    xiongchu(s);
    wenhui_east(s);
    east_corner(s);
    wenhui_west(s);
}
