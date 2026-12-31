//! Phase I hall thresholds. Campus north is LEFT on both ground plans.
//! Dimensions and limits of the design evidence are recorded in SURVEY.md.
use super::*;

const BASE: f32 = 0.038;
const TREAD: f32 = 0.30;
const STONE: u32 = 0xbab9b3;

#[derive(Clone, Copy)]
enum Entry {
    Ramp { toe: f32 },
    Steps { rise: f32, depth: f32 },
}

#[derive(Clone, Copy, PartialEq)]
enum Door {
    Pair,
    Glazed,
    Shutter,
}
#[derive(Clone, Copy)]
struct Bay {
    kind: Door,
    canopy: Option<(f32, f32)>,
    wall: Vec2,
    out: Vec2,
    door: f32,
    height: f32,
    width: f32,
    entry: Entry,
}

const WEST: Vec2 = Vec2::NEG_X;
const EAST: Vec2 = Vec2::X;
const NORTH: Vec2 = Vec2::NEG_Y;
const SOUTH: Vec2 = Vec2::Y;

// Offsets along a long wall increase southwards. On an end wall they
// increase eastwards. Derive both the mesh and the grade from this schedule.
const fn opening(
    hall: usize,
    out: Vec2,
    offset: f32,
    door: (f32, f32),
    width: f32,
    entry: Entry,
) -> Bay {
    let b = ACADEMIC[hall];
    let wall = Vec2::new(
        b.center.x
            + if out.x == 0. {
                offset
            } else {
                out.x * b.size.x * 0.5
            },
        b.center.y
            + if out.y == 0. {
                offset
            } else {
                out.y * b.size.y * 0.5
            },
    );
    Bay {
        kind: Door::Pair,
        canopy: None,
        wall,
        out,
        door: door.0,
        height: door.1,
        width,
        entry,
    }
}
const fn ramp(hall: usize, out: Vec2, offset: f32, door: (f32, f32), toe: f32) -> Bay {
    opening(hall, out, offset, door, door.0, Entry::Ramp { toe })
}
const fn steps(hall: usize, out: Vec2, offset: f32, door: (f32, f32), width: f32) -> Bay {
    opening(
        hall,
        out,
        offset,
        door,
        width,
        Entry::Steps {
            rise: 0.135,
            depth: 1.5,
        },
    )
}
const BAYS: &[Bay] = &[
    ramp(21, WEST, -41.25, (3.6, 3.9), 4.6),
    Bay {
        kind: Door::Glazed,
        canopy: Some((8.4, 2.4)),
        ..opening(
            21,
            WEST,
            10.35,
            (3.6, 3.9),
            6.2,
            Entry::Steps {
                rise: 0.1425,
                depth: 2.4,
            },
        )
    },
    Bay {
        canopy: Some((8.1, 2.55)),
        ..ramp(22, WEST, -4.15, (4.2, 3.9), 5.6)
    },
    steps(21, EAST, -28.25, (1.8, 2.4), 3.05),
    Bay {
        kind: Door::Shutter,
        ..ramp(21, EAST, -16.65, (4.5, 5.1), 5.1)
    },
    steps(21, EAST, 31.05, (1.8, 2.4), 3.0),
    steps(21, SOUTH, -16.15, (2.2, 2.7), 3.),
    steps(21, SOUTH, -10.15, (1.8, 2.4), 3.),
    Bay {
        canopy: Some((8.1, 2.55)),
        ..ramp(22, EAST, -4.15, (4.2, 3.9), 5.6)
    },
    steps(22, NORTH, 15.2, (1.5, 2.4), 2.7),
    Bay {
        kind: Door::Shutter,
        ..ramp(22, NORTH, -8., (10.6, 6.), 10.8)
    },
    steps(22, SOUTH, -14.85, (1.5, 2.4), 2.7),
    Bay {
        kind: Door::Shutter,
        ..ramp(22, SOUTH, 8., (8., 6.), 8.)
    },
];
impl Bay {
    fn level(self, along: f32, run: f32) -> f32 {
        if run < 0. {
            return 0.;
        }
        let x = along.abs();
        match self.entry {
            Entry::Ramp { toe } => {
                let t = run / 3.;
                if t <= 1. && 2. * x <= self.width + (toe - self.width) * t {
                    BASE + 0.3 * (1. - t)
                } else {
                    0.
                }
            }
            Entry::Steps { rise, depth } => {
                if x <= self.width * 0.5 && run <= depth {
                    BASE + 2. * rise
                } else if x <= self.width * 0.5 + TREAD && run <= depth + TREAD {
                    BASE + rise
                } else {
                    0.
                }
            }
        }
    }

