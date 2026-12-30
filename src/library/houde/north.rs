//! Boxue Square frontage. The lower forecourt and upper lobby are separate
//! levels, joined at the sides, never through the centre of the inscription.
use super::super::NORTH_WALL_HALF as WALL_HALF;
use super::*;
mod motto;

pub(crate) const HEDGE_HALF: f32 = 8.;
const WALL_FOOT: f32 = -53.;
const WALL_HEAD: f32 = -51.;
const WALL_HEIGHT: f32 = DECK + 1.;
const COURT_Y: f32 = 0.9;
const COURT_Z: f32 = -59.4;
const SLAB: u32 = 0xdedcd5;

// Upper edge leans back towards the building. The stone joints, lettering
// and solid approximation all use this same section.
fn wall_point(x: f32, y: f32) -> Vec3 {
    vec3(x, y, WALL_FOOT + (WALL_HEAD - WALL_FOOT) * y / WALL_HEIGHT)
}

fn wall(s: &mut Scene) {
    let width = WALL_HALF * 2.;
    let depth = -APRON - WALL_HEAD;
    let z = WALL_HEAD + depth * 0.5;
    s.cube(0., DECK * 0.5, z, width, DECK, depth, STONE);
    paving(s, 0., z, width, depth, DECK + 0.012, PALE);
    s.cube(0., DECK + 0.5, WALL_HEAD + 0.16, width, 1., 0.32, 0x886960);
    // Close off the sloping face with stacked sections. No climbable
    // ledges are modelled on the polished front.
    for i in 0..8 {
        let h = WALL_HEIGHT / 8.;
        let y = i as f32 * h;
        let d = WALL_HEAD - wall_point(0., y).z;
        s.collider(
            vec3(0., y + h * 0.5, WALL_HEAD - d * 0.5),
            vec3(width, h, d),
        );
    }
    for x in [-WALL_HALF, WALL_HALF] {
        let a = wall_point(x, 0.);
        let b = wall_point(x, WALL_HEIGHT);
        s.face(
            [a, b, vec3(x, DECK, WALL_HEAD), vec3(x, 0., WALL_HEAD)],
            c(0x76554d),
        );
    }
    // Broad rose-brown stone courses with fine vertical joints.
    for row in 0..8 {
        let y = row as f32 * 0.8;
        let tint = [0x916c62, 0x8c6761, 0x906a62, 0x8d6760][row % 4];
        let a = wall_point(WALL_HALF, y);
        let b = wall_point(WALL_HALF, y + 0.8);
        let w = Vec3::X * width;
        s.face([a, a - w, b - w, b], c(tint));
    }
    for i in -14..=14 {
        let x = i as f32 * 1.7;
        let a = wall_point(x, COURT_Y) - Vec3::Z * 0.012;
        let b = wall_point(x, WALL_HEIGHT) - Vec3::Z * 0.012;
        let w = Vec3::X * 0.016;
        s.face([a, a - w, b - w, b], c(0x76574e));
    }
    motto::draw(s);
}

fn forecourt(s: &mut Scene) {
    let d = wall_point(0., COURT_Y).z - COURT_Z;
    let z = COURT_Z + d * 0.5;
    s.cube(0., COURT_Y * 0.5, z, WALL_HALF * 2., COURT_Y, d, SLAB);
    paving(s, 0., z, WALL_HALF * 2., d, COURT_Y + 0.009, 0xd4c7b8);
    paving(
        s,
        0.,
        WALL_FOOT - 0.72,
        WALL_HALF * 2.,
        1.42,
        COURT_Y + 0.015,
        STONE,
    );
    for i in -6..=6 {
        let x = i as f32 * 3.8;
        s.floor(x, WALL_FOOT - 0.55, 0.53, 0.25, COURT_Y + 0.025, FRAME);
        s.floor(x, WALL_FOOT - 0.55, 0.41, 0.15, COURT_Y + 0.032, 0xb6b3a2);
    }
    let run = (STAIR_END + COURT_Z) / 6.;
    for side in [-1., 1.] {
        for i in 0..6 {
            let w = WALL_HALF - HEDGE_HALF + (5 - i) as f32 * 0.51;
            let x = side * (HEDGE_HALF + w * 0.5);
            let top = COURT_Y * (i + 1) as f32 / 6.;
            let z = -STAIR_END + (i as f32 + 0.5) * run;
            s.cube(x, top * 0.5, z, w, top, run, STONE);
            s.floor(x, z - run * 0.5 + 0.08, w, 0.07, top + 0.008, JOINT);
        }
        s.cube(side * (WALL_HALF - 0.12), 0.52, z, 0.24, 1.04, d, STONE);
        // Short rectangular lawns flanking the lower landing.
        paving(s, side * (WALL_HALF + 4.5), -57.61, 5.6, 13.26, 0.043, PALE);
        let x = side * 35.72;
        s.cube(x, 0.16, -57., 5.4, 0.32, 3.8, STONE);
        s.floor(x, -57., 4.92, 3.32, 0.33, 0x8cb451);
    }
    let z = (COURT_Z - STAIR_END) * 0.5;
    let d = COURT_Z + STAIR_END;
    s.cube(0., 0.48, z, HEDGE_HALF * 2., 0.96, d, 0xb7aba0);
    s.cube(
        0.,
        1.17,
        z,
        HEDGE_HALF * 2. - 0.32,
        0.43,
        d - 0.31,
        0x40522a,
    );
    s.floor(0., z, HEDGE_HALF * 2. - 0.32, d - 0.31, 1.39, 0x638039);
}

