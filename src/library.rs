//! Playable ground floor and two outdoor reading areas.
use super::*;
use traversal::Solid;
mod atrium;
mod envelope;
mod houde;
mod reading;
mod wings;
pub(crate) use wings::{inside, wing_exit};
const BLUE: u32 = 0x27547a;
const BRASS: u32 = 0xc49d65;
const OAK: u32 = 0x966941;
const GREY: u32 = 0xaba89f;
const IVORY: u32 = 0xe1d9cc;
const FRAME: u32 = 0x364553;
const GLASS: u32 = 0x45748a;
const LIGHT: u32 = 0xfff4cb;
// Offset from the historical campus origin. All hall, door and stair
// geometry is specified in metres relative to this one centre.
pub const CENTER: Vec2 = Vec2::new(-3.25, -1.);
pub(crate) const WING_EDGE: f32 = 37.55;
pub const DOOR: f32 = 34.55;
pub const DECK: f32 = 5.4;
pub const HALF_WIDTH: f32 = 43.25;
pub const HALF_DEPTH: f32 = 36.;
pub const HEIGHT: f32 = 55.6;
pub const APRON: f32 = 48.;
pub const STAIR_END: f32 = 63.;
pub const BASE_X: f32 = 66.;
pub const STAIR_X: f32 = 10.8;
// Provisional side flights on the Boxue side, shared with walking routes.
// All coordinates are relative to CENTER, with north at negative z.
pub const NORTH_STAIR_X: f32 = 44.;
pub const NORTH_STAIR_HALF: f32 = 4.;
pub const NORTH_LANDING_Z: f32 = -44.;
pub const NORTH_WALL_HALF: f32 = 25.5;
// Shared with the pedestrian route around the south inscription.
pub const NAME_HALF: f32 = 4.65;
pub const NAME_END: f32 = 54.;
pub const SIGN_HEIGHT: f32 = DECK + 4.2;
pub const SIGN_Z: f32 = 34.68;
pub const SQUARE_Z: f32 = 76.;
pub const ARRIVAL: f32 = STAIR_END + 4.;
pub use houde::square;
pub(crate) use houde::{
    LANTERN_LEVELS, SCULPTURE_SCALE, STREET_Z, beds, lamp_glow, sculpture_pos, stair_posts,
};

pub fn map_footprint(mid: Vec2, k: f32) {
    let origin = mid + CENTER * k;
    let rect = |x: f32, z: f32, w: f32, d: f32, n| {
        let p = origin + pt(x - w * 0.5, z - d * 0.5) * k;
        draw_rectangle(p.x, p.y, w * k, d * k, c(n));
    };
    rect(0., 0., 2. * BASE_X, 2. * STAIR_END, 0x80966b);
    let (run, mid) = (STAIR_END - APRON, (STAIR_END + APRON) * 0.5);
    rect(0., mid, 2. * houde::PLANTER, run, 0xc5bba2);
    rect(0., mid, 2. * STAIR_X, run, 0xe2dacf);
    rect(0., -mid, 2. * NORTH_WALL_HALF, run, 0xd1cbbc);
    rect(0., -52., 2. * NORTH_WALL_HALF, 2., 0x855a50);
    rect(0., -61.2, 2. * houde::north::HEDGE_HALF, 3.6, 0x69845c);
    for side in [-1., 1.] {
        // Lower access paths are distinct from the flights to the reading deck.
        rect(side * (NORTH_WALL_HALF + 4.5), -mid, 5.6, run, 0xe2dacf);
        rect(
            side * (houde::PLANTER + houde::COURT) * 0.5,
            mid,
            houde::COURT - houde::PLANTER,
            run,
            0xe2dacf,
        );
        for z in [-20., 20.] {
            rect(
                side * (BASE_X + houde::TOP_X) * 0.5,
                z,
                BASE_X - houde::TOP_X,
                4.6,
                0xe2dacf,
            );
        }
        rect(
            side * NORTH_STAIR_X,
            -mid,
            2. * NORTH_STAIR_HALF,
            run,
            0xe2dacf,
        );
    }
    rect(0., 0., 105., 2. * APRON, 0xd1cbbc);
    rect(
        0.,
        (APRON + NAME_END) * 0.5,
        2. * NAME_HALF,
        NAME_END - APRON,
        0x978679,
    );
    rect(0., 0., HALF_WIDTH * 2., HALF_DEPTH * 2., 0x586c76);
    rect(0., 0., 23.6, 33., 0x9dbcca);
}

