//! Estimated groups along actual kerbs. X/Z in campus metres, yaw faces away
//! from the road. The low bit is slot 0. A set bit leaves a vacant space.
use super::*;
use std::f32::consts::FRAC_PI_2;

const PITCH: f32 = 0.8;
#[derive(Clone, Copy)]
pub(crate) struct Row {
    pub center: Vec2,
    yaw: f32,
    capacity: u8,
    pedals: u8,
    gaps: u32,
}
const fn row(x: f32, z: f32, yaw: f32, capacity: u8, pedals: u8, gaps: u32) -> Row {
    Row {
        center: Vec2::new(x, z),
        yaw,
        capacity,
        pedals,
        gaps,
    }
}
pub(crate) const ROWS: &[Row] = &[
    row(-529.039, -184.684, -1.90109, 12, 3, 0x48), // 智园1-2舍
    row(-457.153, -79.016, 1.10348, 14, 3, 0x80),   // 智园4-5舍
    row(-443.4, 73.5, 0.0, 16, 5, 0x920),           // 教育超市
    row(-443.082, 163.075, -0.16515, 14, 2, 0x180), // 慧苑食堂
    row(-433.213, 358.993, 1.31464, 16, 4, 0xca0),  // 慧园5-6舍
    row(-344.4, -47.0, PI, 12, 3, 0x10),            // 智苑食堂
    row(-348.8, -7.9, 0.0, 11, 3, 0x30),            // 菜鸟驿站
    row(-379.4, 113.7, PI, 10, 3, 0x48),            // 慧园北口
    row(-385.4, 326.7, PI, 8, 1, 0x28),             // 慧园球场
    row(12.8, 79.0, 0.0, 5, 2, 0x0),                // 图书馆南门门岗
    row(416.4, 50.85, 0.0, 17, 4, 0x80),            // 越苑食堂
    row(266.7, 153.6, FRAC_PI_2, 18, 3, 0x2260),    // 越园1-2舍
    row(-462.103, -199.587, -0.17427, 13, 2, 0x190), // 智园8-10舍
    row(-317.0, -17.0, -FRAC_PI_2, 13, 4, 0x40),    // 智园12-13舍
    row(-424.99, 212.858, 1.87057, 11, 3, 0x50),    // 慧园1-2舍
    row(-443.137, 300.325, 1.48989, 12, 3, 0x318),  // 慧园3-4舍
    row(266.7, 246.0, FRAC_PI_2, 14, 2, 0xf0),      // 越园3-4舍
    row(266.7, 354.0, FRAC_PI_2, 19, 4, 0x34c0),    // 越园5-7舍
    row(265.869, 464.646, 1.58662, 13, 2, 0x98),    // 卓园1-2舍
    row(263.609, 607.473, 1.58662, 15, 4, 0x720),   // 卓园3-5舍
    row(-157.6, -229.4, 0.0, 24, 4, 0x40080),       // 博学西楼
    row(140.204, -224.28, 0.02352, 22, 3, 0x4820),  // 博学东楼
    row(20.4, -225.2, 0.0, 28, 4, 0x100100),        // 博学主楼
    row(-88.2, -159.8, -FRAC_PI_2, 18, 2, 0x808),   // 博学广场西
    row(73.05, -142.6, -FRAC_PI_2, 18, 3, 0x20),    // 博学广场东
    row(-70.9, 18.6, FRAC_PI_2, 11, 2, 0x88),       // 图书馆西侧
    row(74.9, 18.4, -FRAC_PI_2, 10, 3, 0x40),       // 图书馆东侧
    row(-20.8, 77.9, 0.0, 18, 4, 0x80),             // 图书馆南门西
    row(95.3, 162.4, FRAC_PI_2, 18, 2, 0x2020),     // 土建楼
    row(241.3, 254.6, -FRAC_PI_2, 16, 3, 0x80),     // 工科实验楼
    row(157.4, 326.7, PI, 10, 2, 0x4c),             // 多多驿站
    row(400.0, 83.8, 0.0, 17, 2, 0xc20),            // 文荟东门
    row(319.169, -298.218, -0.80865, 17, 4, 0xd00), // 雄楚门通道
    row(410.861, -229.542, 2.59593, 13, 3, 0x90),   // 立心楼
    row(322.0, 12.9, PI, 13, 2, 0x10),              // 化工学院
    row(152.0, -63.3, PI, 14, 2, 0x610),            // 理学院
    row(-262.7, 508.6, -FRAC_PI_2, 16, 2, 0x990),   // 南湖体育场
    row(-175.409, 420.629, 3.13567, 17, 3, 0x820),  // 体育馆
    row(-113.2, 622.0, -FRAC_PI_2, 9, 1, 0x58),     // 游泳馆
    row(-30.3, 683.0, -FRAC_PI_2, 11, 2, 0xa8),     // 卓越门
    row(46.4, 77.9, 0.0, 11, 2, 0x0),               // 图书馆南门东侧
];

impl Row {
    fn axis(self) -> Vec2 {
        Vec2::from_angle(self.yaw)
    }
    fn half(self) -> f32 {
        self.capacity as f32 * PITCH * 0.5
    }
    fn offset(self, slot: u8) -> f32 {
        (slot as f32 + 0.5) * PITCH - self.half()
    }
    pub fn slots(self) -> impl Iterator<Item = u8> {
        (0..self.capacity).filter(move |j| self.gaps & (1 << j) == 0)
    }
    pub fn position(self, slot: u8) -> Vec2 {
        self.center + self.axis() * self.offset(slot)
    }
}