// The dark recesses on either side of the inscription terminate in glazing.
fn lower_bay(s: &mut Scene, side: f32) {
    let end = NORTH_STAIR_X - NORTH_STAIR_HALF;
    let span = end - WALL_HALF;
    let x = side * (WALL_HALF + span * 0.5);
    let d = -APRON - WALL_HEAD;
    let z = WALL_HEAD + d * 0.5;
    let clear = 3.6;
    let opening = 9.;
    s.cube(x, (DECK + clear) * 0.5, z, span, DECK - clear, d, STONE);
    paving(s, x, z, span, d, DECK + 0.012, PALE);
    let pier = span - opening;
    s.cube(
        side * (end - pier * 0.5),
        clear * 0.5,
        z,
        pier,
        clear,
        d,
        STONE,
    );
    let x = side * (WALL_HALF + opening * 0.5);
    s.cube(x, clear * 0.5, -APRON - 0.1, opening, clear, 0.18, 0x203b4a);
    for i in -3..=3 {
        s.cube(
            x + i as f32 * 1.23,
            clear * 0.5,
            -APRON - 0.22,
            0.075,
            clear,
            0.08,
            FRAME,
        );
    }
    leaves(s, pt(x, -APRON - 0.27), -Vec2::Y, 1.23);
    s.cube(x, clear - 0.09, WALL_HEAD, opening, 0.18, 0.12, 0x70544a);
    paving(s, x, z, opening, d, 0.04, 0x939694);
    // Two planted islands leave a broad clear walk across the upper deck.
    for (center, w) in [(22., 13.), (36., 9.)] {
        s.cube(side * center, DECK + 0.16, -38.5, w, 0.32, 4.1, STONE);
        s.cube(
            side * center,
            DECK + 0.44,
            -38.5,
            w - 0.4,
            0.26,
            3.68,
            SCRIM,
        );
        s.floor(side * center, -38.5, w - 0.4, 3.68, DECK + 0.575, 0x8cb451);
    }
}

// The aerial view resolves the stepped parapets, but not every tread.
// Keep this playable connection replaceable when ground photos arrive.
fn side_flight(s: &mut Scene, side: f32) {
    let run = (STAIR_END - APRON) / STEP_COUNT as f32;
    let x = side * NORTH_STAIR_X;
    for i in 0..STEP_COUNT {
        let z = -STAIR_END + (i as f32 + 0.5) * run;
        let top = (i + 1) as f32 * DECK / STEP_COUNT as f32;
        s.cube(x, top * 0.5, z, NORTH_STAIR_HALF * 2., top, run, STONE);
        s.floor(
            x,
            z - run * 0.5 + 0.05,
            NORTH_STAIR_HALF * 2.,
            0.06,
            top + 0.007,
            JOINT,
        );
        if (i + 1) % 6 == 0 {
            for k in [-1., 1.] {
                let px = x + k * (NORTH_STAIR_HALF + 0.18);
                let pz = z - 2.5 * run;
                let h = top + 0.53;
                s.cube(px, h * 0.5, pz, 0.36, h, run * 6., STONE);
                s.floor(px, pz, 0.36, run * 6., h + 0.009, IVORY);
            }
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    let d = STAIR_END - APRON;
    paving(
        s,
        0.,
        -(STAIR_END + APRON) * 0.5,
        TOP_X * 2.,
        d,
        0.026,
        SLAB,
    );
    wall(s);
    forecourt(s);
    for side in [-1., 1.] {
        lower_bay(s, side);
        side_flight(s, side);
    }
}