#[derive(Default)]
pub struct Library {
    pub open: bool,
    pub slide: f32,
    pub checked_out: bool,
}
impl Library {
    pub fn step(&mut self, dt: f32) {
        self.slide += if self.open { dt * 1.6 } else { -dt * 1.6 };
        self.slide = self.slide.clamp(0., 1.);
    }
    fn panes(&self) -> impl Iterator<Item = Vec2> {
        let x = 1.23 + self.slide * 2.53;
        [-1., 1.]
            .into_iter()
            .flat_map(move |k| [pt(x, k * DOOR), pt(-x, k * DOOR)])
    }
    pub fn contacts(&self, out: &mut Vec<Solid>) {
        for p in self.panes() {
            out.push(Solid::new(
                CENTER + p,
                0.,
                pt(2.46, 0.16),
                DECK,
                DECK + 3.45,
            ));
        }
    }
    pub fn draw(&self, s: &mut Scene, eye: Vec2) {
        s.origin = xyz(CENTER, DECK);
        let eye = eye - CENTER;
        s.yaw = 0.;
        for p in self.panes() {
            if eye.distance_squared(p) > 76. * 76. {
                continue;
            }
            let (x, z) = (p.x, p.y);
            s.cube(x, 1.72, z, 2.44, 3.44, 0.1, 0x36637a);
            for k in [-1., 1.] {
                s.cube(x + k * 1.191, 1.72, z, 0.073, 3.44, 0.164, FRAME);
                s.cube(x, 1.73 + k * 1.66, z, 2.42, 0.125, 0.16, FRAME);
                s.cube(x, 1.49, z + k * 0.053, 2.4, 0.145, 0.02, BLUE);
                s.cube(x, 1.59, z + k * 0.053, 2.4, 0.025, 0.02, BRASS);
                s.cube(
                    x - x.signum() * 1.04,
                    1.12,
                    z + k * 0.105,
                    0.045,
                    0.68,
                    0.048,
                    0xc2c4b9,
                );
            }
        }
        if !self.checked_out && eye.distance_squared(pt(0., 26.)) < 36. * 36. {
            s.cube(0.13, 1.067, 26., 0.48, 0.095, 0.32, 0xf5ead7);
            s.cube(0.13, 1.125, 26., 0.494, 0.021, 0.337, BLUE);
            s.cube(0.13, 1.138, 26., 0.25, 0.007, 0.072, BRASS);
        }
        s.origin = Vec3::ZERO;
    }
}
impl Game {
    pub fn in_doorway(&self) -> bool {
        let q = self.p - CENTER;
        q.x.abs() < 2.86 && (q.y.abs() - DOOR).abs() < 1.28
    }
    pub fn library_hint(&self) -> Option<&'static str> {
        if (self.h - DECK).abs() > 0.34
            || self.bird
            || self.event_active()
            || self.vy != 0.
            || self.motion.climbing()
            || self.wildlife.watching
        {
            return None;
        }
        let q = self.p - CENTER;
        if q.x.abs() < 3.4 && (q.y.abs() - DOOR).abs() < 3.1 {
            return Some(if self.library.open {
                "G   关闭玻璃门"
            } else {
                "G   打开玻璃门"
            });
        }
        if self.pursuit.is_none() && q.x.abs() < 3.3 && (q.y - 26.).abs() < 2.36 {
            return Some(if self.library.checked_out {
                "G   归还图书"
            } else {
                "G   借阅图书"
            });
        }
        None
    }
    pub fn library_action(&mut self) -> bool {
        if self.library_hint().is_none() {
            return false;
        }
        if self.bike || self.driving {
            self.say("请下车后再进入".into());
            return true;
        }
        if (self.p - CENTER).y.abs() > 30. {
            if self.library.open && self.in_doorway() {
                self.say("请先离开门轨".into());
                return true;
            }
            self.library.open = !self.library.open;
            self.say(
                if self.library.open {
                    "图书馆   /   玻璃门打开"
                } else {
                    "图书馆   /   玻璃门关闭"
                }
                .into(),
            );
        } else {
            self.library.checked_out = !self.library.checked_out;
            self.field_book();
        }
        true
    }
}