// A loan identifies one physical bike for selection, animation, and return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bike {
    pub row: usize,
    pub slot: u8,
}
impl Bike {
    pub fn pedal(self) -> bool {
        let r = ROWS[self.row];
        self.slot < r.pedals.div_ceil(2) || self.slot >= r.capacity - r.pedals / 2
    }
    pub(super) fn seed(self) -> usize {
        self.row * 37 + self.slot as usize
    }
}
pub(super) fn nearest(p: Vec2) -> Option<Bike> {
    let mut best = None;
    let mut distance = 2.15f32.powi(2);
    for (i, &r) in ROWS.iter().enumerate() {
        let d = p - r.center;
        if d.length_squared() > (r.half() + 2.15).powi(2) {
            continue;
        }
        let axis = r.axis();
        let across = d.perp_dot(axis).powi(2);
        let along = d.dot(axis);
        for j in r.slots() {
            let dd = across + (along - r.offset(j)).powi(2);
            if dd < distance {
                best = Some(Bike { row: i, slot: j });
                distance = dd;
            }
        }
    }
    best
}

// Cache the height of each stall. Some rows sit on raised paving.
fn level(i: usize, slot: u8) -> f32 {
    static LEVELS: std::sync::OnceLock<Vec<Vec<f32>>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| {
        ROWS.iter()
            .map(|&r| {
                (0..r.capacity)
                    .map(|j| {
                        let p = r.position(j);
                        traversal::surface_height(p, 99.) + street::ground(p)
                    })
                    .collect()
            })
            .collect()
    })[i][slot as usize]
}
pub(super) fn paint(s: &mut Scene) {
    for (i, &r) in ROWS.iter().enumerate() {
        s.yaw = r.yaw;
        for j in 0..r.capacity {
            s.origin = xyz(r.position(j), level(i, j));
            // Pave the approach across the dormitory verge, including the
            // open gap in the middle of the row used for deliveries.
            if matches!(i, 11 | 16..=19)
                && (j < 2 || j + 2 >= r.capacity || i == 16 && (4..8).contains(&j))
            {
                s.floor(0., 2.84, PITCH, 3.68, 0.036, PAVING);
            }
            // A continuous parking strip with end caps and short stall ticks.
            s.floor(0., 0., PITCH + 0.002, 2.13, 0.044, 0x889898);
            for side in [-1., 1.] {
                s.floor(0., side * 1.04, PITCH, 0.05, 0.048, CREAM);
                s.floor(-PITCH / 2., side * 0.94, 0.04, 0.2, 0.049, CREAM);
            }
            if j == 0 || j == r.capacity - 1 {
                let x = if j == 0 { -0.38 } else { 0.38 };
                s.floor(x, 0., 0.05, 2.11, 0.05, CREAM);
            }
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
pub(super) fn parked(s: &mut Scene, g: &Game, focus: Vec2) {
    for (i, &r) in ROWS.iter().enumerate() {
        let d = r.center.distance_squared(focus);
        if d > (74. + r.half()).powi(2) {
            continue;
        }
        for j in r.slots() {
            let bike = Bike { row: i, slot: j };
            if g.borrowed == Some(bike) {
                continue;
            }
            let p = r.position(j);
            let dist = p.distance_squared(focus);
            if dist > 74. * 74. {
                continue;
            }
            // Small differences in steering and alignment without moving the pick point.
            let seed = bike.seed();
            let angle = r.yaw + (seed % 5) as f32 * 0.014 - 0.028;
            let at = xyz(p, level(i, j) + 0.036);
            s.origin = at;
            s.yaw = angle;
            s.oval(0., 0.011, 0., 0.194, 0.688, 0x748487);
            for z in [-0.55, 0.52] {
                s.oval(0., 0.013, z, 0.093, 0.176, 0x515d62);
            }
            cycles::parked(s, bike, at, angle, dist, g.lite);
        }
    }
}
pub(crate) fn map(mid: Vec2, k: f32, inset: bool) {
    for &r in ROWS {
        if inset && !((-606. ..-249.).contains(&r.center.x) && (-253. ..79.).contains(&r.center.y))
        {
            continue;
        }
        let p = mid + r.center * k;
        let v = r.axis() * (k * r.half()).max(1.55);
        for (w, col) in [(3.5, INK), (1.9, 0xff8146)] {
            draw_line(p.x - v.x, p.y - v.y, p.x + v.x, p.y + v.y, w, c(col));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rows_have_distinct_bikes_and_reachable_ends() {
        let mut used = Vec::new();
        for (i, &r) in ROWS.iter().enumerate() {
            assert!(r.capacity <= 32 && r.pedals < r.capacity);
            assert_eq!(
                r.slots().count(),
                r.capacity as usize - r.gaps.count_ones() as usize
            );
            assert!(r.slots().count() >= 5);
            for j in r.slots() {
                let p = r.position(j);
                for side in [-1., 1.] {
                    let approach = p + dir(r.yaw) * side * 1.16;
                    assert_eq!(nearest(approach), Some(Bike { row: i, slot: j }));
                }
                assert!(used.iter().all(|q: &Vec2| q.distance(p) > 0.79));
                used.push(p);
            }
        }
        assert!(nearest(pt(0., 0.)).is_none());
    }
    #[test]
    fn the_borrowed_bike_leaves_and_returns_to_its_own_space() {
        let mut g = Game::default();
        let pos = ROWS[9].center;
        let visible = |g: &Game| {
            let mut s = Scene::render_only();
            parked(&mut s, g, pos);
            s.parts
                .iter()
                .flat_map(|m| &m.vertices)
                .filter(|v| v.position.xz().distance(pos) < 0.32)
                .count()
        };
        let before = visible(&g);
        assert!(before > 0);
        g.borrowed = nearest(pos);
        assert_eq!(visible(&g), 0);
        g.borrowed = None;
        assert_eq!(visible(&g), before);
    }
}
