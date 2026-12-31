//! Details visible from the square and the two approach roads. See docs/BOXUE.md.
use super::*;

// Thin stone joints follow the actual end plane, including the returns.
// They don't add hundreds of little obstacles to the pedestrian map.
pub(super) fn joints(s: &mut Scene, center: Vec3, width: Vec3, height: f32, color: u32) {
    let up = height * Vec3::Y;
    let corner = center - (width + up) * 0.5;
    for (a, b, spacing) in [(width, up, 1.36), (up, width, 0.93)] {
        let count = (a.length() / spacing).round() as i32;
        let stroke = a.normalize() * 0.028;
        for i in 1..count {
            let p = corner + a * (i as f32 / count as f32);
            s.face([p, p + b, p + b + stroke, p + stroke], c(color));
        }
    }
}

pub(super) fn condenser(s: &mut Scene, p: Vec3, side: f32) {
    let z = p.z + side * 0.23;
    s.cube(p.x, p.y, z, 1.04, 0.76, 0.44, 0xdedbd0);
    s.cube(p.x, p.y - 0.41, z, 1.16, 0.08, 0.59, FRAME);
    let fan = vec3(p.x - 0.1, p.y, z + side * 0.22);
    s.rod(
        fan,
        fan + Vec3::Z * side * 0.045,
        0.309,
        0.309,
        0x435052,
        12,
    );
    s.rod(fan, fan + Vec3::Z * side * 0.068, 0.084, 0.084, BASE, 7);
}

fn doors(s: &mut Scene, x: f32, z: f32, bottom: f32, width: f32, height: f32, side: f32) {
    let v = |u, h| vec3(x + u, bottom + h, z);
    let r = width * 0.5;
    glass(
        s,
        [v(-r, 0.), v(r, 0.), v(r, height), v(-r, height)],
        0x23353a,
        4.,
    );
    for i in -2..=2 {
        s.cube(
            x + r * 0.5 * i as f32,
            bottom + height * 0.5,
            z + side * 0.057,
            0.087,
            height,
            0.12,
            FRAME,
        );
    }
    s.cube(
        x,
        bottom + height - 0.47,
        z + side * 0.064,
        width,
        0.098,
        0.14,
        FRAME,
    );
    for k in [-1., 1.] {
        s.cube(
            x + k * 0.14,
            bottom + 1.19,
            z + side * 0.16,
            0.048,
            0.85,
            0.085,
            TRIM,
        );
    }
}

pub(super) fn north_doors(s: &mut Scene, z: f32, y: f32) {
    doors(s, 0., z, y, 5.52, 2.49, -1.);
}

// The west-end classroom glass replaces, rather than covers, the
// intermediate sill. The dark transoms are continuous across both floors.
pub(super) fn curtain(s: &mut Scene, left: f32, width: f32, lo: f32, hi: f32) {
    let v = |x, y| vec3(left + x, y, 0.098);
    glass(
        s,
        [v(0., lo), v(width, lo), v(width, hi), v(0., hi)],
        0x436568,
        6.,
    );
    for j in 1..6 {
        s.cube(
            left + 0.5 * width,
            lo + (hi - lo) * j as f32 / 6.,
            0.149,
            width,
            0.057,
            0.088,
            FRAME,
        );
    }
}

