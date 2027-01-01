//! Near parts for the two loan bikes. Keep this out of the parked rows
//! and the traffic fleet. Coordinates are relative to the grip midpoint.
use super::*;
use ebike::{Bars, Panel};

const PEARL: u32 = 0xedf1f3;
const GRAPHITE: u32 = 0x242e37;

fn plate(s: &mut Scene, center: Vec3, width: f32, depth: f32) {
    // A gasket, chamfered outer bezel and recessed face under the printed
    // label. The same enamel as the personal e-bike catches the sky.
    Panel::new(center, -Vec3::Z).shell(
        s,
        &[
            (0., width, depth, 0.020, 0x364450),
            (0.004, width, depth, 0.020, 0x19222b),
            (0.008, width - 0.007, depth - 0.007, 0.018, 0x647480),
            (0.009, width - 0.012, depth - 0.012, 0.015, GRAPHITE),
            (0.008, width - 0.017, depth - 0.017, 0.013, 0x121c26),
        ],
    );
}

fn print(s: &mut Scene, at: Vec3, w: f32, d: f32, ink: u32) {
    let x = Vec3::X * w * 0.5;
    let z = Vec3::Z * d * 0.5;
    s.face([at - x - z, at - x + z, at + x + z, at + x - z], c(ink));
}

fn label(s: &mut Scene, at: Vec3) {
    // Deliberately decorative, with no encoded link or real unlock code.
    // Batch horizontal runs into single faces to keep the badge inexpensive.
    const PRINT: [&[u8; 13]; 13] = [
        b"1111100101111",
        b"1000101001001",
        b"1010100111011",
        b"1000101101001",
        b"1111101011111",
        b"0000001000000",
        b"1101110111011",
        b"0010101010001",
        b"1111100110110",
        b"1000101110011",
        b"1010101001001",
        b"1000100011010",
        b"1111101110111",
    ];
    print(s, at, 0.082, 0.082, 0xf5f5ee);
    for (i, row) in PRINT.iter().enumerate() {
        let mut j = 0;
        while j < row.len() {
            if row[j] == b'0' {
                j += 1;
                continue;
            }
            let left = j;
            while j < row.len() && row[j] == b'1' {
                j += 1;
            }
            let p = at
                + vec3(
                    ((left + j) as f32 - 13.) * 0.0025,
                    0.00045,
                    (i as f32 - 6.) * 0.005,
                );
            print(s, p, (j - left) as f32 * 0.005, 0.005, 0x14212c);
        }
    }
}

fn screw(s: &mut Scene, p: Vec3) {
    s.rod(p, p + Vec3::Y * 0.003, 0.007, 0.005, STEEL, 10);
    s.rod(
        p + Vec3::Y * 0.003,
        p + Vec3::Y * 0.0034,
        0.005,
        0.0023,
        STEEL,
        10,
    );
    print(s, p + Vec3::Y * 0.0031, 0.0048, 0.0048, RUBBER);
}

fn shroud(s: &mut Scene) {
    // Retain the pearl cowl and three green indicators. Roll the shoulder
    // of the moulding into the lid, with a thin seam at the two shell halves.
    Panel::new(vec3(0., 0., -0.008), -Vec3::Z).fairing(
        s,
        &[
            (-0.157, 0.179, 0.126, 0.052, 0xb5c8d6),
            (-0.111, 0.288, 0.209, 0.083, 0xc5d6e1),
            (-0.068, 0.365, 0.248, 0.099, 0xdce7ec),
            (-0.030, 0.390, 0.259, 0.112, PEARL),
            (-0.017, 0.394, 0.260, 0.112, 0xdde7eb),
            (-0.014, 0.391, 0.259, 0.112, 0x586771),
            (-0.011, 0.396, 0.260, 0.112, 0xb0bfc8),
            (0.009, 0.393, 0.247, 0.109, PEARL),
            (0.026, 0.371, 0.222, 0.098, PEARL),
            (0.035, 0.340, 0.193, 0.082, PEARL),
            (0.039, 0.298, 0.166, 0.066, PEARL),
        ],
    );
    let panel = vec3(0., 0.038, 0.004);
    plate(s, panel, 0.184, 0.124);
    label(s, panel + vec3(-0.027, 0.009, 0.));
    for i in -1..=1 {
        let p = panel + vec3(0.047, 0.009, i as f32 * 0.025);
        print(s, p, 0.036, 0.015, 0x334c55);
        Panel::new(p + Vec3::Y * 0.0006, -Vec3::Z).led(
            s,
            pt(-0.014, 0.),
            pt(0.014, 0.),
            0.009,
            0x66efbb,
        );
    }
    for k in [-1., 1.] {
        screw(s, vec3(k * 0.117, 0.039, -0.008));
    }
    // Preserve the existing front lens and rear-facing rectangular inset.
    let front = Panel::new(vec3(0., -0.040, -0.134), -Vec3::Y);
    front.shell(
        s,
        &[
            (0., 0.178, 0.052, 0.019, GRAPHITE),
            (0.012, 0.165, 0.044, 0.016, STEEL),
        ],
    );
    s.cube(0., -0.04, -0.148, 0.149, 0.030, 0.005, 0xfbf7dc);
    s.cube(0., -0.056, 0.116, 0.049, 0.031, 0.012, 0x7d8e99);
    s.cube(0., -0.050, 0.123, 0.034, 0.007, 0.006, 0xfbf7dc);
}