fn lobby(s: &mut Scene) {
    atrium::build(s);
    reading::build(s);
    wings::build(s);
    for k in [-1., 1.] {
        // Short returns close the recessed entrance bays, leaving both wings open.
        for end in [-1., 1.] {
            s.cube(k * 15.51, 2.5, end * 33.23, 0.32, 5., 2.46, GREY);
        }
        for side in [-1., 1.] {
            let z = k * 34.18;
            let x = side * 8.98;
            s.cube(x, 2.5, z, 13.05, 5., 0.53, GLASS);
            s.cube(side * 2.485, 1.8, z, 0.095, 3.6, 0.71, FRAME);
            for j in 0..6 {
                s.cube(
                    side * (2.54 + j as f32 * 2.54),
                    2.4,
                    k * 34.91,
                    0.145,
                    4.8,
                    0.91,
                    0x90999b,
                );
            }
        }
        s.cube(0., 4.2, k * 34.27, 5., 1.54, 0.5, FRAME);
        for side in [-1., 1.] {
            let color = if k < 0. && side < 0. { FRAME } else { BLUE };
            s.cube(0., 4.2, k * 34.27 + side * 0.26, 4.8, 0.89, 0.058, color);
            s.cube(0., 3.62, k * 34.27 + side * 0.29, 4.7, 0.046, 0.11, LIGHT);
        }
    }
    s.board("南湖图书馆", vec3(0., 4.18, 34.59), 4.35, 0.82, BLUE);
    s.cube(0., 0.5, 26., 5.8, 1., 1.33, OAK);
    s.cube(0., 1., 26., 5.94, 0.055, 1.43, IVORY);
    s.board("图书借还", vec3(0., 0.592, 26.686), 2.85, 0.56, BLUE);
    for k in [-1., 1.] {
        s.cube(k * 1.65, 1.23, 26., 0.098, 0.4, 0.087, FRAME);
        s.cube(k * 1.65, 1.44, 26., 0.74, 0.47, 0.09, FRAME);
        s.cube(k * 1.65, 1.44, 26.052, 0.676, 0.411, 0.02, 0x82b4c7);
        for j in 0..3 {
            s.cube(
                k * 1.65,
                1.51 - j as f32 * 0.086,
                26.067,
                0.435,
                0.019,
                0.008,
                IVORY,
            );
        }
    }
    // Slatted canopy and broad stone planter adjoining the library awning.
    s.cube(-10., 0.495, 44.05, 5.75, 0.99, 2.67, 0x9c9b91);
    s.cube(-10., 1.019, 44.05, 5.89, 0.082, 2.72, IVORY);
    s.cube(-10., 3.162, 40.62, 5.78, 0.276, 4.24, FRAME);
    for j in -12..=12 {
        s.cube(-10. + j as f32 * 0.204, 1.54, 42.63, 0.15, 3.08, 0.18, OAK);
    }
    s.cube(-10., 4.035, 38.42, 5.64, 1.47, 0.16, GREY);
    s.cube(-10., 4.42, 38.517, 5.64, 0.065, 0.04, BRASS);
    for k in [-1., 1.] {
        s.cube(-10. + k * 2.64, 1.552, 42.5, 0.21, 3.104, 0.263, FRAME);
        s.cube(-10. + k * 2.64, 1.552, 38.72, 0.21, 3.104, 0.263, FRAME);
        s.cube(-10. + k * 2.63, 1.262, 44.06, 0.48, 0.43, 2.6, 0x61703b);
        s.cube(10. + k * 2.06, 1.66, 42.7, 0.19, 3.32, 0.21, FRAME);
        s.cube(10. + k * 2.06, 1.66, 39.16, 0.19, 3.32, 0.21, FRAME);
        for j in 0..5 {
            s.cube(
                -10. + k * 2.62,
                1.46,
                43.06 + j as f32 * 0.49,
                0.47,
                0.22,
                0.45,
                0x516933,
            );
        }
    }
    s.cube(10., 3.17, 40.92, 4.54, 0.26, 4.41, FRAME);
    for x in [-10., 10.] {
        for j in -8..=8 {
            s.cube(x + j as f32 * 0.248, 2.994, 40.77, 0.182, 0.07, 3.98, OAK);
        }
    }
    // Reading rail and long shared table with real overhead clearances.
    for (z, h, d) in [(44.1, 1.405, 0.58), (40.94, 0.817, 1.62)] {
        s.cube(10., h + 0.052, z, 4.42, 0.104, d, OAK);
        s.cube(10., h + 0.052, z + d * 0.5, 4.43, 0.062, 0.023, BRASS);
        for side in [-1., 1.] {
            s.cube(10. + side * 1.94, h * 0.5, z, 0.13, h, d, FRAME);
            s.cube(10. + side * 1.94, 0.046, z, 0.57, 0.092, d + 0.18, GREY);
        }
    }
}

pub fn build(s: &mut Scene) {
    s.wall(CENTER.x, CENTER.y, BASE_X * 2., STAIR_END * 2.);
    s.origin = xyz(CENTER, 0.);
    houde::podium(s);
    s.origin = xyz(CENTER, DECK);
    lobby(s);
    envelope::build(s);
    s.origin = Vec3::ZERO;
}