pub(super) fn east_front(s: &mut Scene, front: f32, h: f32) {
    let pitch = (144. - 104.6) / 6.;
    let x = 104.6 + pitch;
    let end = x + pitch;
    let recess = front - 3.08;
    let rear = -251.65;
    let lintel = h / 5. - 0.84;
    // The west corner is an open vertical reveal, with a solid base facing the street.
    block(s, [100., 100.65, rear, front + 0.68], h);
    block(s, [100.65, 104.6, rear, recess], h);
    block(s, [100.65, 104.6, recess, front + 0.46], lintel);
    s.cube(102.625, h - 0.34, front - 1.2, 3.95, 0.68, 3.76, WHITE);
    s.cube(104.48, h * 0.5, front - 1.2, 0.34, h, 3.76, WHITE);
    s.cube(101.1, 1.71, front + 0.51, 0.76, 2.05, 0.1, GLASS);
    for i in 0..6 {
        s.cube(
            101.8 + i as f32 * 0.44,
            lintel * 0.5,
            front + 0.55,
            0.14,
            lintel,
            0.24,
            WHITE,
        );
    }
    joints(
        s,
        vec3(99.982, h * 0.5, (rear + front + 0.68) * 0.5),
        Vec3::Z * (front + 0.68 - rear),
        h,
        0xbab5af,
    );
    joints(
        s,
        vec3(102.47, (h + lintel) * 0.5, recess + 0.026),
        Vec3::X * 3.57,
        h - lintel,
        0xb8b4ae,
    );
    s.rod(
        vec3(100.7, h + 0.33, front),
        vec3(100.7, h + 4.8, front),
        0.079,
        0.026,
        FRAME,
        6,
    );
    for dy in [2.25, 3.32] {
        s.cube(100.7, h + dy, front, 1.98, 0.052, 0.052, FRAME);
    }

    // Cut through the ground-floor envelope, including the navigation wall.
    // Keep the passage behind it and the door line separate.
    block(s, [104.6, end, rear, recess], h);
    block(s, [end, 144., rear, front], h);
    s.cube(
        x,
        (h + lintel) * 0.5,
        (recess + front) * 0.5,
        pitch * 2.,
        h - lintel,
        front - recess,
        WHITE,
    );
    s.wall(x, front + 0.31, 0.76, 0.87);
    s.cube(x, lintel * 0.5, front + 0.31, 0.76, lintel, 0.87, WHITE);
    s.floor(
        x,
        (recess + front) * 0.5,
        pitch * 2.,
        front - recess + 0.15,
        0.053,
        0xbfb9ac,
    );
    s.lettering(
        "博学东楼",
        vec3(x, lintel + 0.39, front + 0.795),
        3.52,
        0.72,
        0x393636,
    );
    for k in [-1., 1.] {
        doors(s, x + pitch * k * 0.5, recess + 0.082, 0.04, 3.94, 2.95, 1.);
        s.cube(
            x + k * 0.82,
            1.85,
            recess + 0.061,
            0.46,
            0.81,
            0.12,
            0x3c4142,
        );
        condenser(s, vec3(x + k * 1.27, h * 0.8 + 1.38, front + 0.58), 1.);
    }

    // The second tall recess ends one storey below the roof.
    block(s, [144., 150.4, rear, recess], h);
    block(s, [150.4, 180.5, rear, front], h);
    s.cube(147.2, h * 0.9, front - 1.54, 6.4, h * 0.2, 3.08, WHITE);
    facade(
        s,
        pt(144., front),
        pt(150.4, front),
        1,
        h,
        1,
        Bays::UpperGallery(h * 0.8),
    );
    for k in [-1., 1.] {
        s.cube(
            147.2 + k * 3.2,
            h * 0.4,
            front - 1.24,
            0.56,
            h * 0.8,
            3.68,
            WHITE,
        );
    }
    joints(
        s,
        vec3(147.2, h * 0.4, recess + 0.027),
        Vec3::X * 5.86,
        h * 0.8,
        0xbdb9b2,
    );
    doors(s, 147.2, recess + 0.082, 0.035, 3.92, 3.13, 1.);
}

// The walk from the north gate shows two tiled gables with dark,
// recessed landings in between. Only the landings are visible.
pub(super) fn east_end(s: &mut Scene, front: f32, h: f32) {
    for (a, b) in [(-269., -259.), (-255., front)] {
        joints(
            s,
            vec3(180.52, h * 0.5, (a + b) * 0.5),
            Vec3::Z * (b - a),
            h,
            0xbcb6b2,
        );
    }
    let rise = h / 5.;
    for f in 0..5 {
        let y = f as f32 * rise;
        let point = |z: f32, dy: f32| vec3(177.57, y + dy, -257. + z);
        glass(
            s,
            [
                point(-2., 0.),
                point(2., 0.),
                point(2., rise),
                point(-2., rise),
            ],
            0x283d44,
            3.,
        );
        s.cube(178.99, y + 0.15, -257., 3.04, 0.3, 4., WHITE);
        s.cube(180.24, y + 0.52, -257., 0.27, 0.53, 4., TRIM);
        for dy in [0.89, 1.13] {
            s.cube(180.24, y + dy, -257., 0.07, 0.06, 4., FRAME);
        }
        for dz in [-1.4, 0., 1.4] {
            s.cube(180.24, y + 0.94, -257. + dz, 0.055, 0.39, 0.055, FRAME);
        }
    }
    s.wall(180.24, -257., 0.27, 4.);
}