// Smooth circular section for brushed metal and grip rubber. The cut
// ends are closed with annular end faces against their smaller neighbours.
fn barrel(s: &mut Scene, from: Vec3, to: Vec3, r: f32, color: u32) {
    let axis = (to - from).normalize();
    let a = Vec3::Z;
    let b = axis.cross(a);
    let mut last = a;
    for (sn, cs) in geometry::circle(16).skip(1) {
        let next = a * cs + b * sn;
        s.emit_quad(
            [
                from + last * r,
                from + next * r,
                to + next * r,
                to + last * r,
            ],
            c(color),
            geometry::surface(color),
            [last, next, next, last],
        );
        last = next;
    }
}

fn stem(s: &mut Scene, paint: u32) {
    // Bent city-bike bar, split clamp and recessed fasteners.
    for k in [-1., 1.] {
        let mut last = vec3(0., -0.043, 0.);
        for (x, y) in [
            (0.069, -0.043),
            (0.105, -0.035),
            (0.162, -0.006),
            (0.182, 0.),
            (0.226, 0.),
        ] {
            let next = vec3(k * x, y, 0.);
            let seam = (next - last).normalize() * 0.002;
            barrel(s, last - seam, next + seam, 0.016, STEEL);
            last = next;
        }
        for d in [0.080, 0.093] {
            let collar = vec3(k * d, -0.039, 0.);
            s.rod(
                collar - Vec3::X * 0.004,
                collar + Vec3::X * 0.004,
                0.020,
                0.020,
                GRAPHITE,
                12,
            );
            screw(s, collar + Vec3::Y * 0.019);
        }
        s.rod(
            vec3(k * 0.099, -0.037, 0.),
            vec3(k * 0.105, -0.035, 0.),
            0.0175,
            0.0175,
            paint,
            14,
        );
    }
    let panel = vec3(0., -0.012, 0.);
    Panel::new(panel, -Vec3::Z).shell(
        s,
        &[
            (-0.054, 0.100, 0.095, 0.026, 0x23313d),
            (-0.040, 0.134, 0.124, 0.023, RACK),
            (0., 0.134, 0.124, 0.023, GRAPHITE),
        ],
    );
    plate(s, panel, 0.134, 0.124);
    label(s, panel + Vec3::Y * 0.009);
    s.rod(
        vec3(0., -0.094, 0.008),
        vec3(0., -0.067, 0.004),
        0.037,
        0.037,
        RACK,
        16,
    );
    s.rod(
        vec3(0., -0.087, 0.007),
        vec3(0., -0.080, 0.006),
        0.038,
        0.038,
        STEEL,
        16,
    );
}

fn control(s: &mut Scene, side: f32, bars: Bars, wheel: &street::Suspension) {
    let x = Vec3::X * side;
    let center = bars.grip(side).x.abs();
    let collar = center - 0.055;
    let end = center + 0.063;
    let ring = |s: &mut Scene, a, b, r, top, color| s.rod(x * a, x * b, r, top, color, 14);
    ring(s, 0.174, 0.176, 0.015, 0.027, RUBBER);
    ring(s, 0.176, 0.180, 0.027, 0.032, GRAPHITE);
    barrel(s, x * 0.18, x * collar, 0.032, GRAPHITE);
    ring(s, collar - 0.008, collar - 0.004, 0.033, 0.033, STEEL);
    ring(s, collar - 0.004, collar, 0.033, 0.026, RUBBER);
    ring(s, collar, collar + 0.001, 0.026, 0.021, RUBBER);
    barrel(s, x * collar, x * end, 0.0215, RUBBER);
    // Raised bands remain visible on either side of the palm.
    for d in [collar + 0.002, collar + 0.008, end - 0.014, end - 0.008] {
        ring(s, d, d + 0.0035, 0.023, 0.023, 0x414950);
    }
    ring(s, end - 0.003, end + 0.002, 0.024, 0.024, GRAPHITE);
    ring(s, end + 0.002, end + 0.006, 0.024, 0.018, RUBBER);
    ring(s, end + 0.006, end + 0.007, 0.018, 0., 0x47515b);
    let [hinge, bend, tip] = bars.lever(side, wheel.lever);
    s.rod(x * 0.205, hinge, 0.020, 0.012, GRAPHITE, 12);
    screw(s, hinge + Vec3::Y * 0.011);
    s.rod(hinge, bend, 0.010, 0.008, STEEL, 12);
    s.rod(bend, tip, 0.008, 0.006, STEEL, 12);
    s.ball(tip, Vec3::splat(0.009), STEEL);
    let start = hinge + vec3(-0.006 * side, 0., -0.006);
    let socket = start + vec3(-0.023 * side, -0.006, -0.015);
    s.rod(start, socket, 0.007, 0.005, STEEL, 10);
    let endpoint = if bars == Bars::Pedal {
        vec3(0., -0.32, 0.037)
    } else {
        vec3(side * 0.068, -0.21, 0.)
    };
    let mut prev = socket;
    for i in 1..=10 {
        let t = i as f32 / 10.;
        let next =
            socket.lerp(endpoint, t) + vec3(-side * 0.029, 0.050, -0.090) * (4. * t * (1. - t));
        tube(s, prev, next, 0.0042, RUBBER);
        prev = next;
    }
}

pub(super) fn draw(s: &mut Scene, g: &Game, y: f32, paint: u32) {
    let bars = Bars::for_game(g);
    bars.attach(s, g, y);
    if bars == Bars::Pedal {
        stem(s, paint);
    } else {
        shroud(s);
    }
    for k in [-1., 1.] {
        control(s, k, bars, &g.suspension);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