    fn draw(self, s: &mut Scene) {
        s.origin = xyz(self.wall, 0.);
        s.yaw = (-self.out.x).atan2(self.out.y);
        let sill = self.level(0., 0.);
        // On the site plan the east aprons continue across the narrow
        // verge. End flush at the sidewalk. Keep the earlier short apron
        // at the north service door, where the street trees continue.
        if self.out == EAST {
            let span = match self.entry {
                Entry::Ramp { toe } => toe,
                Entry::Steps { .. } => self.width + 2. * TREAD,
            };
            let run = if self.wall.y < 150. {
                4.
            } else {
                254. - campus::LAB_DRIVE * 0.5 - 2.2 - self.wall.x
            };
            s.floor(0., run * 0.5, span, run, 0.032, 0xd5d7cc);
        }
        match self.entry {
            Entry::Ramp { toe } => {
                let point = |side: f32, outer: bool| {
                    if outer {
                        vec3(side * toe * 0.5, BASE, 3.)
                    } else {
                        vec3(side * self.width * 0.5, sill, 0.)
                    }
                };
                s.quad(
                    [
                        point(-1., false),
                        point(1., false),
                        point(1., true),
                        point(-1., true),
                    ],
                    c(0xc7c0b1),
                    geometry::surface(0xc7c0b1),
                );
                for side in [-1., 1.] {
                    let a = point(side, false);
                    let b = point(side, true);
                    s.face([a, b, vec3(b.x, 0., b.z), vec3(a.x, 0., a.z)], c(REVEAL));
                }
            }
            Entry::Steps { rise, depth } => {
                // The lower tread wraps around the two short returns.
                for (w, d, base) in [
                    (self.width + 2. * TREAD, depth + TREAD, BASE),
                    (self.width, depth, BASE + rise),
                ] {
                    s.cube(0., base + rise * 0.5, d * 0.5, w, rise, d, STONE);
                    s.cube(0., base + rise - 0.016, d - 0.02, w, 0.032, 0.05, SHELL);
                }
            }
        }
        let (w, h) = (self.door, self.height);
        let mid = sill + h * 0.5;
        s.cube(0., mid, 0.045, w + 0.18, h + 0.12, 0.12, DARK);
        if self.kind == Door::Shutter {
            // Roller doors drawn as one shutter rather than a curtain wall.
            s.cube(0., mid, 0.115, w, h, 0.048, 0x929b9b);
            for j in 1..24 {
                s.cube(
                    0.,
                    sill + h * j as f32 / 24.,
                    0.148,
                    w,
                    0.026,
                    0.023,
                    0x687272,
                );
            }
        } else {
            let glazed = self.kind == Door::Glazed;
            let leaves = if glazed { 4 } else { 2 };
            let span = w / leaves as f32;
            for j in 0..leaves {
                let x = (j as f32 + 0.5) * span - w * 0.5;
                s.cube(
                    x,
                    mid,
                    0.115,
                    span - 0.042,
                    h - 0.045,
                    0.045,
                    if glazed { GLASS } else { 0x798584 },
                );
                let edge = if j % 2 == 0 { 1. } else { -1. };
                s.cube(
                    x + edge * (span * 0.5 - 0.12),
                    sill + 1.09,
                    0.18,
                    0.044,
                    0.45,
                    0.07,
                    REVEAL,
                );
            }
            if glazed {
                s.cube(0., sill + 2.44, 0.145, w, 0.095, 0.06, DARK);
            }
        }
        // Only the west lobby and the two wind hall side doors have
        // dashed canopy projections at these thresholds on the plans.
        if let Some((span, depth)) = self.canopy {
            s.cube(0., sill + h + 0.19, depth * 0.5, span, 0.18, depth, SHELL);
            s.cube(
                0.,
                sill + h + 0.095,
                depth * 0.5,
                span - 0.2,
                0.035,
                depth - 0.14,
                REVEAL,
            );
        }
    }
}

pub(crate) fn hall_grade(p: Vec2) -> f32 {
    if !(192. ..240.).contains(&p.x) || !(120. ..294.).contains(&p.y) {
        return 0.;
    }
    for &bay in BAYS {
        let d = p - bay.wall;
        let y = bay.level(d.dot(bay.out.perp()), d.dot(bay.out));
        if y > 0. {
            return y;
        }
    }
    0.
}
pub(super) fn draw(s: &mut Scene) {
    // The hall shells already block both people and vehicles. Use grade
    // for the low platforms so a curb never becomes a vertical wall.
    let solids = s.solids.take();
    for &bay in BAYS {
        bay.draw(s);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    s.solids = solids;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_west_ramps_and_one_stepped_landing_follow_the_plans() {
        let s = world();
        let level = |p: Vec2, y: f32| {
            assert!(
                (campus::grade(p) - y).abs() < 0.001,
                "{p:?} {}",
                campus::grade(p)
            );
            assert!((traversal::vehicle_ground(p) - y).abs() < 0.001);
        };
        for z in [131.75, 258.85] {
            for d in [0.5, 1., 1.5, 2., 2.5, 2.99] {
                level(pt(195.15 - d, z), BASE + 0.3 - d * 0.1);
            }
        }
        for (d, y) in [
            (2.8, 0.),
            (2.55, BASE + 0.1425),
            (2.3, BASE + 0.285),
            (0.55, BASE + 0.285),
        ] {
            level(pt(195.15 - d, 183.35), y);
        }
        for &b in BAYS {
            let at = |d| b.wall + b.out * d;
            assert!(
                clear_segment(&s.walls, at(0.65), at(3.1), 0.42),
                "{:?}",
                b.wall
            );
            assert!(!clear(&s.walls, at(-0.2), 0.1));
            for d in [0.55, 1.2, 2.45, 2.95] {
                let q = at(d);
                let y = campus::grade(q);
                assert!(
                    !s.contact_candidates(q)
                        .any(|v| v.overlaps(q, 0.35, y + 0.02, y + 1.7)),
                    "{q:?}"
                );
            }
        }
        for id in [zhiyuan::LABS[1], zhiyuan::LABS[2]] {
            assert!(
                BAYS.iter()
                    .any(|b| b.wall.distance(PLACES[id].frontage()) < 0.01)
            );
        }
    }
}