// The east face of the west block has three open bays above a glazed
// ground floor. Flights are visible behind the columns, not a public
// shortcut from the street to the roof.
pub(super) fn west_end(s: &mut Scene, front: f32, h: f32) {
    let rise = h / 5.;
    block(s, [-106., -102., -273.5, -257.], rise);
    facade(
        s,
        pt(-102., -257.),
        pt(-102., -273.5),
        1,
        rise,
        3,
        Bays::Gallery,
    );
    joints(
        s,
        vec3(-101.978, h * 0.5, (-257. + front) * 0.5),
        Vec3::Z * (front + 257.),
        h,
        0xbeb8ae,
    );
    for j in 0..=3 {
        s.cube(
            -101.69,
            (rise + h) * 0.5,
            -257. - j as f32 * 5.5,
            0.61,
            h - rise,
            0.48,
            WHITE,
        );
    }
    for j in 1..=5 {
        let y = j as f32 * rise;
        s.cube(-101.72, y - 0.2, -265.25, 0.58, 0.4, 16.5, WHITE);
        s.cube(-104., y - 0.14, -259.25, 4., 0.28, 4.5, TRIM);
        if j == 5 {
            break;
        }
        s.cube(-104., y + rise * 0.5 - 0.14, -271.25, 4., 0.28, 4.5, TRIM);
        for (z, level) in [(-259.25, y), (-271.25, y + rise * 0.5)] {
            for dz in [-2., -1., 0., 1., 2.] {
                s.cube(-102.14, level + 0.48, z + dz, 0.052, 0.96, 0.052, FRAME);
            }
            for dy in [0.42, 0.95] {
                s.cube(-102.14, level + dy, z, 0.079, 0.063, 4.46, FRAME);
            }
        }
        for (x, lo, a, b) in [
            (-103.02, y, -261.5, -269.),
            (-104.98, y + rise * 0.5, -269., -261.5),
        ] {
            let p = vec3(x, lo, a);
            let q = vec3(x, lo + rise * 0.5, b);
            let u = Vec3::X * 0.91;
            let down = Vec3::Y * 0.25;
            for i in 0..13 {
                let now = p.lerp(q, i as f32 / 13.);
                let next = p.lerp(q, (i + 1) as f32 / 13.);
                let nose = vec3(now.x, next.y, now.z);
                s.face([now - u, now + u, nose + u, nose - u], c(0xb4aa98));
                s.face([nose - u, nose + u, next + u, next - u], c(STONE));
                for edge in [-u, u] {
                    s.face([now + edge, nose + edge, next + edge, now + edge], c(TRIM));
                }
            }
            s.face(
                [p - u - down, p + u - down, q + u - down, q - u - down],
                c(0x988e80),
            );
            for edge in [u, -u] {
                s.face(
                    [p + edge, q + edge, q + edge - down, p + edge - down],
                    c(TRIM),
                );
                let start = p + edge + Vec3::Y;
                let end = q + edge + Vec3::Y;
                s.rod(start, end, 0.043, 0.043, FRAME, 5);
                for t in [0., 0.25, 0.5, 0.75, 1.] {
                    let post = start.lerp(end, t);
                    s.rod(post - Vec3::Y, post, 0.029, 0.029, FRAME, 4);
                }
            }
        }
    }
    for x in [-115.9, -104.25] {
        condenser(s, vec3(x, 3. * rise + 0.45, front + 0.51), 1.);
    }
}
