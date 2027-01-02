//! 武理飞车：三条经典路线及三条加长挑战，分赛道排名。
//! 从模式选择或工坊进入，独立处理驾驶输入、计时和判罚。
use super::*;

pub(crate) mod cockpit;
#[cfg(test)]
mod driving_tests;
mod endurance;
mod handling;
mod impact;
mod meeting;
mod pace;

pub(crate) const LAPS: u8 = 3;
const COUNTDOWN: f32 = 3.;
/// Half width kept between the car centre and a fence line.
const RAIL_GAP: f32 = 1.5;
/// How far ahead the guide starts calling the corner.
const CALL_AHEAD: f32 = 76.;
pub(crate) const NITRO_USES: u8 = 3;
const CONE_RADIUS: f32 = 1.55;
const BARRIER_RADIUS: f32 = 2.1;
const WALKER_RADIUS: f32 = 1.7;
const COUNSELOR_RADIUS: f32 = 1.9;
const NITRO_TIME: f32 = 2.2;
const NITRO_COOL: f32 = 12.;
const NITRO_TOP: f32 = 52.;
pub(crate) const BASE_TOP: f32 = 37.;
const CRASH_TITLE: &str = "马房山车神的来时路";
const DAMAGE_NOTICE: f32 = 1.2;
const SAME_CRASH: f32 = 0.45;
/// Seconds between counsellor spawns, low and high.
const COUNSELOR_GAP: (f32, f32) = (6.5, 11.5);

pub(crate) struct Gate {
    pub name: &'static str,
    pub at: Vec2,
    pub heading: f32,
    pub half: f32,
}

/// One circuit: a closed centreline, the gates on it and the obstacles.
pub(crate) struct Track {
    pub key: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub grid: Vec2,
    pub heading: f32,
    /// Fence offset from the centreline, i.e. the road half width.
    pub half: f32,
    pub pts: &'static [Vec2],
    pub gates: &'static [Gate],
    pub cones: &'static [Vec2],
    pub barriers: &'static [Vec2],
    /// Crossing points: centre on the road, walking axis and half span.
    pub crossings: &'static [(Vec2, Vec2, f32)],
}

// ---------------------------------------------------------------- track A: 中环
static A_PTS: [Vec2; 4] = [
    Vec2::new(-80., 87.),
    Vec2::new(84., 87.),
    Vec2::new(84., -217.),
    Vec2::new(-80., -217.),
];
static A_GATES: [Gate; 6] = [
    Gate {
        name: "起点 · 南环直道",
        at: Vec2::new(-20., 87.),
        heading: PI * 0.5,
        half: 5.4,
    },
    Gate {
        name: "东环直道",
        at: Vec2::new(84., 20.),
        heading: 0.,
        half: 5.8,
    },
    Gate {
        name: "东环北弯",
        at: Vec2::new(84., -150.),
        heading: 0.,
        half: 5.8,
    },
    Gate {
        name: "北环直道",
        at: Vec2::new(0., -217.),
        heading: -PI * 0.5,
        half: 5.8,
    },
    Gate {
        name: "西环直道",
        at: Vec2::new(-80., -150.),
        heading: PI,
        half: 5.8,
    },
    Gate {
        name: "西环南弯",
        at: Vec2::new(-80., 20.),
        heading: PI,
        half: 5.8,
    },
];
static A_CONES: [Vec2; 6] = [
    Vec2::new(18., 82.2),
    Vec2::new(38., 91.8),
    Vec2::new(-6., -212.2),
    Vec2::new(-34., -221.8),
    Vec2::new(-85.2, -58.),
    Vec2::new(-74.8, -96.),
];
static A_BARRIERS: [Vec2; 2] = [Vec2::new(84., -44.), Vec2::new(84., -196.)];
static A_CROSSINGS: [(Vec2, Vec2, f32); 3] = [
    (Vec2::new(84., 58.), Vec2::X, 5.2),
    (Vec2::new(-22., -217.), Vec2::Y, 5.2),
    (Vec2::new(-80., 58.), Vec2::X, 5.2),
];

// ------------------------------------------------------------ track B: 外环长线
// The south side is 校园大道, not one wide carriageway: east of x = 106 the
// avenue is split by a knee-high row of delineator posts and a planted
// island, and each through lane is only 3.2 m of clear asphalt. A 2.02 m car
// has +/-0.58 m in there, so the previous loop (which ran down the avenue
// centre to x = 254) drove straight into the flowers - hence 开不过去.
// The loop therefore stays on the undivided ring the campus actually has:
// y = 87 (12 m), x = 84 (12 m), y = -217 (12 m) and x = -250 (10.6 m), with
// the west roundabout at (-250, -217) kept as the one tight corner. The three
// square corners are cut with an 11 m arc so the car can carry speed through
// them instead of pivoting on the spot.
static B_PTS: [Vec2; 25] = [
    Vec2::new(4., 87.),
    // South-east corner, 11 m arc from the south straight round to x = 84.
    Vec2::new(73., 87.),
    Vec2::new(77.21, 86.16),
    Vec2::new(80.78, 83.78),
    Vec2::new(83.16, 80.21),
    Vec2::new(84., 76.),
    // East straight, then the same arc into the -217 straight.
    Vec2::new(84., -206.),
    Vec2::new(83.16, -210.21),
    Vec2::new(80.78, -213.78),
    Vec2::new(77.21, -216.16),
    Vec2::new(73., -217.),
    // West island (-250, -217): tarmac ring from the kerb stone at
    // r = 16.5 + 0.55 out to the rim at r = 26, so only 8.95 m of asphalt.
    // The arc sits on the ring's centre line (21.5) with half width 4.0.
    Vec2::new(-228.5, -217.),
    Vec2::new(-228.91, -212.81),
    Vec2::new(-230.14, -208.77),
    Vec2::new(-232.12, -205.06),
    Vec2::new(-234.8, -201.8),
    Vec2::new(-238.06, -199.12),
    Vec2::new(-241.77, -197.14),
    Vec2::new(-245.81, -195.91),
    Vec2::new(-250., -195.5),
    // West straight and the south-west arc back onto the avenue.
    Vec2::new(-250., 76.),
    Vec2::new(-249.16, 80.21),
    Vec2::new(-246.78, 83.78),
    Vec2::new(-243.21, 86.16),
    Vec2::new(-239., 87.),
];
static B_GATES: [Gate; 6] = [
    Gate {
        name: "起点 · 南门直道",
        at: Vec2::new(16., 87.),
        heading: PI * 0.5,
        half: 4.0,
    },
    Gate {
        name: "东环长直",
        at: Vec2::new(84., -60.),
        heading: 0.,
        half: 4.0,
    },
    Gate {
        name: "东环末段",
        at: Vec2::new(84., -180.),
        heading: 0.,
        half: 4.0,
    },
    Gate {
        name: "北外环长直",
        at: Vec2::new(-40., -217.),
        heading: -PI * 0.5,
        half: 4.0,
    },
    Gate {
        name: "西外环长直",
        at: Vec2::new(-250., -60.),
        heading: PI,
        half: 4.0,
    },
    Gate {
        name: "西门回场",
        at: Vec2::new(-120., 87.),
        heading: PI * 0.5,
        half: 4.0,
    },
];
static B_CONES: [Vec2; 8] = [
    Vec2::new(50., 83.7),
    Vec2::new(-60., 90.3),
    Vec2::new(80.7, -140.),
    Vec2::new(87.3, -20.),
    Vec2::new(40., -213.7),
    Vec2::new(-120., -220.3),
    Vec2::new(-246.7, -150.),
    Vec2::new(-253.3, 20.),
];
static B_BARRIERS: [Vec2; 3] = [
    Vec2::new(84., -120.),
    Vec2::new(-160., -217.),
    Vec2::new(-250., -160.),
];
static B_CROSSINGS: [(Vec2, Vec2, f32); 3] = [
    (Vec2::new(84., 30.), Vec2::X, 5.2),
    (Vec2::new(-90., -217.), Vec2::Y, 5.2),
    (Vec2::new(-250., 30.), Vec2::X, 5.2),
];

// --------------------------------------------------------- track C: 学府环线
/// The ring around the Boxue building, sampled from the road geometry.
static C_PTS: [Vec2; 29] = [
    Vec2::new(84., -217.),
    Vec2::new(-80., -217.),
    Vec2::new(-86., -244.),
    Vec2::new(-86., -280.),
    Vec2::new(-85.255_71, -290.964_2),
    Vec2::new(-83.035_55, -301.740_78),
    Vec2::new(-79.377_52, -312.145_42),
    Vec2::new(-74.344_215, -322.),
    Vec2::new(-68.021_74, -331.135_96),
    Vec2::new(-60.518_288, -339.396_97),
    Vec2::new(-51.962_25, -346.641_66),
    Vec2::new(-42.5, -352.746_12),
    Vec2::new(-32.293_46, -357.605_9),
    Vec2::new(-21.517_258, -361.137_76),
    Vec2::new(-10.355_78, -363.281_37),
    Vec2::new(1., -364.),
    Vec2::new(12.355_78, -363.281_37),
    Vec2::new(23.517_258, -361.137_76),
    Vec2::new(34.293_46, -357.605_9),
    Vec2::new(44.5, -352.746_12),
    Vec2::new(53.962_25, -346.641_66),
    Vec2::new(62.518_288, -339.396_97),
    Vec2::new(70.021_74, -331.135_96),
    Vec2::new(76.344_215, -322.),
    Vec2::new(81.377_52, -312.145_42),
    Vec2::new(85.035_55, -301.740_78),
    Vec2::new(87.255_71, -290.964_2),
    Vec2::new(88., -280.),
    Vec2::new(85., -244.),
];
static C_GATES: [Gate; 6] = [
    Gate {
        name: "起点 · 主楼北道",
        at: Vec2::new(50., -217.),
        heading: -PI * 0.5,
        half: 5.2,
    },
    Gate {
        name: "西侧上坡",
        at: Vec2::new(-85., -272.),
        heading: 0.,
        half: 5.2,
    },
    Gate {
        name: "壶底左弯",
        at: Vec2::new(-30., -359.),
        heading: PI * 0.5,
        half: 5.2,
    },
    Gate {
        name: "壶底右弯",
        at: Vec2::new(32., -359.),
        heading: PI * 0.5,
        half: 5.2,
    },
    Gate {
        name: "东侧下坡",
        at: Vec2::new(86., -294.),
        heading: PI,
        half: 5.2,
    },
    Gate {
        name: "主楼东道",
        at: Vec2::new(84., -240.),
        heading: PI,
        half: 5.2,
    },
];
static C_CONES: [Vec2; 5] = [
    Vec2::new(-40., -212.4),
    Vec2::new(20., -221.6),
    Vec2::new(-88.6, -262.),
    Vec2::new(90.6, -288.),
    Vec2::new(88., -230.),
];
static C_BARRIERS: [Vec2; 2] = [Vec2::new(-84., -300.), Vec2::new(84., -258.)];
static C_CROSSINGS: [(Vec2, Vec2, f32); 3] = [
    (Vec2::new(20., -217.), Vec2::Y, 5.2),
    (Vec2::new(-86., -262.), Vec2::X, 5.2),
    (Vec2::new(86., -258.), Vec2::X, 5.2),
];

pub(crate) static TRACKS: [Track; 3] = [
    Track {
        key: "中环经典",
        name: "中环经典",
        blurb: "南湖中环约 940 米，四个直角弯，练走线",
        grid: Vec2::new(-26., 87.),
        heading: PI * 0.5,
        half: 6.,
        pts: &A_PTS,
        gates: &A_GATES,
        cones: &A_CONES,
        barriers: &A_BARRIERS,
        crossings: &A_CROSSINGS,
    },
    Track {
        key: "外环长线",
        name: "外环长线",
        blurb: "绕校区外圈约 1.25 公里，长直道配一座环岛",
        grid: Vec2::new(4., 87.),
        heading: PI * 0.5,
        half: 4.,
        pts: &B_PTS,
        gates: &B_GATES,
        cones: &B_CONES,
        barriers: &B_BARRIERS,
        crossings: &B_CROSSINGS,
    },
    Track {
        key: "学府环线",
        name: "学府环线",
        blurb: "环博学主楼的弯道小环约 560 米，最考技术",
        grid: Vec2::new(66., -217.),
        heading: -PI * 0.5,
        half: 6.,
        pts: &C_PTS,
        gates: &C_GATES,
        cones: &C_CONES,
        barriers: &C_BARRIERS,
        crossings: &C_CROSSINGS,
    },
];

pub(crate) const COURSES: usize = TRACKS.len() + endurance::LONG.len();
pub(crate) const SELECT_KEYS: [KeyCode; COURSES] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
];

// Board order is shared by the picker, run ticket and finish receipt.
pub(crate) const BOARDS: [leaderboard::BoardKey; COURSES] = [
    leaderboard::BoardKey::RaceCentral,
    leaderboard::BoardKey::RaceOuter,
    leaderboard::BoardKey::RaceAcademy,
    leaderboard::BoardKey::RaceSouth,
    leaderboard::BoardKey::RaceDouble,
    leaderboard::BoardKey::RaceSwitchback,
];
fn ranked_board(i: usize) -> Option<leaderboard::BoardKey> {
    BOARDS.get(i).copied()
}

pub(crate) fn track(i: usize) -> &'static Track {
    TRACKS
        .get(i)
        .unwrap_or_else(|| &endurance::LONG[(i - TRACKS.len()).min(endurance::LONG.len() - 1)])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    Countdown,
    Running,
    /// The counsellor stopped the car: the clock runs, the car does not.
    Quiz,
    Finished,
    Crashed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tell {
    Go,
    Countdown,
    Gate(usize),
    Lap(u8),
    Finish,
}

#[derive(Clone, Copy)]
struct Walker {
    at: Vec2,
    axis: Vec2,
    span: f32,
    phase: f32,
    speed: f32,
    flee: f32,
}

impl Walker {
    fn walk(&mut self, dt: f32) {
        let facing = if self.axis.x + self.axis.y >= 0. {
            1.
        } else {
            -1.
        };
        self.phase += self.speed * dt * facing;
    }
    fn pos(self) -> Vec2 {
        self.at + self.axis * (self.phase.sin() * self.span)
    }
}

/// The counsellor standing in the road. Hitting them opens the quiz.
#[derive(Clone, Copy)]
pub(crate) struct Counselor {
    pub at: Vec2,
    pub face: f32,
    pub sway: f32,
}

/// Three anti-fraud questions behind the counsellor's popup.
#[derive(Clone, Copy)]
pub(crate) struct Quiz {
    /// 0 = the sign-in page, 1..=3 = question number, 4 = all three cleared.
    pub stage: u8,
    pub order: [usize; 3],
    /// Questions already used in this meeting, so a wrong answer gets a new one.
    pub seen: [bool; ASKS.len()],
    pub picked: [i8; 3],
    pub right: u8,
    /// Wrong attempts so far, shown under the question.
    pub tries: u8,
    /// Answer feedback: (correct?, seconds left). Input is ignored until it ends.
    pub flash: Option<(bool, f32)>,
    // Snapshot the submitted choice. A replacement is drawn immediately but
    // must not appear behind feedback belonging to the preceding question.
    submitted: Option<(usize, u8)>,
}

/// Feedback on the last answer, plus the running tally.
impl Quiz {
    pub(crate) fn feedback(&self) -> Option<(bool, f32)> {
        self.flash
    }
    fn question(&self) -> Option<&'static Ask> {
        if self.stage == 0 || self.stage > 3 {
            return None;
        }
        Some(&ASKS[self.order[usize::from(self.stage - 1)]])
    }
}

struct Ask {
    q: &'static str,
    opts: [&'static str; 3],
    right: u8,
}

static ASKS: [Ask; 10] = [
    Ask {
        q: "有人自称“教务处老师”加你微信，说奖学金要先交 99 元手续费",
        opts: [
            "先交钱，奖学金下来就赚了",
            "交一半，剩下的到账再补",
            "一律不信，学校发奖助学金从不收费",
        ],
        right: 2,
    },
    Ask {
        q: "兼职群里说“刷单返利”，先垫付 200 元，返 260 元",
        opts: [
            "垫一次试试，能回本就行",
            "刷单本身就是诈骗，直接退群举报",
            "先问对方要证件照片再决定",
        ],
        right: 1,
    },
    Ask {
        q: "“客服”说订单理赔要走流程，让你打开屏幕共享",
        opts: [
            "共享屏幕方便对方指导，可以开",
            "只共享购物页面，别的窗口关掉",
            "绝不共享，验证码和密码会被看光",
        ],
        right: 2,
    },
    Ask {
        q: "接到电话说“你的校园贷账户要注销，否则影响征信”",
        opts: [
            "按对方指引把额度转过去清空",
            "挂断，征信只在官方渠道查，绝不转账",
            "先转小额验证对方是不是真的",
        ],
        right: 1,
    },
    Ask {
        q: "同学借你的银行卡、电话卡去“走流水”，给 300 元好处费",
        opts: [
            "只是借卡，跟自己没关系",
            "可能构成帮信罪，卡被冻结还要担责",
            "只要不签字就没有责任",
        ],
        right: 1,
    },
    Ask {
        q: "“快递丢了，双倍理赔”但要你先交 500 元保证金",
        opts: [
            "理赔都要保证金，先交了",
            "只交 100 元试试水",
            "正规理赔不会先收费，直接挂断",
        ],
        right: 2,
    },
    Ask {
        q: "网上兼职“打字员”，入职要先交押金和培训费",
        opts: [
            "先交押金，反正能赚回来",
            "先交培训费，押金之后再说",
            "凡是要先交钱的兼职，都是诈骗",
        ],
        right: 2,
    },
    Ask {
        q: "好友微信突然借钱，说手机被限制只能打字",
        opts: [
            "关系好，直接转过去",
            "打个语音或电话核实，再决定",
            "让他发个收款码就转",
        ],
        right: 1,
    },
    Ask {
        q: "视频通话里“辅导员”要你紧急转账，画面有点糊",
        opts: [
            "视频都看到了，肯定是真的",
            "挂断，用另一个渠道当面或电话核实",
            "先转一半表示配合",
        ],
        right: 1,
    },
    Ask {
        q: "短信说“助学贷款逾期”，附了链接让你登录处理",
        opts: [
            "点开链接登录看看欠多少",
            "回复短信问清楚再说",
            "不点链接，去官方 App 或资助中心核实",
        ],
        right: 2,
    },
];

pub(crate) struct Race {
    pub active: bool,
    /// Course index, including the endurance routes.
    pub track: usize,
    phase: Phase,
    countdown: f32,
    /// Index of the gate the player must cross next. 0 closes the lap.
    pub next: usize,
    pub lap: u8,
    pub clock: f32,
    pub lap_clock: f32,
    pub splits: [f32; LAPS as usize],
    pub best: Option<f32>,
    pub penalty: f32,
    added_ms: u32,
    pub flash: f32,
    /// Cooldown before the next "hit the fence" call-out.
    pub wall: f32,
    // Several probes may resolve the same crash in successive physics steps.
    hurt_timer: f32,
    hit_loss: f32,
    /// Smoothed steering input, kept for the wheel angle.
    pub steer: f32,
    reverse_delay: f32,
    pub(crate) chassis: handling::Chassis,
    // Session records never carry from the short course to a longer circuit.
    records: [Option<f32>; COURSES],
    traces: [pace::Trace; COURSES],
    pace: pace::Pace,
    pub(crate) previous_view: bool,
    pub wrong: f32,
    /// Nitro charges left this race, the burn timer and the recharge timer.
    pub nitro: u8,
    pub boost: f32,
    pub cool: f32,
    pub quiz: Option<Quiz>,
    /// Result of the finished meeting (right answers, wrong attempts).
    pub quiz_done: Option<(u8, u8)>,
    pub counselor: Option<Counselor>,
    spawn: f32,
    rng: u64,
    prev: Vec2,
    cones: Vec<Option<impact::Flight>>,
    barriers: Vec<Option<impact::Flight>>,
    encounter: Option<(Counselor, impact::Flight)>,
    walkers: Vec<Walker>,
}

impl Default for Race {
    fn default() -> Self {
        Self::build(0, false)
    }
}

impl Race {
    fn build(index: usize, active: bool) -> Self {
        let t = track(index);
        Self {
            active,
            track: index,
            phase: Phase::Countdown,
            countdown: if active { COUNTDOWN } else { 0. },
            next: 1,
            lap: 1,
            clock: 0.,
            lap_clock: 0.,
            splits: [0.; LAPS as usize],
            best: None,
            penalty: 0.,
            added_ms: 0,
            flash: 0.,
            wall: 0.,
            hurt_timer: 0.,
            hit_loss: 0.,
            steer: 0.,
            reverse_delay: 0.,
            chassis: Default::default(),
            records: [None; COURSES],
            traces: Default::default(),
            pace: Default::default(),
            previous_view: false,
            wrong: 0.,
            nitro: NITRO_USES,
            boost: 0.,
            cool: 0.,
            quiz: None,
            quiz_done: None,
            counselor: None,
            spawn: COUNSELOR_GAP.0,
            rng: 0x9e37_79b9_7f4a_7c15,
            prev: t.grid,
            cones: vec![None; t.cones.len()],
            barriers: vec![None; t.barriers.len()],
            encounter: None,
            walkers: t
                .crossings
                .iter()
                .enumerate()
                .map(|(i, (at, axis, span))| Walker {
                    at: *at,
                    axis: *axis,
                    span: *span,
                    phase: 0.6 + i as f32 * 1.7,
                    speed: 0.5 + 0.12 * i as f32,
                    flee: 0.,
                })
                .collect(),
        }
    }
    pub(crate) fn start(index: usize, seed: u64) -> Self {
        let mut r = Self::build(index, true);
        r.rng = seed | 1;
        r
    }
    pub(crate) fn stop(&mut self) {
        *self = self.between_rounds();
    }
    pub(crate) fn phase(&self) -> Phase {
        self.phase
    }
    /// Countdown, quiz and finish all hold the car still or coast it out.
    pub(crate) fn released(&self) -> bool {
        matches!(self.phase, Phase::Running)
    }
    pub(crate) fn finished(&self) -> bool {
        self.phase == Phase::Finished
    }
    pub(crate) fn ended(&self) -> bool {
        matches!(self.phase, Phase::Finished | Phase::Crashed)
    }
    // Independent from the packed weapon word. Match the race phases in touch.js.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn touch_state(&self) -> i32 {
        if !self.active {
            return -20;
        }
        if self.encounter.is_some() {
            return -27;
        }
        if let Some(q) = &self.quiz {
            return if q.stage == 0 { -23 } else { -24 };
        }
        match self.phase {
            Phase::Countdown => -21,
            Phase::Running => -22,
            Phase::Quiz => -24,
            Phase::Finished => -25,
            Phase::Crashed => -28,
        }
    }
    pub(crate) fn quiz_active(&self) -> bool {
        self.quiz.is_some()
    }
    pub(crate) fn done_laps(&self) -> u8 {
        self.splits.iter().filter(|s| **s > 0.).count() as u8
    }
    /// Countdown text: "3", "2", "1" or "出发". Empty once running.
    pub(crate) fn prompt(&self) -> &'static str {
        if self.phase != Phase::Countdown {
            return "";
        }
        match self.countdown.ceil() as i32 {
            i if i >= 4 => "3",
            3 => "3",
            2 => "2",
            1 => "1",
            _ => "出发",
        }
    }
    fn lap_times_ms(&self) -> [u32; LAPS as usize] {
        self.splits.map(|secs| (secs * 1000.).round() as u32)
    }

    fn penalize(&mut self, seconds: f32) {
        self.penalty += seconds;
        self.flash = 1.6;
        if self.phase == Phase::Running {
            self.break_streak();
            self.added_ms = self
                .added_ms
                .saturating_add((seconds * 1000.).round() as u32);
            self.clock += seconds;
            self.lap_clock += seconds;
        }
    }
    #[cfg(test)]
    pub(crate) fn reset(&mut self) {
        let (best, index) = (self.best, self.track);
        *self = Self {
            best,
            ..Self::build(index, true)
        };
    }
    fn rand(&mut self) -> f32 {
        self.rng = self
            .rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.rng >> 40) as f32) / 16_777_216.
    }
    /// Burn a nitro charge. False while cooling or when the bottle is empty.
    pub(crate) fn burn(&mut self) -> bool {
        if self.nitro == 0 || self.cool > 0. || !self.released() {
            return false;
        }
        self.nitro -= 1;
        self.boost = NITRO_TIME;
        self.cool = NITRO_COOL;
        true
    }
    fn restart_on(&mut self, index: usize, seed: u64) {
        let mut records = self.records;
        if self.active {
            records[self.track] = self.best;
        }
        *self = Self {
            traces: std::mem::take(&mut self.traces),
            previous_view: self.previous_view,
            best: records[index],
            records,
            ..Self::start(index, seed)
        };
    }

    /// One answer key (0, 1, 2). A right answer locks in and moves on after the
    /// feedback pause; a wrong one swaps in another question from the bank and
    /// asks it again, so the meeting ends only once all three are understood.
    pub(crate) fn answer(&mut self, pick: u8) -> bool {
        if pick > 2 {
            return false;
        }
        let r = self.rand();
        let Some(q) = self.quiz.as_mut() else {
            return false;
        };
        if q.stage == 0 || q.stage > 3 || q.flash.is_some() {
            return false;
        }
        let slot = usize::from(q.stage - 1);
        q.submitted = Some((q.order[slot], pick));
        if ASKS[q.order[slot]].right == pick {
            q.picked[slot] = pick as i8;
            q.right += 1;
            q.flash = Some((true, 0.75));
            return false;
        }
        q.tries = q.tries.saturating_add(1);
        q.picked[slot] = -1;
        q.flash = Some((false, 1.45));
        // Draw a fresh question the player has not seen in this meeting.
        let mut next = (r * ASKS.len() as f32) as usize % ASKS.len();
        for _ in 0..ASKS.len() {
            if !q.seen[next] {
                break;
            }
            next = (next + 1) % ASKS.len();
        }
        q.seen[next] = true;
        q.order[slot] = next;
        false
    }
    /// Count down the answer feedback and move the meeting on: a right answer
    /// steps to the next question (and closes the popup after the third), a
    /// wrong one simply clears the choice so the replacement question can be
    /// answered. The race clock keeps ticking throughout.
    fn advance_quiz(&mut self, dt: f32) {
        let Some(q) = self.quiz.as_mut() else {
            return;
        };
        let Some((ok, left)) = q.flash else {
            return;
        };
        let left = left - dt;
        if left > 0. {
            q.flash = Some((ok, left));
            return;
        }
        q.flash = None;
        q.submitted = None;
        if !ok {
            q.picked[usize::from(q.stage - 1)] = -1;
            return;
        }
        q.stage += 1;
        if q.stage > 3 {
            q.stage = 4;
        } else {
            q.picked[usize::from(q.stage - 1)] = -1;
        }
    }
    /// True while the third answer is confirmed and the popup is closing.
    pub(crate) fn quiz_cleared(&self) -> bool {
        self.quiz.is_some_and(|q| q.stage > 3)
    }
    fn close_quiz(&mut self) {
        self.quiz_done = self.quiz.map(|q| (q.right, q.tries));
        self.quiz = None;
        self.encounter = None;
        self.phase = Phase::Running;
        self.spawn = COUNSELOR_GAP.0 + self.rand() * (COUNSELOR_GAP.1 - COUNSELOR_GAP.0);
    }
    fn open_quiz(&mut self) {
        self.break_streak();
        self.phase = Phase::Quiz;
        self.boost = 0.;
        self.counselor = None;
        let mut order = [0usize; 3];
        let mut seen = [false; ASKS.len()];
        for (i, slot) in order.iter_mut().enumerate() {
            let mut pick = (self.rand() * ASKS.len() as f32) as usize % ASKS.len();
            while seen[pick] {
                pick = (pick + 1 + i) % ASKS.len();
            }
            seen[pick] = true;
            *slot = pick;
        }
        self.quiz = Some(Quiz {
            stage: 0,
            order,
            seen,
            picked: [-1; 3],
            right: 0,
            tries: 0,
            flash: None,
            submitted: None,
        });
    }
    fn spawn_counselor(&mut self, t: &'static Track) {
        let n = t.pts.len();
        // Sampling by arc length keeps a densely subdivided bend from
        // attracting most meetings. Leave braking distance at the first sighting.
        let length: f32 = (0..n).map(|i| leg(t, i).3).sum();
        for _ in 0..24 {
            let mut remaining = self.rand() * length;
            for i in 0..n {
                let (a, _, d, len) = leg(t, i);
                if remaining >= len {
                    remaining -= len;
                    continue;
                }
                let at = a + d * remaining + d.perp() * (self.rand() * 2. - 1.) * (t.half - 2.6);
                if self.prev.distance_squared(at) > 72. * 72.
                    && t.gates
                        .iter()
                        .all(|g| g.at.distance_squared(at) > 24. * 24.)
                    && t.barriers
                        .iter()
                        .chain(t.cones)
                        .all(|p| p.distance_squared(at) > 12. * 12.)
                    && t.crossings
                        .iter()
                        .all(|(p, _, _)| p.distance_squared(at) > 10. * 10.)
                {
                    self.counselor = Some(Counselor {
                        at,
                        face: d.x.atan2(-d.y) + PI,
                        sway: self.rand() * 6.,
                    });
                    return;
                }
                break;
            }
        }
        // If no safe position exists, leave this interval empty.
    }

    /// One simulation step. `from`/`to` are the car positions around the step.
    fn tick(&mut self, dt: f32, from: Vec2, to: Vec2, t: &'static Track) -> Option<Tell> {
        self.prev = to;
        self.flash = (self.flash - dt).max(0.);
        self.wall = (self.wall - dt).max(0.);
        self.hurt_timer = (self.hurt_timer - dt).max(0.);
        self.boost = (self.boost - dt).max(0.);
        self.cool = (self.cool - dt).max(0.);
        impact::advance_props(t, &mut self.cones, &mut self.barriers, to, dt);
        if let Some((_, flight)) = &mut self.encounter {
            flight.step(t, dt);
            if flight.age >= impact::REVEAL {
                self.encounter = None;
            }
        }
        for w in &mut self.walkers {
            w.flee = (w.flee - dt).max(0.);
            if w.flee <= 0. {
                w.walk(dt);
            }
        }
        if let Some(c) = self.counselor.as_mut() {
            c.sway += dt;
        }
        match self.phase {
            Phase::Countdown => {
                self.countdown -= dt;
                if self.countdown <= 0. {
                    self.phase = Phase::Running;
                    self.sample(to);
                    return Some(Tell::Go);
                }
                Some(Tell::Countdown)
            }
            Phase::Quiz => {
                // The clock keeps running: the answering time is the penalty.
                self.clock += dt;
                self.lap_clock += dt;
                self.penalty += dt;
                self.sample(to);
                self.advance_quiz(dt);
                if self.quiz_cleared() {
                    self.close_quiz();
                }
                None
            }
            Phase::Running => {
                self.clock += dt;
                self.lap_clock += dt;
                self.spawn -= dt;
                if self.spawn <= 0. && self.counselor.is_none() {
                    self.spawn =
                        COUNSELOR_GAP.0 + self.rand() * (COUNSELOR_GAP.1 - COUNSELOR_GAP.0);
                    self.spawn_counselor(t);
                }
                let gate = &t.gates[self.next];
                if !crossed(gate, from, to) {
                    self.sample(to);
                    return None;
                }
                // Compare both cars at the crossing, not at the next rendered frame.
                let axis = dir(gate.heading);
                let tail = ((to - gate.at).dot(axis) / (to - from).dot(axis)).clamp(0., 1.);
                let carry = dt * tail;
                self.mark_gate(self.lap_clock - carry, to.lerp(from, tail));
                if self.track >= TRACKS.len()
                    && self.pace.streak > 0
                    && self.pace.streak.is_multiple_of(3)
                {
                    self.nitro = (self.nitro + 1).min(NITRO_USES);
                }
                if self.next > 0 {
                    self.sample(to);
                    self.next = if self.next == t.gates.len() - 1 {
                        0
                    } else {
                        self.next + 1
                    };
                    return Some(Tell::Gate(self.next));
                }
                // Give the fraction after the finish line to the next lap.
                self.lap_clock -= carry;
                self.splits[usize::from(self.lap - 1)] = self.lap_clock;
                let lap = self.lap_clock;
                self.best = Some(self.best.map_or(lap, |b| b.min(lap)));
                if self.lap >= LAPS {
                    self.clock -= carry;
                    self.phase = Phase::Finished;
                    return Some(Tell::Finish);
                }
                self.lap += 1;
                self.lap_clock = carry;
                self.next = 1;
                Some(Tell::Lap(self.lap))
            }
            Phase::Finished | Phase::Crashed => None,
        }
    }
}

/// One leg of the closed loop: start, end, unit direction and length.
pub(crate) fn leg(t: &Track, i: usize) -> (Vec2, Vec2, Vec2, f32) {
    let n = t.pts.len();
    let a = t.pts[i % n];
    let b = t.pts[(i + 1) % n];
    let span = b - a;
    let len = span.length().max(0.001);
    (a, b, span / len, len)
}

/// Index of the leg the car is closest to.
pub(crate) fn leg_at(t: &Track, p: Vec2) -> usize {
    (0..t.pts.len())
        .min_by(|a, b| {
            let gap = |i: usize| {
                let (a0, b0, _, _) = leg(t, i);
                let ab = b0 - a0;
                let u = ((p - a0).dot(ab) / ab.length_squared()).clamp(0., 1.);
                (a0 + ab * u).distance(p)
            };
            gap(*a).total_cmp(&gap(*b))
        })
        .unwrap_or(0)
}

/// Measure the actual road between projections, including the finish wrap.
pub(crate) fn route_to(t: &Track, from: Vec2, to: Vec2, mut draw: impl FnMut(Vec2, Vec2)) -> f32 {
    let first = leg_at(t, from);
    let last = leg_at(t, to);
    let mut metres = 0.;
    for step in 0..=t.pts.len() {
        let i = (first + step) % t.pts.len();
        let (a, _, d, len) = leg(t, i);
        let u = if step == 0 {
            (from - a).dot(d).clamp(0., len)
        } else {
            0.
        };
        let v = (to - a).dot(d).clamp(0., len);
        let end = i == last && v >= u;
        let stop = if end { v } else { len };
        if stop > u {
            draw(a + d * u, a + d * stop);
            metres += stop - u;
        }
        if end {
            break;
        }
    }
    metres
}

/// Where the road goes: the signed turn and the distance to the bend.
pub(crate) fn track_guide(t: &'static Track, p: Vec2, face: f32) -> (f32, f32) {
    let here = leg_at(t, p);
    let (_, end, heading, _) = leg(t, here);
    let along = (end - p).dot(heading).max(0.);
    // The outer loop has short arc segments. Read through the curve so
    // a 90 degree bend is not announced as a sequence of 11 degree nudges.
    let mut next = heading;
    let mut distance = along;
    for i in 1..t.pts.len() {
        if distance > CALL_AHEAD {
            break;
        }
        let (_, _, out, len) = leg(t, here + i);
        if heading.dot(out) < 0.999 {
            next = out;
        }
        if len > 25. || heading.dot(next) < 0.08 {
            break;
        }
        distance += len;
    }
    let ahead = dir(face);
    let turn = ahead.perp().dot(next).atan2(ahead.dot(next));
    (turn, along)
}

/// Keep the car between the fences: returns the corrected position and the
/// inward wall normal when a boundary is crossed.
///
/// Every leg of the loop is a straight strip `±keep` wide. Fixing the car
/// along the leg normal (instead of snapping to the nearest point of the
/// centreline) means a corner can never throw the car across the track: the
/// old distance-to-polyline test resolved to the corner vertex, which could
/// hop the car to the far side of the bend. The strips are extended by `keep`
/// so neighbouring legs cover the corners, and a few passes settle them.
pub(crate) fn wall_hit(t: &'static Track, p: Vec2) -> Option<(Vec2, Vec2)> {
    let keep = (t.half - RAIL_GAP).max(1.2);
    let mut q = p;
    let mut normal = Vec2::ZERO;
    for _ in 0..6 {
        // The road is the union of the leg strips. Inside any of them means the
        // car is still on the tarmac; otherwise take the smallest sideways
        // correction, so a parallel leg on the far side cannot drag it across.
        let mut best: Option<(f32, Vec2, Vec2)> = None;
        let mut inside = false;
        for i in 0..t.pts.len() {
            let (a, _, d, len) = leg(t, i);
            let n = d.perp();
            let rel = q - a;
            let along = rel.dot(d);
            let side = rel.dot(n);
            let over = side.abs() - keep;
            if over <= 0.001 && (-keep..=len + keep).contains(&along) {
                inside = true;
                break;
            }
            if over <= 0. {
                continue;
            }
            // A leg the car has already driven past is a worse match than the
            // one it is actually beside.
            let reach = if along < 0. {
                -along
            } else if along > len {
                along - len
            } else {
                0.
            };
            let cost = over + reach * 0.5;
            if best.is_none_or(|b| cost < b.0) {
                best = Some((
                    cost,
                    n * (-(over + 0.02) * side.signum()),
                    if side > 0. { -n } else { n },
                ));
            }
        }
        if inside {
            return if normal == Vec2::ZERO {
                None
            } else {
                Some((q, normal))
            };
        }
        let (_, shift, inward) = best?;
        q += shift;
        normal = inward;
    }
    if normal == Vec2::ZERO {
        return None;
    }
    Some((q, normal))
}

/// Wall response: place the car back inside and kill the speed going into
/// the barrier, then scrub a little of what is left.
#[cfg(test)]
pub(crate) fn wall_arrest(t: &'static Track, p: Vec2, v: Vec2) -> Option<(Vec2, Vec2)> {
    let (fixed, normal) = wall_hit(t, p)?;
    Some((fixed, rail_velocity(v, normal)))
}

fn rail_velocity(v: Vec2, normal: Vec2) -> Vec2 {
    let into = v.dot(normal);
    // Glancing blows lose only the normal component. Avoid a fixed 14%
    // friction tax per frame while rubbing along a fence.
    let impact = (-into).max(0.);
    let tangent = v - normal * into;
    // Soft contact absorbs the hit. A hard impact gives one short kick;
    // sliding into the opposite rail at low speed cannot start a second bounce.
    let rebound = ((impact - 4.).max(0.) * 0.12).min(2.4);
    let scrub = (impact * 0.014).min(0.38);
    tangent * (1. - scrub) + normal * (into.max(0.) + rebound)
}

fn crossed(g: &Gate, from: Vec2, to: Vec2) -> bool {
    let d = dir(g.heading);
    let before = (from - g.at).dot(d);
    let after = (to - g.at).dot(d);
    before < 0.
        && after >= 0.
        && (from.lerp(to, -before / (after - before)) - g.at)
            .dot(d.perp())
            .abs()
            <= g.half
}

impl Game {
    pub(crate) fn start_race(&mut self) {
        let index = self.journal.workshop.track;
        self.start_circuit(if index < COURSES {
            index
        } else {
            TRACKS.len() - 1
        });
    }
    pub(crate) fn start_circuit(&mut self, index: usize) {
        self.journal.workshop.track = index;
        self.journal.workshop.preview = 0;
        self.clear_activity();
        self.wildlife.watching = false;
        self.deliveries.tracking = None;
        self.dorm = None;
        self.path.clear();
        self.challenge = None;
        self.trial = false;
        self.bird = false;
        self.mode = PlayMode::Race;
        self.park_vehicle();
        // The workshop can launch directly from a populated daily scene.
        // Drop its live actors and lane bodies before the countdown, so they
        // cannot remain frozen on the circuit or resume with stale velocities.
        self.crowd = Default::default();
        self.traffic = Default::default();
        #[cfg(local_guest)]
        {
            self.guest = None;
        }
        #[cfg(local_mj)]
        {
            self.mj = None;
        }
        self.driving = true;
        self.race.previous_view = self.roam_view();
        self.first_person = true;
        let seed = (self.time * 1_000.) as u64 ^ 0x5f3a_2b91;
        self.race.restart_on(index, seed);
        self.place_on_grid();
        let name = track(index).name;
        self.say(format!("武理飞车  /  {name}  /  三圈计时赛"));
    }
    pub(crate) fn place_on_grid(&mut self) {
        let t = track(self.race.track);
        self.p = t.grid;
        self.h = traversal::vehicle_ground(t.grid);
        self.face = t.heading;
        self.yaw = t.heading;
        self.velocity = Vec2::ZERO;
        self.vy = 0.;
        self.suspension = Default::default();
        self.chase.reset();
        self.downed = 0.;
        self.motion.wall_hit = Default::default();
        if self.race.phase == Phase::Countdown {
            self.health = 100.;
            self.damage_flash = 0.;
        }
        self.pursuit = None;
        self.thrown = None;
        self.race.chassis = Default::default();
        self.race.prev = t.grid;
    }
    pub(crate) fn stop_race(&mut self) {
        self.first_person = self.race.previous_view;
        self.race.stop();
        // Race injuries must never trigger a second accident on foot in Daily.
        self.motion.wall_hit = Default::default();
        self.health = 100.;
        self.damage_flash = 0.;
        self.driving = false;
        self.bike = false;
        self.velocity = Vec2::ZERO;
        self.h = traversal::vehicle_ground(self.p);
        self.suspension = Default::default();
        if self.mode == PlayMode::Race {
            self.mode = PlayMode::Daily;
        }
        self.say("已结束飞车挑战".into());
    }
    /// Race input: throttle and steering never reach the walking controller.
    pub(crate) fn drive_keys(&mut self, input: &controls::Controls) -> (f32, f32, bool) {
        let down = |k: KeyCode| input.down(k);
        // A held accelerator must not cancel the service brake on a second finger.
        let throttle = down(KeyCode::W) || down(KeyCode::Up);
        let pedal = down(KeyCode::S) || down(KeyCode::Down);
        let gas = if pedal {
            -1.
        } else {
            u8::from(throttle) as f32
        };
        if pedal && throttle {
            self.race.reverse_delay = 0.18;
        }
        let steer = (down(KeyCode::D) || down(KeyCode::Right)) as i8 as f32
            - (down(KeyCode::A) || down(KeyCode::Left)) as i8 as f32;
        // The web stick is analogue, never synthesises A/D, and does not
        // interfere with the keyboard or the independently held pedals.
        #[cfg(target_arch = "wasm32")]
        let steer = if steer == 0. {
            controls::nanhu_touch(-26).clamp(-1000, 1000) as f32 * 0.001
        } else {
            steer
        };
        let brake = down(KeyCode::Space);
        (gas, steer, brake)
    }
    pub(crate) fn tick_race(&mut self, dt: f32, scene: &Scene, input: &controls::Controls) {
        self.props.step(dt);
        self.time += dt;
        self.ttl -= dt;
        self.nearby_solids(scene);
        self.suspension.drive = Vec2::ZERO;
        let (gas, steer, brake) = self.drive_keys(input);
        if is_key_pressed(KeyCode::Backspace) {
            self.stop_race();
            return;
        }
        // Before the lights go out the circuit can still be swapped: T cycles,
        // 1–3 pick classic routes, 4–6 pick a longer challenge.
        if matches!(self.race.phase(), Phase::Countdown) {
            let mut pick = None;
            if is_key_pressed(KeyCode::T) {
                pick = Some((self.race.track + 1) % COURSES);
            }
            for (i, key) in SELECT_KEYS.into_iter().enumerate() {
                if controls::command_pressed(key) {
                    pick = Some(i);
                }
            }
            if let Some(i) = pick {
                self.journal.workshop.track = i;
                self.journal.workshop.preview = 0;
                let seed = (self.time * 1_000.) as u64 ^ 0x5f3a_2b91;
                self.race.restart_on(i, seed);
                self.place_on_grid();
                let t = track(i);
                self.say(format!(
                    "赛道 {} / {}  /  {}  /  {}",
                    i + 1,
                    COURSES,
                    t.name,
                    t.blurb
                ));
            }
        }
        if is_key_pressed(KeyCode::R) {
            let index = self.race.track;
            let seed = (self.time * 1_000.) as u64 ^ 0x5f3a_2b91;
            self.race.restart_on(index, seed);
            self.place_on_grid();
            self.say("重新开始".into());
        }
        if self.race.phase == Phase::Crashed {
            return;
        }
        if self.race.quiz_active() {
            // Lock driving immediately, but do not let held pedals or a
            // stray tap accept a question before its controls are visible.
            if self.race.encounter.is_none() {
                self.quiz_keys(input.dragging());
            }
            self.race.steer += (0. - self.race.steer) * (1. - (-14. * dt).exp());
            self.yaw = self.face;
            self.velocity = Vec2::ZERO;
            self.race_step(dt, self.p, scene);
            if let Some((right, tries)) = self.race.quiz_done.take() {
                self.say(format!(
                    "周会结束  /  答对 {right} / 3  /  答错 {tries} 次  /  继续比赛"
                ));
            }
            return;
        }
        if self.race.released() && is_key_pressed(KeyCode::F) {
            self.recover_race();
            return;
        }
        // A brake input always overrides a pending or active nitro burst.
        if brake || gas < 0. {
            self.race.boost = 0.;
        } else if (is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift))
            && self.race.burn()
        {
            let left = self.race.nitro;
            self.say(format!("氮气加速  /  还剩 {left} 次"));
        }
        self.advance_car(dt, scene, gas, steer, brake);
    }

    // Short look-ahead along actual travel, not the nose of a sliding car.
    // Only warn about hazards projected to occupy the player's lane.
    fn race_hazard(&self) -> Option<(&'static str, f32)> {
        let r = &self.race;
        let speed = self.velocity.length();
        if speed < 6. || self.velocity.dot(dir(self.face)) < 0. {
            return None;
        }
        let axis = self.velocity / speed;
        let mut nearest = None;
        let mut check = |name, position: Vec2, radius: f32| {
            let rel = position - self.p;
            let d = rel.dot(axis);
            if d > 0.
                && d <= speed * 1.65
                && rel.dot(axis.perp()).abs() <= radius + 0.25
                && nearest.is_none_or(|(_, prev)| d < prev)
            {
                nearest = Some((name, d));
            }
        };
        let t = track(r.track);
        for (at, flight) in t.barriers.iter().zip(&r.barriers) {
            if flight.is_none() {
                check("路障", *at, BARRIER_RADIUS);
            }
        }
        for (at, flight) in t.cones.iter().zip(&r.cones) {
            if flight.is_none() {
                check("锥桶", *at, CONE_RADIUS);
            }
        }
        if let Some(c) = r.counselor {
            check("辅导员", c.at, COUNSELOR_RADIUS);
        }
        for w in &r.walkers {
            if w.flee > 0. {
                continue;
            }
            let eta = (w.at - self.p).dot(axis) / speed;
            if (0. ..=1.65).contains(&eta) {
                let mut predicted = *w;
                predicted.walk(eta);
                check("行人", predicted.pos(), WALKER_RADIUS);
            }
        }
        nearest
    }

    fn advance_car(&mut self, dt: f32, scene: &Scene, gas: f32, steer: f32, brake: bool) {
        let old = self.p;
        if self.race.released() {
            // Resolve tyre forces and body collision together, also on slower phones.
            let steps = (dt * 120.).ceil().clamp(1., 12.) as u32;
            let step = dt / steps as f32;
            for _ in 0..steps {
                let previous = self.face;
                self.drive_race(step, gas, steer, brake);
                let proposed = self.face;
                self.limit_vehicle_turn(previous);
                if (self.face - proposed).abs() > 0.0001 {
                    self.race.chassis.yaw_rate = 0.;
                }
                self.vehicle_step(step);
                // Racing bypasses the daily traffic pass that usually consumes
                // this contact. Use its normal speed, not daily damage scaling.
                let solid = std::mem::take(&mut self.motion.wall_hit);
                self.clamp_track();
                self.hurt_driver(solid.speed);
                if self.race.phase == Phase::Crashed {
                    return;
                }
            }
        } else if self.race.finished() {
            self.velocity *= (-2.4 * dt).exp();
        } else {
            self.velocity = Vec2::ZERO;
        }
        self.yaw = self.face;
        if self.p.abs().max_element() > 1599. {
            self.place_on_grid();
            return;
        }
        // Kerbs, wet patches and fixture rebounds without the daily incident hooks.
        self.velocity *= self
            .suspension
            .step(old, self.p, self.face, dt, true, false);
        self.suspension
            .follow_grade([old, self.p], dir(self.face), self.h, true, false, dt);
        self.phase += self.p.distance(old) * 1.85;
        self.race_step(dt, old, scene);
    }

    fn recover_race(&mut self) {
        if !self.race.released() {
            return;
        }
        // Use the last *credited* gate, never the next one. No free skips.
        let t = track(self.race.track);
        let gate = &t.gates[(self.race.next + t.gates.len() - 1) % t.gates.len()];
        self.p = gate.at;
        self.face = gate.heading;
        self.yaw = gate.heading;
        self.h = traversal::vehicle_ground(self.p);
        self.velocity = Vec2::ZERO;
        self.vy = 0.;
        self.suspension = Default::default();
        self.race.chassis = Default::default();
        self.race.prev = self.p;
        self.race.steer = 0.;
        self.race.reverse_delay = 0.;
        self.race.wrong = 0.;
        self.race.boost = 0.;
        self.race.penalize(3.);
        self.say("回到上一个计时门  /  罚时 +3 秒".into());
    }

    fn quiz_keys(&mut self, free_cursor: bool) {
        let Some(stage) = self.race.quiz.as_ref().map(|q| q.stage) else {
            return;
        };
        let click = if free_cursor
            && !controls::touch_screen()
            && is_mouse_button_pressed(MouseButton::Left)
        {
            meeting::hit(overlay::Layout::screen(), mouse_position().into())
        } else {
            None
        };
        if stage == 0 {
            if click == Some(2)
                || controls::command_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::Space)
            {
                if let Some(q) = self.race.quiz.as_mut() {
                    q.stage = 1;
                }
                self.say("年级周会开始  /  三道反诈题 /  答错换题重答".into());
            }
            return;
        }
        if self
            .race
            .quiz
            .as_ref()
            .is_some_and(|q| q.feedback().is_some())
        {
            return;
        }
        let right = self
            .race
            .quiz
            .as_ref()
            .and_then(|q| q.question())
            .map_or(255, |a| a.right);
        for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
            .into_iter()
            .enumerate()
        {
            if click == Some(i) || controls::command_pressed(key) {
                let pick = i as u8;
                self.race.answer(pick);
                if pick == right {
                    self.say("回答正确  /  进入下一题".into());
                } else {
                    self.say("回答错误  /  换一道题再答".into());
                }
                return;
            }
        }
    }

    /// Fences are hard walls: the car is put back on the tarmac and the speed
    /// going into the barrier is dropped, so nobody can leave the circuit.
    fn clamp_track(&mut self) {
        let t = track(self.race.track);
        // Test the centre and both axles. Resolve penetration at each point,
        // then apply exactly one impulse, even at a two-panel corner.
        let axis = dir(self.face);
        let mut contact = None;
        let mut strongest = -1.;
        for arm in [0., 1.28, -1.28] {
            let point = self.p + axis * arm;
            let Some((fixed, normal)) = wall_hit(t, point) else {
                continue;
            };
            self.p += fixed - point;
            let impact = (-self.velocity.dot(normal)).max(0.);
            if impact > strongest {
                strongest = impact;
                contact = Some((point, normal, arm));
            }
        }
        let Some((point, normal, arm)) = contact else {
            return;
        };
        self.h = traversal::vehicle_ground(self.p);
        self.velocity = rail_velocity(self.velocity, normal);
        let torque = axis.perp().dot(normal) * arm * strongest;
        let c = &mut self.race.chassis;
        c.yaw_rate = (c.yaw_rate + torque * 0.075).clamp(-1.9, 1.9);
        if strongest > 4. {
            c.impact = c.impact.max((strongest / 19.).min(1.));
            if strongest > 8. {
                self.race.boost = 0.;
            }
            self.motion
                .fx
                .hit(xyz(point - normal * 1.1, self.h + 0.58), normal, strongest);
        }
        if strongest > 1. {
            self.race.break_streak();
        }
        if strongest > 1. && self.race.wall <= 0. {
            self.race.wall = 1.4;
            self.say("撞上护栏  /  收一点油".into());
        }
        self.hurt_driver(strongest);
    }

    // Closing speed in m/s. Forgive parking speeds and glancing blows.
    // About 50 km/h into a fixed object is safe, 108 costs 39 HP, and a
    // square hit above 162 km/h can end a full-health run under nitro.
    fn hurt_driver(&mut self, closing: f32) {
        const SAFE: f32 = 14.;
        if closing <= SAFE || !self.race.released() {
            return;
        }
        let loss = ((closing * closing - SAFE * SAFE) * 0.055)
            .round()
            .clamp(1., 100.);
        // For the first 0.45 s charge only the strongest impact. Do not
        // extend this window when the driver keeps pushing into a wall.
        let prior = if self.race.hurt_timer > DAMAGE_NOTICE - SAME_CRASH {
            self.race.hit_loss
        } else {
            self.race.hurt_timer = DAMAGE_NOTICE;
            0.
        };
        if loss <= prior {
            return;
        }
        self.race.hit_loss = loss;
        self.race.break_streak();
        self.race.boost = 0.;
        self.deduct_health(loss - prior);
        if self.health <= 0. {
            self.race.phase = Phase::Crashed;
            self.velocity = Vec2::ZERO;
            self.race.chassis = Default::default();
            self.race.steer = 0.;
            self.say(CRASH_TITLE.into());
        }
    }

    fn race_step(&mut self, dt: f32, old: Vec2, scene: &Scene) {
        if self.race.phase == Phase::Crashed {
            return;
        }
        let t = track(self.race.track);
        let travelled = self.p - old;
        let charges = self.race.nitro;
        if let Some(tell) = self.race.tick(dt, old, self.p, t) {
            match tell {
                Tell::Go => {
                    // Lock the board only once the final countdown choice is known.
                    if let Some(board) = ranked_board(self.race.track) {
                        self.lb.begin_run(board);
                    }
                    self.say("出发".into());
                }
                Tell::Countdown => {}
                Tell::Gate(i) if charges < self.race.nitro => {
                    self.say(format!("连续无碰撞  /  氮气 +1  /  {}", t.gates[i].name))
                }
                Tell::Gate(i) => self.say(format!("下一门  /  {}", t.gates[i].name)),
                Tell::Lap(lap) => self.say(format!(
                    "第 {} 圈  /  {:.2} 秒  /  蓝圈追踪最佳圈",
                    lap - 1,
                    self.race.splits[usize::from(lap - 2)]
                )),
                Tell::Finish => {
                    let laps = self.race.lap_times_ms();
                    if let Some(board) = ranked_board(self.race.track) {
                        self.lb.submit_race(board, laps, self.race.added_ms);
                    }
                    self.say(format!(
                        "完赛  /  {}",
                        leaderboard::race_time(laps.into_iter().map(i64::from).sum())
                    ));
                }
            }
        }
        if self.race.quiz_active() {
            self.velocity = Vec2::ZERO;
            return;
        }
        if travelled == Vec2::ZERO {
            self.race.wrong = 0.;
        }
        if self.race.finished() || travelled == Vec2::ZERO {
            return;
        }
        // Grass and pavements are drivable, but the extra drag ends a hot lap.
        if !campus::on_road(scene, self.p) {
            self.velocity *= (-1.5 * dt).exp();
        }
        let speed = self.velocity.length();
        if speed < 0.6 {
            self.race.wrong = 0.;
            return;
        }
        // Check the entire step at boost speed, including the edges of hazards.
        let gap = |at: Vec2| {
            let f =
                ((at - old).dot(travelled) / travelled.length_squared().max(1e-8)).clamp(0., 1.);
            at.distance(old + travelled * f)
        };
        let launch = |at, kind| impact::Flight::launch(at, old, travelled, speed, kind);
        for (i, &at) in t.cones.iter().enumerate() {
            if self.race.cones[i].is_some() || gap(at) > CONE_RADIUS {
                continue;
            }
            self.race.cones[i] = Some(launch(at, impact::Kind::Cone));
            self.velocity *= 0.94;
            self.race.penalize(0.6);
            self.motion.fx.hit(
                xyz(at, traversal::vehicle_ground(at) + 0.4),
                -dir(self.face),
                speed,
            );
            self.say("压到锥桶  /  罚时 +0.6 秒".into());
        }
        for (i, at) in t.barriers.iter().enumerate() {
            if self.race.barriers[i].is_some() || gap(*at) > BARRIER_RADIUS {
                continue;
            }
            self.race.barriers[i] = Some(launch(*at, impact::Kind::Barrier));
            // The swept gap detects first contact. Use lateral offset for
            // severity: at high FPS even a head-on hit barely enters the radius.
            let offset = (*at - old).dot(travelled.normalize().perp()).abs();
            let direct = 1. - (offset / BARRIER_RADIUS).min(1.);
            let retained = 0.87 - 0.45 * direct;
            let lost_speed = self.velocity.length() * (1. - retained);
            self.velocity *= retained;
            self.race.chassis.impact = (speed / 25.).min(1.) * (0.2 + direct * 0.55);
            if direct > 0.45 {
                self.race.boost = 0.;
            }
            self.race.penalize(1.5);
            self.motion.fx.hit(
                xyz(*at, traversal::vehicle_ground(*at) + 0.6),
                -dir(self.face),
                speed,
            );
            self.say("撞上路障  /  罚时 +1.5 秒".into());
            // A movable barrier yields. Only the speed actually lost counts.
            self.hurt_driver(lost_speed);
            if self.race.phase == Phase::Crashed {
                return;
            }
        }
        for i in 0..self.race.walkers.len() {
            let walker = self.race.walkers[i];
            if walker.flee > 0. || gap(walker.pos()) > WALKER_RADIUS {
                continue;
            }
            self.race.walkers[i].flee = 2.2;
            self.race.walkers[i].phase += 0.9;
            self.velocity *= 0.38;
            self.race.penalize(1.);
            self.say("行人避让  /  罚时 +1.0 秒".into());
        }
        if let Some(c) = self.race.counselor
            && gap(c.at) < COUNSELOR_RADIUS
        {
            self.velocity = Vec2::ZERO;
            self.race.chassis = Default::default();
            self.race.open_quiz();
            self.race.encounter = Some((c, launch(c.at, impact::Kind::Counselor)));
            self.say("撞到辅导员  /  请配合参加年级周会".into());
            return;
        }
        // The next timing gate may be on the far side of a bend.
        let (_, _, ahead, _) = leg(t, leg_at(t, self.p));
        if self.velocity.dot(ahead) < -4. {
            self.race.wrong = (self.race.wrong + dt).min(9.);
            if self.race.wrong > 1.2 && self.race.wrong - dt <= 1.2 {
                self.say("方向反了  /  按 F 回到上一计时门".into());
            }
        } else {
            self.race.wrong = 0.;
        }
    }
}

// Leave 0.35 s to react, then allow comfortable braking before turn-in.
fn brake_for_bend(speed: f32, degrees: f32, distance: f32) -> bool {
    let target = (24. - degrees * 0.16).clamp(9., 21.);
    degrees >= 30.
        && speed > target
        && distance <= speed * 0.35 + (speed * speed - target * target) / 22.
}

/// Screen-space HUD: cockpit dash, wheel and timing. Called instead of the campus HUD.
pub(crate) fn hud(g: &Game, font: &Font) {
    let r = &g.race;
    let t = track(r.track);
    let u = overlay::Hud::new(font);
    let l = u.layout;
    let (w, h) = (l.w, l.h);
    let k = l.k;
    let m = |x: f32| x * k;
    let speed = g.velocity.length() * 3.6;
    if let Some(q) = &r.quiz
        && r.encounter.is_none()
    {
        return meeting::draw(&u, q, r.clock);
    }
    if r.phase == Phase::Crashed {
        return crash_result(&u, g);
    }
    if r.finished() {
        return result(&u, g);
    }
    cockpit::draw(&u, g, speed);
    let mint = overlay::MINT;
    let sun = overlay::SUN;
    let paper = overlay::PAPER;
    let muted = overlay::MUTED;
    // Timing strip along the top, mirroring the campus HUD's safe area.
    u.surface(24., 16., 232., 76.);
    u.text(
        &format!("第 {} / {} 圈", r.lap.min(LAPS), LAPS),
        40.,
        48.,
        21.,
        paper,
    );
    let total = r.clock;
    u.text(
        &format!("总时长  {}", race_clock(total)),
        40.,
        76.,
        16.,
        muted,
    );
    // Thumb controls cover the physical gauges on phones.
    if controls::touch_screen() {
        let gear = cockpit::transmission(speed, g.velocity.dot(dir(g.face)) < 0.).0;
        u.center(&format!("{gear} {speed:.0}"), 204., 48., 18., mint, 80.);
        u.text("km/h", 192., 76., 13., muted);
    }
    // Nitro bottle: charges left, the burn bar and the recharge bar.
    u.surface(24., 100., 232., 96.);
    u.text(
        &format!("氮气  {} / {NITRO_USES}", r.nitro),
        40.,
        126.,
        16.,
        paper,
    );
    if r.released() {
        let (state, color) = if r.boost > 0. {
            (format!("加速 {:.1}s", r.boost), 0x6fd3ff)
        } else if r.nitro == 0 {
            ("已用完".into(), muted)
        } else if r.cool > 0. {
            (format!("冷却 {:.1}s", (r.cool * 10.).ceil() / 10.), sun)
        } else {
            ("就绪".into(), mint)
        };
        u.center(&state, 191., 133., 16., color, 96.);
    }
    for i in 0..usize::from(NITRO_USES) {
        let on = i < usize::from(r.nitro);
        let col = if on { 0x6fd3ff } else { 0x27404f };
        u.tile(40. + i as f32 * 26., 136., 20., 8., 4., c(col));
    }
    if r.boost > 0. {
        u.meter(40., 150., 190., 4., r.boost / NITRO_TIME, 0x6fd3ff);
    } else if r.nitro > 0 {
        u.meter(
            40.,
            150.,
            190.,
            4.,
            1. - r.cool / NITRO_COOL,
            if r.cool <= 0. { mint } else { 0x3f657e },
        );
    }
    // Keep the driver health visible above the phone steering pad, even
    // when a gate or penalty replaces the ordinary toast on the same frame.
    let hurt = r.hurt_timer > 0.;
    let hp_color = if hurt || g.health <= 30. {
        overlay::CORAL
    } else if g.health <= 55. {
        sun
    } else {
        mint
    };
    u.text(&format!("生命 {:.0}", g.health), 40., 183., 17., hp_color);
    u.meter(120., 172., 118., 9., g.health / 100., hp_color);
    if hurt {
        // Show the lost portion in place so that the bar never grows back
        // when the impact readout fades.
        let left = 120. + 1.18 * g.health;
        u.tile(
            left,
            172.,
            1.18 * r.hit_loss,
            9.,
            2.,
            overlay::tint(overlay::CORAL, 0.4),
        );
        u.tile(
            262.,
            160.,
            56.,
            32.,
            9.,
            overlay::tint(overlay::NIGHT, 0.94),
        );
        u.center(
            &format!("-{:.0}", r.hit_loss),
            290.,
            183.,
            17.,
            overlay::CORAL,
            40.,
        );
    }
    {
        u.surface(w * 0.5 - 150., 16., 300., 76.);
        u.text(
            &format!("本圈  {}", race_clock(r.lap_clock)),
            w * 0.5 - 128.,
            49.,
            20.,
            paper,
        );
        u.text(
            &format!("最佳  {}", race_clock(r.best.unwrap_or(0.))),
            w * 0.5 - 128.,
            75.,
            16.,
            muted,
        );
        let delta = r.pace.delta;
        u.center(
            &r.chase_label(),
            w * 0.5 + 87.,
            48.,
            16.,
            if delta.is_some_and(|d| d >= 0.005) {
                sun
            } else {
                mint
            },
            104.,
        );
        if r.penalty > 0. {
            let warn = if r.flash > 0. { sun } else { overlay::CORAL };
            u.text(
                &format!("罚时  +{:.1}s", r.penalty),
                w * 0.5 + 44.,
                75.,
                16.,
                warn,
            );
        }
        // Track map: the circuit outline, the next gates and a corner call-out,
        // so the driver can read the turn before it arrives.
        let gate = &t.gates[r.next];
        let ahead = dir(g.face);
        let (turn, bend) = track_guide(t, g.p, g.face);
        let (mx, my, mw, mh) = (w - 268., 16., 244., 186.);
        u.surface(mx, my, mw, mh);
        u.line(
            &format!("{}  /  {}", t.key, gate.name),
            pt(mx + 16., my + 26.),
            14.,
            mint,
            mw - 32.,
            false,
        );
        let (bx, by, bw, bh) = (mx + 12., my + 32., mw - 24., 112.);
        let mut lo = pt(f32::MAX, f32::MAX);
        let mut hi = pt(f32::MIN, f32::MIN);
        for p in t.pts {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let span = (hi - lo).max(pt(1., 1.));
        let s = (bw / span.x).min(bh / span.y) * 0.9;
        let ctr = (lo + hi) * 0.5;
        let mapper = |p: Vec2| {
            pt(
                bx + bw * 0.5 + (p.x - ctr.x) * s,
                by + bh * 0.5 + (p.y - ctr.y) * s,
            )
        };
        let line = |a: Vec2, b: Vec2, col: u32, wide: f32| {
            let (p0, p1) = (mapper(a), mapper(b));
            draw_line(m(p0.x), m(p0.y), m(p1.x), m(p1.y), m(wide), c(col));
        };
        for i in 0..t.pts.len() {
            let (a, b, _, _) = leg(t, i);
            line(a, b, 0x3f7089, 4.6);
        }
        // Follow the curve rather than drawing through the infield.
        let gap = route_to(t, g.p, gate.at, |a, b| line(a, b, mint, 3.2));
        let to = mapper(gate.at);
        draw_circle(m(to.x), m(to.y), m(7.5), c(0x2f7f74));
        for (i, gate) in t.gates.iter().enumerate() {
            let p = mapper(gate.at);
            if i == r.next {
                draw_circle(m(p.x), m(p.y), m(5.2), c(mint));
            } else {
                draw_circle(m(p.x), m(p.y), m(2.8), c(0x5f7f92));
            }
        }
        // The hollow blue dot replays this course's fastest completed lap at
        // the same elapsed time, including quiz waits and recovery penalties.
        if let Some(pos) = r.ghost() {
            let p = mapper(pos);
            draw_circle(m(p.x), m(p.y), m(6.1), c(0x091c33));
            draw_circle_lines(m(p.x), m(p.y), m(5.4), m(2.6), c(0x83deff));
        }
        // The car itself, pointing where the bonnet points.
        let me = mapper(g.p);
        let f = ahead;
        let side = f.perp();
        let tri = |p: Vec2| pt(m(p.x), m(p.y));
        draw_triangle(
            tri(me + f * 7.),
            tri(me - f * 3.6 + side * 4.4),
            tri(me - f * 3.6 - side * 4.4),
            c(overlay::SUN),
        );
        let deg = turn.abs().to_degrees();
        let straight = deg < 20.;
        let corner = ((deg / 15.).round() as i32 * 15).clamp(30, 180);
        let call = if straight {
            "直行".to_string()
        } else if deg > 150. {
            "掉头".to_string()
        } else if turn > 0. {
            format!("右转 {corner}°")
        } else {
            format!("左转 {corner}°")
        };
        // The call-out names the bend, so never borrow the distance of a closer gate.
        let near = if straight { bend.min(gap) } else { bend };
        let urgent = brake_for_bend(g.velocity.dot(ahead), deg, bend);
        let hot = if urgent {
            overlay::CORAL
        } else if near < 60. {
            mint
        } else {
            sun
        };
        let call = if urgent {
            format!("减速 {call}")
        } else {
            call
        };
        u.text(
            &format!("{call}  {near:.0} m"),
            mx + 16.,
            my + 172.,
            if urgent { 16. } else { 19. },
            hot,
        );
        arrow(mx + mw - 26., my + 165., turn, hot, k);
    }
    if r.released() {
        // Per-lap gate ticks. Contrast clean streaks against mistakes
        // without changing times, nitro or official standings.
        let count = t.gates.len();
        let passed = if r.next == 0 { count - 1 } else { r.next - 1 };
        u.surface(24., 204., 232., 66.);
        let hazard = g.race_hazard();
        let target = if r.wrong > 1.2 {
            if controls::touch_screen() {
                "逆行  /  点复位".to_owned()
            } else {
                "逆行  /  F 复位".to_owned()
            }
        } else if let Some((name, d)) = hazard {
            format!("前方{name}  {d:.0} m")
        } else if r.pace.dirty {
            "下一段重新计数".to_owned()
        } else if r.track >= TRACKS.len() && r.nitro < NITRO_USES {
            format!("无碰撞 {}/3  补氮气", r.pace.streak % 3)
        } else if r.pace.streak > 0 {
            format!("连续无碰撞  ×{}", r.pace.streak)
        } else {
            "挑战无碰撞".to_owned()
        };
        u.text(
            &target,
            40.,
            231.,
            16.,
            if hazard.is_some() {
                overlay::CORAL
            } else if r.wrong > 1.2 || r.pace.dirty {
                sun
            } else {
                mint
            },
        );
        u.text(&format!("{passed} / {count}"), 192., 231., 14., paper);
        for i in 0..count {
            let color = if i < passed {
                mint
            } else if i == passed {
                sun
            } else {
                0x395368
            };
            u.tile(
                40. + 200. / count as f32 * i as f32,
                245.,
                200. / count as f32 - 5.,
                7.,
                3.,
                c(color),
            );
        }
    }
    if let Phase::Countdown = r.phase() {
        let prompt = r.prompt();
        let px = if prompt == "出发" { 96. } else { 120. };
        u.center(prompt, w * 0.5, h * 0.44, px, sun, 240.);
        // The circuit card answers "which layout am I on" before the start and
        // doubles as the switch hint, so the other two layouts get noticed.
        u.surface(w * 0.5 - 250., h * 0.44 + 74., 500., 82.);
        u.center(
            &if r.track >= TRACKS.len() {
                format!("{}   /   连续无碰撞过 3 门补氮气", t.name)
            } else {
                format!("赛道 {} / {}   {}", r.track + 1, COURSES, t.name)
            },
            w * 0.5,
            h * 0.44 + 106.,
            23.,
            mint,
            480.,
        );
        u.center(
            if r.track >= TRACKS.len() {
                t.blurb
            } else if r.best.is_some() {
                "蓝圈是本赛道最佳圈  /  每过一门对比用时"
            } else if controls::touch_screen() {
                t.blurb
            } else {
                "T 换赛道   /   1–3 经典   4–6 加长   /   F 复位"
            },
            w * 0.5,
            h * 0.44 + 134.,
            15.,
            muted,
            480.,
        );
    }
    if g.ttl > 0. && r.released() {
        u.toast(&g.toast, h - 214., sun);
    }
}

fn race_clock(s: f32) -> String {
    let ticks = (s * 100.).round() as u32;
    format!(
        "{}:{:02}.{:02}",
        ticks / 6000,
        ticks / 100 % 60,
        ticks % 100
    )
}

fn arrow(x: f32, y: f32, turn: f32, col: u32, k: f32) {
    let a = turn.clamp(-1.4, 1.4);
    let (sn, cs) = a.sin_cos();
    let tip = pt(x + sn * 15. * k, y - cs * 15. * k);
    let left = pt(x - sn * 7. * k - cs * 9. * k, y + cs * 7. * k - sn * 9. * k);
    let right = pt(x - sn * 7. * k + cs * 9. * k, y + cs * 7. * k + sn * 9. * k);
    let base = pt(x - sn * 12. * k, y + cs * 12. * k);
    draw_triangle(tip, left, base, c(col));
    draw_triangle(tip, right, base, c(col));
}

/// Rim rotation for a steering input. Screen space has y pointing down, so a
/// right turn needs a growing angle; the hands ride the same angle.
fn wheel_angle(steer: f32) -> f32 {
    steer.clamp(-1., 1.) * 0.8 - PI * 0.5
}

fn crash_result(u: &overlay::Hud, g: &Game) {
    let (w, h) = (u.layout.w, u.layout.h);
    let (x, y) = (w * 0.5, h * 0.5);
    u.tile(0., 0., w, h, 0., overlay::tint(0x041527, 0.5));
    u.surface(x - 270., y - 118., 540., 236.);
    u.center(
        "高速撞击   /   生命 0",
        x,
        y - 76.,
        19.,
        overlay::CORAL,
        460.,
    );
    u.center(CRASH_TITLE, x, y - 20., 38., overlay::PAPER, 488.);
    u.center(
        &format!(
            "{}    第 {} 圈    {}",
            track(g.race.track).name,
            g.race.lap,
            race_clock(g.race.clock)
        ),
        x,
        y + 17.,
        18.,
        overlay::MUTED,
        460.,
    );
    u.center(
        "未完赛，本次不计入排行榜",
        x,
        y + 48.,
        17.,
        overlay::MUTED,
        460.,
    );
    u.center(
        if controls::touch_screen() {
            "点上方按钮重开或结束比赛"
        } else {
            "R 重新开始    Backspace 结束比赛"
        },
        x,
        y + 92.,
        19.,
        overlay::MINT,
        460.,
    );
}

fn result(u: &overlay::Hud, g: &Game) {
    let l = u.layout;
    let (w, h) = (l.w, l.h);
    let r = &g.race;
    let total = leaderboard::race_time(r.lap_times_ms().into_iter().map(i64::from).sum());
    u.tile(0., 0., w, h, 0., overlay::tint(0x041527, 0.48));
    u.tile(
        w * 0.5 - 260.,
        h * 0.5 - 148.,
        520.,
        300.,
        18.,
        Color::new(0.043, 0.10, 0.16, 0.97),
    );
    u.tile(
        w * 0.5 - 260. + 18.,
        h * 0.5 - 148.,
        520. - 36.,
        2.4,
        0.,
        c(overlay::SUN),
    );
    u.center(
        &format!("完赛    {} / {} 圈", r.done_laps(), LAPS),
        w * 0.5,
        h * 0.5 - 110.,
        26.,
        overlay::SUN,
        420.,
    );
    u.center(
        &format!(
            "{}   无碰撞 {}/{} 段   最长连续 {} 段",
            ranked_board(r.track).map_or(track(r.track).name, |b| b.short_label()),
            r.pace.clean,
            track(r.track).gates.len() * usize::from(LAPS),
            r.pace.longest
        ),
        w * 0.5,
        h * 0.5 - 82.,
        16.,
        overlay::MUTED,
        420.,
    );
    u.center(
        &format!("三圈总用时  {total}"),
        w * 0.5,
        h * 0.5 - 56.,
        21.,
        overlay::PAPER,
        420.,
    );
    for (i, split) in r.splits.iter().enumerate() {
        u.center(
            &format!(
                "第 {} 圈  {}",
                i + 1,
                leaderboard::race_time((*split * 1000.).round() as i64)
            ),
            w * 0.5,
            h * 0.5 - 18. + i as f32 * 28.,
            17.,
            overlay::MUTED,
            420.,
        );
    }
    u.center(
        &format!(
            "最佳圈速  {}   罚时  +{:.1}s",
            race_clock(r.best.unwrap_or(0.)),
            r.penalty
        ),
        w * 0.5,
        h * 0.5 + 68.,
        17.,
        overlay::MINT,
        460.,
    );
    let receipt = g.lb.status_banner.as_ref();
    u.center(
        receipt.map_or("正在提交本赛道成绩…", |b| b.message.as_str()),
        w * 0.5,
        h * 0.5 + 96.,
        16.,
        if receipt.is_some_and(|b| !b.ok) {
            overlay::SUN
        } else {
            overlay::MINT
        },
        464.,
    );
    u.center(
        if controls::touch_screen() {
            "点上方按钮重开或结束比赛"
        } else {
            "R 再跑一次    Backspace 结束比赛"
        },
        w * 0.5,
        h * 0.5 + 128.,
        15.,
        overlay::MUTED,
        460.,
    );
}

impl Game {
    /// Gates, cones, barriers, pedestrians and floating signs live in the
    /// per-frame actor scene.
    pub(crate) fn draw_race(&self, s: &mut Scene) {
        let r = &self.race;
        let t = track(r.track);
        for (i, gate) in t.gates.iter().enumerate() {
            let hot = i == r.next;
            gate_arch(s, gate, i == 0, hot, self.time);
        }
        fences(s, t);
        for (&at, &flight) in t.cones.iter().zip(&r.cones) {
            impact::prop(s, at, flight, cone_at);
        }
        for (&at, &flight) in t.barriers.iter().zip(&r.barriers) {
            impact::prop(s, at, flight, barrier);
        }
        for walker in &r.walkers {
            let p = walker.pos();
            let step = if walker.flee > 0. {
                walker.flee * 9.
            } else {
                self.time * 4.4 + walker.phase * 3.
            };
            let face = walker.axis.x.atan2(-walker.axis.y);
            person(s, p, face, step);
        }
        // Floating boards ahead of every real corner, bobbing with the time.
        for i in 0..t.pts.len() {
            let (_, end, d, _) = leg(t, i);
            let (_, _, next, _) = leg(t, i + 1);
            let turn = d.perp().dot(next).atan2(d.dot(next));
            if turn.abs() < 0.42 {
                continue;
            }
            let at = end - d * 32. + d.perp() * (-turn.signum() * (t.half - 1.1));
            float_sign(s, at, d, turn, self.time, i as f32);
        }
        if let Some(c) = r.counselor {
            impact::counselor(s, c, None, self.p);
        } else if let Some((c, flight)) = r.encounter {
            impact::counselor(s, c, Some(flight), self.p);
        }
    }
}

/// A hovering arrow board in the road: bobbing plate with chevrons toward the
/// turn, so the driver reads the corner before it arrives.
fn float_sign(s: &mut Scene, at: Vec2, d: Vec2, turn: f32, time: f32, phase: f32) {
    let base = traversal::vehicle_ground(at) + 2.6 + (time * 1.9 + phase).sin() * 0.15;
    s.origin = xyz(at, base);
    // Face the board back down the road: local +x across, local z along -d.
    s.yaw = d.x.atan2(-d.y);
    s.cube(0., 0., 0., 2.7, 1.7, 0.1, 0x0d1822);
    s.cube(0., 0., 0.05, 2.6, 1.6, 0.06, 0x24384c);
    // Yellow frame so the board reads from far down the road.
    s.cube(0., 0.78, 0.09, 2.6, 0.09, 0.05, 0xf2c14e);
    s.cube(0., -0.78, 0.09, 2.6, 0.09, 0.05, 0xf2c14e);
    for x in [-1.28, 1.28] {
        s.cube(x, 0., 0.09, 0.09, 1.6, 0.05, 0xf2c14e);
    }
    // Chevrons: two bent bars pointing to the turn side.
    let side = turn.signum();
    for k in 0..2 {
        let x0 = -0.62 + k as f32 * 0.78;
        let tip = vec3(x0 + 0.52 * side, 0., 0.12);
        s.rod(vec3(x0, 0.48, 0.12), tip, 0.11, 0.11, 0xffd471, 5);
        s.rod(vec3(x0, -0.48, 0.12), tip, 0.11, 0.11, 0xffd471, 5);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

/// Solid armco-style barrier along one straight of the track boundary:
/// kerb, white panel, red cap rail and posts. Reads as a hard edge from the
/// driving seat without hiding the campus behind it.
fn fence_line(s: &mut Scene, a: Vec2, b: Vec2) {
    // Break long southern runs at grade changes instead of hanging the
    // whole panel at the midpoint's altitude.
    if a.y.max(b.y) > 94.
        && a.x.max(b.x) > 0.
        && a.y.min(b.y) < 412.
        && a.distance_squared(b) > 14. * 14.
    {
        let mid = (a + b) * 0.5;
        fence_line(s, a, mid);
        fence_line(s, mid, b);
        return;
    }
    let span = b - a;
    let len = span.length().max(1.);
    let along = span / len;
    let mid = (a + b) * 0.5;
    s.origin = xyz(mid, traversal::vehicle_ground(mid));
    s.yaw = along.y.atan2(along.x);
    // Kerb foot.
    s.cube(0., 0.09, 0., len, 0.18, 0.42, 0x9a9f9c);
    // White panel with a red band: the classic track-side wall.
    s.cube(0., 0.53, 0., len, 0.7, 0.16, 0xe9e3d5);
    s.cube(0., 0.86, 0., len, 0.14, 0.2, 0xb23a2b);
    s.cube(0., 1.02, 0., len, 0.07, 0.22, 0xf4efe3);
    // Vertical posts every 6 m anchor the panels.
    let posts = ((len / 6.).round() as i32).max(1);
    for i in 0..=posts {
        let x = -len * 0.5 + i as f32 * len / posts as f32;
        s.cube(x, 0.56, 0., 0.18, 1.12, 0.26, 0x46535f);
    }
    // Ripple marks so the wall is not one flat white run.
    let marks = (len / 8.) as i32;
    for i in 0..marks {
        let x = -len * 0.5 + 4. + i as f32 * 8.;
        s.cube(x, 0.53, 0.1, 0.22, 0.56, 0.02, 0xd6cfc0);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

/// Fence line offset from the centreline. Miter joints keep the corners
/// closed; the miter length is clamped so a sharp bend cannot spike out.
pub(crate) fn offset_loop(pts: &[Vec2], d: f32) -> Vec<Vec2> {
    let n = pts.len();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let p = pts[i];
        let a = (p - pts[(i + n - 1) % n]).normalize_or_zero();
        let b = (pts[(i + 1) % n] - p).normalize_or_zero();
        let mut m = (a.perp() + b.perp()).normalize_or_zero();
        if m == Vec2::ZERO {
            m = b.perp();
        }
        let cos = m.dot(b.perp()).max(0.4);
        let reach = d.abs() * 3.;
        out.push(p + m * (d / cos).clamp(-reach, reach));
    }
    out
}

/// Both fence lines of the circuit, drawn without registering physics solids.
fn fences(s: &mut Scene, t: &'static Track) {
    let kept = s.solids.take();
    // The panel is drawn a hand's width inside the racing corridor: the car is
    // already stopped `RAIL_GAP` short of it, and pulling the rail in by 0.15 m
    // keeps its kerb foot on bare tarmac where the road is at its narrowest
    // (the 8.95 m roundabout ring).
    let rail = (t.half - 0.15).max(1.);
    for side in [-1., 1.] {
        let line = offset_loop(t.pts, side * rail);
        for i in 0..line.len() {
            fence_line(s, line[i], line[(i + 1) % line.len()]);
        }
    }
    s.solids = kept;
}

fn gate_arch(s: &mut Scene, gate: &Gate, start: bool, hot: bool, time: f32) {
    s.origin = xyz(gate.at, traversal::vehicle_ground(gate.at));
    s.yaw = gate.heading;
    let post = if hot { 0x1f5a55 } else { 0x24384a };
    let lamp = if hot { overlay::MINT } else { 0x3f657e };
    let x = gate.half + 0.5;
    for side in [-1., 1.] {
        s.rod(
            vec3(side * x, 0., 0.),
            vec3(side * x, 4.6, 0.),
            0.19,
            0.15,
            post,
            7,
        );
        s.cube(side * x, 0.18, 0., 0.62, 0.36, 0.62, 0x2b3f4d);
    }
    s.cube(
        0.,
        4.72,
        0.,
        2. * x,
        0.34,
        0.3,
        if hot { 0x2b7d72 } else { 0x27404f },
    );
    let glow = if hot { (time * 3.).sin().abs() } else { 0.25 };
    for side in [-1., 1.] {
        s.cube(
            side * (x - 0.9),
            4.48,
            0.,
            0.9,
            0.16,
            0.34,
            dim_hex(lamp, 0.55 + 0.45 * glow),
        );
    }
    if start {
        // Checkered strip on the tarmac.
        let cols = 14;
        for i in 0..cols {
            for row in 0..2 {
                let dark = (i + row) % 2 == 0;
                let x = (i as f32 / cols as f32 - 0.5) * 2. * gate.half;
                s.cube(
                    x + gate.half / cols as f32,
                    0.035,
                    if row == 0 { -0.45 } else { 0.45 },
                    2. * gate.half / cols as f32 * 0.96,
                    0.02,
                    0.86,
                    if dark { 0xf2f5f3 } else { 0x1c2b36 },
                );
            }
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

fn cone_at(s: &mut Scene, p: Vec2) {
    let base = traversal::vehicle_ground(p);
    s.origin = xyz(p, base);
    s.rod(
        vec3(0., 0.04, 0.),
        vec3(0., 0.62, 0.),
        0.21,
        0.03,
        0xf4742b,
        8,
    );
    s.rod(
        vec3(0., 0.3, 0.),
        vec3(0., 0.4, 0.),
        0.145,
        0.128,
        0xf5f1e6,
        8,
    );
    s.cube(0., 0.03, 0., 0.52, 0.06, 0.52, 0xd2601f);
    s.origin = Vec3::ZERO;
}

fn barrier(s: &mut Scene, p: Vec2) {
    let base = traversal::vehicle_ground(p);
    s.origin = xyz(p, base);
    s.yaw = 0.;
    s.cube(0., 0.42, 0., 2.6, 0.84, 0.5, 0xe8e4da);
    for i in 0..5 {
        let x = (i as f32 / 4. - 0.5) * 2.3;
        s.cube(x, 0.42, 0., 0.34, 0.86, 0.52, 0xc0392b);
    }
    for x in [-1.05, 1.05] {
        s.cube(x, 0.12, 0., 0.26, 0.24, 0.6, 0x2f3a44);
        s.cube(x, 1.02, 0., 0.1, 0.4, 0.1, 0x2f3a44);
    }
    s.origin = Vec3::ZERO;
}

/// A crossing student: legs, torso, arms and a head, facing their walking axis.
fn person(s: &mut Scene, p: Vec2, face: f32, step: f32) {
    let base = traversal::vehicle_ground(p);
    s.origin = xyz(p, base);
    s.yaw = face;
    let swing = step.sin() * 0.26;
    for side in [-1., 1.] {
        s.cube(side * 0.11, 0.4, swing * side, 0.16, 0.8, 0.19, 0x2f3a44);
        s.cube(
            side * 0.11,
            0.12,
            swing * side * 0.5,
            0.17,
            0.24,
            0.24,
            0x1f2830,
        );
    }
    s.cube(0., 0.88, 0., 0.42, 0.62, 0.27, 0x3f6b7a);
    for side in [-1., 1.] {
        s.cube(side * 0.27, 0.88, 0., 0.1, 0.5, 0.15, 0x35596a);
    }
    s.cube(0., 1.24, 0.02, 0.2, 0.1, 0.2, 0xd8b598);
    s.ball(vec3(0., 1.38, 0.), vec3(0.145, 0.16, 0.145), 0xd8b598);
    s.cube(0., 1.47, 0., 0.27, 0.1, 0.27, 0x27333c);
    s.cube(0., 1.0, -0.18, 0.26, 0.3, 0.07, 0x8fb7c4);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(r: &mut Race) {
        let t = track(r.track);
        for _ in 0..400 {
            if r.released() {
                return;
            }
            r.tick(0.016, t.grid, t.grid, t);
        }
    }

    /// Walk the car through one gate without touching the physics.
    fn pass(r: &mut Race, i: usize) -> Option<Tell> {
        let t = track(r.track);
        let gate = &t.gates[i];
        let d = dir(gate.heading);
        r.tick(0.016, gate.at - d * 6., gate.at + d * 6., t)
    }

    #[test]
    fn countdown_holds_the_clock_until_go() {
        let mut r = Race::start(0, 5);
        let t = track(0);
        assert_eq!(r.tick(0.016, t.grid, t.grid, t), Some(Tell::Countdown));
        assert_eq!(r.clock, 0.);
        assert!(!r.released());
        let mut guard = 0;
        while !r.released() && guard < 1000 {
            r.tick(0.05, t.grid, t.grid, t);
            guard += 1;
        }
        assert!(r.released());
        assert!(guard > 40, "countdown should last about three seconds");
        assert!(r.clock < 0.06);
    }

    #[test]
    fn lights_show_all_three_numbers_before_the_clock_moves() {
        let mut r = Race::start(0, 7);
        let t = track(0);
        for text in ["3", "2", "1"] {
            assert_eq!(r.prompt(), text);
            assert_eq!(r.clock, 0.);
            r.tick(1., t.grid, t.grid, t);
        }
        assert!(r.released());
    }

    #[test]
    fn pedals_brake_to_rest_then_reverse_and_handbrake_holds() {
        let mut g = Game::default();
        g.start_race();
        release(&mut g.race);
        let axis = dir(g.face);
        for _ in 0..90 {
            g.drive_race(1. / 90., 1., 0., false);
        }
        assert!(g.velocity.dot(axis) > 10. && g.suspension.throttle > 0.9);
        for _ in 0..54 {
            g.drive_race(1. / 90., -1., 0., false);
        }
        assert!(g.velocity.length() < 0.1 && g.suspension.throttle < 0.1);
        for _ in 0..180 {
            g.drive_race(1. / 90., -1., 0., false);
        }
        assert!((g.velocity.dot(axis) + 8.).abs() < 0.01);
        let heading = g.face;
        g.drive_race(1. / 90., -1., 1., false);
        assert!(g.face < heading);
        for _ in 0..90 {
            g.drive_race(1. / 90., -1., 0., true);
        }
        assert!(g.velocity.length() < 0.01);
    }

    #[test]
    fn fast_steering_is_gentler_and_consistent_across_frame_rates() {
        let turn = |speed: f32, fps: i32| {
            let mut g = Game::default();
            g.start_race();
            let face = g.face;
            g.velocity = dir(face) * speed;
            let steps = (90 + fps - 1) / fps;
            for _ in 0..(steps * fps / 2) {
                g.drive_race(1. / (steps * fps) as f32, 0., 1., false);
            }
            g.face - face
        };
        assert!(turn(36., 60) < turn(14., 60));
        assert!((turn(32., 30) - turn(32., 144)).abs() < 0.015);
        assert!(brake_for_bend(36., 90., 27.));
        assert!(!brake_for_bend(12., 90., 10.));
        assert!(!brake_for_bend(45., 0., 5.));
    }

    #[test]
    fn recovery_uses_only_the_last_credited_gate_on_each_course() {
        let mut g = Game::default();
        g.start_race();
        for i in 0..COURSES {
            g.race.restart_on(i, 5);
            release(&mut g.race);
            let t = track(i);
            for next in 0..t.gates.len() {
                g.race.next = next;
                let time = g.race.clock;
                let lap = g.race.lap;
                g.race.boost = 1.;
                g.recover_race();
                let prev = &t.gates[(next + t.gates.len() - 1) % t.gates.len()];
                assert_eq!((g.p, g.face), (prev.at, prev.heading));
                assert_eq!(
                    (g.race.next, g.race.lap, g.race.clock),
                    (next, lap, time + 3.)
                );
                assert_eq!((g.velocity, g.race.boost), (Vec2::ZERO, 0.));
            }
            g.race.best = Some(60. + i as f32);
        }
        for i in 0..COURSES {
            g.race.restart_on(i, 7);
            assert_eq!(g.race.best, Some(60. + i as f32));
        }
    }

    #[test]
    fn three_laps_count_splits_and_finish_on_every_track() {
        for index in 0..COURSES {
            let mut r = Race::start(index, 9 + index as u64);
            release(&mut r);
            let t = track(index);
            assert_eq!(r.next, 1);
            for lap in 1..=LAPS {
                for i in 1..t.gates.len() {
                    let tell = pass(&mut r, i);
                    assert!(tell.is_some(), "track {index} gate {i} of lap {lap}");
                }
                assert_eq!(r.next, 0);
                r.tick(0.5, t.gates[0].at, t.gates[0].at, t);
                let tell = pass(&mut r, 0);
                if lap < LAPS {
                    assert_eq!(tell, Some(Tell::Lap(lap + 1)));
                    assert!(r.splits[usize::from(lap - 1)] > 0.);
                    assert_eq!(r.next, 1);
                } else {
                    assert_eq!(tell, Some(Tell::Finish));
                    assert!(r.finished());
                }
            }
            assert_eq!(r.done_laps(), LAPS);
            assert!(r.best.is_some());
            let frozen = r.clock;
            r.tick(1., t.grid, t.grid, t);
            assert_eq!(r.clock, frozen);
        }
    }

    #[test]
    fn best_line_and_gate_deltas_follow_the_same_completed_lap_only() {
        let mut g = Game::default();
        g.start_race();
        let t = track(0);
        let r = &mut g.race;
        release(r);
        r.tick(0.25, t.grid, t.grid + pt(5., 0.), t);
        for i in 1..t.gates.len() {
            pass(r, i);
        }
        assert_eq!(r.pace.delta, None);
        pass(r, 0);
        assert_eq!(r.pace.clean, 6);
        let best = r.best.unwrap();
        assert!(r.ghost().unwrap().distance(t.grid) < 1.);
        r.penalize(3.);
        pass(r, 1);
        assert!((r.pace.delta.unwrap() - 2.758).abs() < 0.001);
        assert_eq!((r.pace.clean, r.pace.streak, r.pace.longest), (6, 0, 6));
        for i in 2..t.gates.len() {
            pass(r, i);
        }
        pass(r, 0);
        assert_eq!(r.best, Some(best));
        assert_eq!((r.pace.clean, r.pace.streak), (11, 5));
        r.restart_on(1, 22);
        assert!(r.best.is_none() && r.ghost().is_none());
        r.restart_on(0, 33);
        assert_eq!(r.best, Some(best));
        assert_eq!((r.pace.streak, r.pace.clean, r.pace.delta), (0, 0, None));
        assert_eq!(r.ghost(), Some(t.grid));
        g.stop_race();
        g.reset_round(false);
        g.start_race();
        assert_eq!(g.race.ghost(), Some(t.grid));
        assert_eq!(g.race.best, Some(best));
    }

    #[test]
    fn obstacle_callouts_follow_the_lane_and_skip_cleared_hazards() {
        let mut g = Game::default();
        g.start_race();
        g.p = pt(84., -22.);
        g.face = 0.;
        g.velocity = pt(0., -22.);
        assert_eq!(g.race_hazard(), Some(("路障", 22.)));
        g.p.x += 3.;
        assert!(g.race_hazard().is_none());
        g.p.x -= 3.;
        g.race.barriers[0] = Some(impact::Flight::launch(
            track(0).barriers[0],
            g.p,
            g.velocity,
            22.,
            impact::Kind::Barrier,
        ));
        assert!(g.race_hazard().is_none());
        g.race.barriers[0] = None;
        g.velocity = -g.velocity;
        assert!(g.race_hazard().is_none());
        g.velocity = pt(0., -9.);
        assert!(g.race_hazard().is_none());
    }
    #[test]
    fn practice_streak_breaks_on_contact_recovery_and_meetings() {
        let mut g = Game::default();
        g.start_race();
        release(&mut g.race);
        pass(&mut g.race, 1);
        assert_eq!(g.race.pace.streak, 1);
        g.recover_race();
        assert!(g.race.pace.dirty && g.race.ghost().is_none());
        pass(&mut g.race, 2);
        pass(&mut g.race, 3);
        assert_eq!((g.race.pace.streak, g.race.pace.clean), (1, 2));
        let t = track(0);
        g.p = t.grid + pt(0., t.half);
        g.velocity = pt(12., 7.);
        g.clamp_track();
        assert!(g.race.pace.dirty && g.race.pace.streak == 0);
        pass(&mut g.race, 4);
        pass(&mut g.race, 5);
        g.race.open_quiz();
        assert!(g.race.pace.dirty && g.race.pace.streak == 0);
        assert_eq!(g.race.added_ms, 3000);
    }

    #[test]
    fn cockpit_does_not_replace_the_saved_camera_on_exit_or_reset() {
        for first_person in [false, true] {
            let mut g = Game {
                first_person,
                ..Game::default()
            };
            g.start_race();
            g.race.restart_on(2, 7);
            assert!(g.first_person);
            assert_eq!(g.roam_view(), first_person);
            g.stop_race();
            assert_eq!(g.first_person, first_person);
            g.start_race();
            g.mode = PlayMode::Daily;
            g.reset_round(false);
            assert_eq!(g.first_person, first_person);
            assert!(!g.race.active && !g.driving);
        }
        assert_eq!(race_clock(59.999), "1:00.00");
        assert_eq!(race_clock(125.125), "2:05.13");
    }

    #[test]
    fn skipping_a_gate_never_completes_a_lap() {
        let mut r = Race::start(0, 3);
        release(&mut r);
        for _ in 0..3 {
            assert_eq!(pass(&mut r, 2), None);
            assert_eq!(r.lap, 1);
            assert_eq!(r.next, 1);
            assert_eq!(pass(&mut r, 0), None);
            assert_eq!(r.lap, 1);
        }
        assert!(!r.finished());
        assert_eq!(r.splits, [0.; LAPS as usize]);
    }

    #[test]
    fn penalties_extend_the_live_clock() {
        let mut r = Race::start(0, 3);
        release(&mut r);
        let before = r.clock;
        r.penalize(1.5);
        assert!((r.clock - before - 1.5).abs() < 1e-4);
        assert!((r.penalty - 1.5).abs() < 1e-4);
        assert!(r.flash > 0.);
        r.penalize(0.6);
        assert!((r.penalty - 2.1).abs() < 1e-4);
    }

    #[test]
    fn restart_keeps_only_the_best_lap_and_rearms_the_countdown() {
        let mut r = Race::start(0, 3);
        release(&mut r);
        let n = track(0).gates.len();
        for i in 1..n {
            pass(&mut r, i);
        }
        pass(&mut r, 0);
        let best = r.best;
        assert!(best.is_some());
        r.reset();
        assert!(r.active);
        assert_eq!(r.lap, 1);
        assert_eq!(r.next, 1);
        assert_eq!(r.clock, 0.);
        assert_eq!(r.splits, [0.; LAPS as usize]);
        assert_eq!(r.penalty, 0.);
        assert_eq!(r.best, best);
        assert!(!r.released());
    }

    #[test]
    fn every_track_is_a_closed_loop_with_gates_on_the_road() {
        for index in 0..COURSES {
            let t = track(index);
            assert!(t.pts.len() >= 4, "track {index}");
            assert_eq!(t.gates.len(), [6, 6, 6, 9, 12, 8][index], "track {index}");
            // A track has to leave the car room to steer: 4 m each side of
            // the line is the floor. Track B sits exactly at 4.0 because its
            // southern corners follow the 8.95 m pavement ring round the west
            // planting island, the narrowest real tarmac the loop crosses.
            assert!(t.half >= 4., "track {index} is too narrow");
            // Gates sit on the racing line and can be driven through.
            for (i, gate) in t.gates.iter().enumerate() {
                let gap = (0..t.pts.len())
                    .map(|k| {
                        let (a, b, _, _) = leg(t, k);
                        let ab = b - a;
                        let u = ((gate.at - a).dot(ab) / ab.length_squared()).clamp(0., 1.);
                        (a + ab * u).distance(gate.at)
                    })
                    .fold(f32::MAX, f32::min);
                assert!(
                    gap < 1.2,
                    "track {index} gate {i} is {gap:.1} m off the line"
                );
                assert!(gate.half >= 4., "track {index} gate {i}");
                assert!(
                    wall_hit(t, gate.at).is_none(),
                    "track {index} gate {i} fenced"
                );
            }
            // Total length is a real circuit, not a stub.
            let len: f32 = (0..t.pts.len()).map(|k| leg(t, k).3).sum();
            assert!(len > 300., "track {index} is {len:.0} m");
            assert!(t.gates.iter().all(|g| wall_hit(t, g.at).is_none()));
        }
    }

    #[test]
    fn gates_are_ordered_along_each_loop() {
        for index in 0..COURSES {
            let t = track(index);
            let mut seen = vec![];
            for (i, gate) in t.gates.iter().enumerate() {
                let at = leg_at(t, gate.at);
                seen.push((at, i));
            }
            // The start gate is on the first leg; the rest follow downstream.
            let legs: Vec<usize> = seen.iter().map(|s| s.0).collect();
            assert_eq!(legs[0], 0, "track {index} start gate is on leg {}", legs[0]);
            assert!(
                legs.windows(2).all(|w| w[0] <= w[1]),
                "track {index} gates out of order: {legs:?}"
            );
        }
    }

    #[test]
    fn fences_keep_the_car_on_every_circuit() {
        for index in 0..COURSES {
            let t = track(index);
            assert!(wall_hit(t, t.grid).is_none(), "track {index} grid");
        }
        // Track A: straight across the east fence is pushed back inside.
        let t = track(0);
        let (p, n) = wall_hit(t, pt(96., 20.)).expect("east fence");
        assert!(p.x < 90. && n.x < 0., "{p:?} {n:?}");
        // The infield block is fenced off: the car is pushed back to the road.
        let (p, _) = wall_hit(t, pt(20., 20.)).expect("infield fence");
        assert!(p.x < -70. || p.x > 74. || p.y < -207. || p.y > 76., "{p:?}");
        // Track B: beyond the western end of the long straight.
        let (p, _) = wall_hit(track(1), pt(-262., 40.)).expect("west fence");
        assert!(p.x > -254.5, "{p:?}");
        // Track C: inside the Boxue ellipse is off limits.
        let (p, _) = wall_hit(track(2), pt(0., -300.)).expect("infield");
        assert!(
            !(p.x > -80. && p.x < 84. && p.y > -352. && p.y < -220.),
            "{p:?}"
        );
    }

    #[test]
    fn the_whole_racing_line_is_inside_the_fences() {
        for index in 0..COURSES {
            let t = track(index);
            for i in 0..t.pts.len() {
                let (a, _, d, len) = leg(t, i);
                for k in 0..=10 {
                    let u = len * k as f32 / 10.;
                    for off in [-(t.half - 1.6), 0., t.half - 1.6] {
                        let p = a + d * u + d.perp() * off;
                        assert!(
                            wall_hit(t, p).is_none(),
                            "track {index} leg {i} offset {off} at {p:?} is outside"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn fence_geometry_lands_on_every_circuit() {
        for index in 0..COURSES {
            let t = track(index);
            eprintln!(
                "{} lap distance {:.1}",
                t.name,
                (0..t.pts.len()).map(|i| leg(t, i).3).sum::<f32>()
            );
            let mut sc = Scene::render_only();
            fences(&mut sc, t);
            let (mut lo, mut hi) = (
                vec3(f32::MAX, f32::MAX, f32::MAX),
                vec3(f32::MIN, f32::MIN, f32::MIN),
            );
            let mut n = 0;
            for part in &sc.parts {
                for v in &part.vertices {
                    lo = lo.min(v.position);
                    hi = hi.max(v.position);
                    n += 1;
                }
            }
            assert!(n > 1000, "track {index}");
            let mut a = t.pts[0];
            let mut b = t.pts[0];
            for p in t.pts {
                a = a.min(*p);
                b = b.max(*p);
            }
            let rail = t.half * 3. + 0.4;
            assert!(
                lo.x >= a.x - rail && hi.x <= b.x + rail,
                "track {index} {lo:?} {hi:?}"
            );
            assert!(
                lo.z >= a.y - rail && hi.z <= b.y + rail,
                "track {index} {lo:?} {hi:?}"
            );
            if index < TRACKS.len() {
                assert!(hi.y <= 1.4, "track {index} fence is too tall: {}", hi.y);
            } else {
                // The southern approach climbs. Check actual height above
                // the local shoulder, not altitude relative to the start.
                for v in sc.parts.iter().flat_map(|part| &part.vertices) {
                    let x = v.position;
                    let above = x.y - traversal::vehicle_ground(pt(x.x, x.z));
                    assert!(
                        (-0.28..=1.4).contains(&above),
                        "track {index} {x:?} height {above}"
                    );
                }
            }
        }
    }

    #[test]
    fn hitting_the_fence_kills_the_speed_into_it() {
        let t = track(0);
        let (p, v) = wall_arrest(t, pt(90.4, 20.), pt(12., 0.)).expect("east fence");
        assert!(p.x < 88.6, "{p:?}");
        assert!(v.x <= 0., "{v:?}");
        assert!(wall_arrest(t, pt(84., 20.), pt(12., 0.)).is_none());
    }

    #[test]
    fn soft_wall_hits_preserve_tangential_speed_without_a_second_bounce() {
        let t = track(0);
        let (_, slide) = wall_arrest(t, pt(90., 20.), pt(0., -25.)).unwrap();
        assert_eq!(slide, pt(0., -25.));
        let (_, hard) = wall_arrest(t, pt(90., 20.), pt(32., 0.)).unwrap();
        assert!((-2.4..0.).contains(&hard.x));
        let (_, soft) = wall_arrest(t, pt(90., 20.), -hard).unwrap();
        assert_eq!(soft, Vec2::ZERO);
    }

    #[test]
    fn the_car_cannot_drive_out_of_the_circuit() {
        let mut g = Game::default();
        g.start_race();
        g.p = pt(86., 20.);
        g.face = 0.;
        g.velocity = pt(30., 0.);
        for _ in 0..600 {
            g.p += g.velocity * (1. / 60.);
            g.clamp_track();
        }
        assert!(g.p.x < 89., "left the track at {:?}", g.p);
        assert!(g.velocity.x <= 0., "{:?}", g.velocity);
        assert!(g.race.wall > 0.);
        g.p = pt(20., 20.);
        g.velocity = pt(0., 20.);
        for _ in 0..600 {
            g.p += g.velocity * (1. / 60.);
            g.clamp_track();
        }
        assert!(
            !(g.p.x > -74. && g.p.x < 78. && g.p.y > -211. && g.p.y < 81.),
            "cut the infield at {:?}",
            g.p
        );
    }

    #[test]
    fn route_lengths_follow_bends_and_wrap_to_the_finish() {
        for i in 0..COURSES {
            let t = track(i);
            let mut total = 0.;
            for (j, g) in t.gates.iter().enumerate() {
                let dest = t.gates[(j + 1) % t.gates.len()].at;
                let distance = route_to(t, g.at, dest, |a, b| {
                    assert!(wall_hit(t, (a + b) * 0.5).is_none());
                });
                assert!(distance > 0.);
                total += distance;
            }
            let lap: f32 = (0..t.pts.len()).map(|j| leg(t, j).3).sum();
            assert!((total - lap).abs() < 0.1);
        }
    }

    #[test]
    fn guide_reads_straights_and_bends() {
        let t = track(0);
        // Straight down the south road: no turn, 110 m to the east corner.
        let (turn, along) = track_guide(t, t.grid, t.heading);
        assert!(turn.abs() < 0.02, "{turn}");
        assert!((along - 110.).abs() < 1., "{along}");
        // On the east road heading north, the north corner is 247 m away.
        let (turn, along) = track_guide(t, pt(84., 30.), 0.);
        assert!(turn.abs() < 0.02);
        assert!((along - 247.).abs() < 1., "{along}");
        // 20 m short of the east corner the guide calls a left turn.
        let (turn, along) = track_guide(t, pt(64., 87.), t.heading);
        assert!(turn < -1.2, "{turn}");
        assert!((along - 20.).abs() < 1., "{along}");
        // 20 m short of the west corner on the north road: left turn again.
        let (turn, along) = track_guide(t, pt(-60., -217.), -PI * 0.5);
        assert!(turn < -1.2, "{turn}");
        assert!((along - 20.).abs() < 1., "{along}");
        // The Boxue loop reads its top-left bend the same way.
        let bend = track_guide(track(2), pt(-80., -230.), -PI * 0.5);
        assert!(bend.0.abs() > 0.3, "{bend:?}");
    }

    #[test]
    fn nitro_gives_three_bursts_with_a_cooldown() {
        let mut r = Race::start(0, 11);
        assert!(!r.burn(), "no nitro before the start");
        release(&mut r);
        assert!(r.burn());
        assert_eq!(r.nitro, NITRO_USES - 1);
        assert!(r.boost > 0. && r.cool > 0.);
        assert!(!r.burn(), "still cooling");
        let t = track(0);
        for _ in 0..(NITRO_COOL / 0.05) as i32 + 4 {
            r.tick(0.05, t.grid, t.grid, t);
        }
        assert!(r.cool <= 0.);
        assert!(r.burn());
        assert_eq!(r.nitro, NITRO_USES - 2);
        for _ in 0..(NITRO_COOL / 0.05) as i32 + 4 {
            r.tick(0.05, t.grid, t.grid, t);
        }
        assert!(r.burn());
        assert_eq!(r.nitro, 0);
        for _ in 0..(NITRO_COOL / 0.05) as i32 + 4 {
            r.tick(0.05, t.grid, t.grid, t);
        }
        assert!(!r.burn(), "the bottle must stay empty");
        assert_eq!(r.nitro, 0);
    }

    #[test]
    fn every_circuit_still_runs_on_real_campus_roads() {
        // The campus geometry moves with the main line (v1.6/v1.7 rebuilt the
        // east and north roads), so a circuit must be re-checked after a merge.
        let s = crate::campus::roads_only();
        for index in 0..COURSES {
            let t = track(index);
            let (mut on, mut total) = (0, 0);
            for i in 0..t.pts.len() {
                let (a, b, _, len) = leg(t, i);
                let steps = (len / 4.).max(1.) as usize;
                for k in 0..=steps {
                    let p = a + (b - a) * (k as f32 / steps as f32);
                    total += 1;
                    if crate::campus::on_road(&s, p) {
                        on += 1;
                    }
                }
            }
            assert!(
                on * 10 >= total * 9,
                "track {index} is off the tarmac: {on}/{total}"
            );
        }
    }

    #[test]
    fn no_circuit_fence_cuts_across_a_planting_island() {
        // The north-west corner of 外环长线 is the (-250, -217) roundabout.
        // Its planting bed is r = 16.5 (campus::roads::ISLANDS), so the racing
        // line has to go round the pavement ring, not over the flowers.
        const BEDS: [(f32, f32, f32); 1] = [(-250., -217., 16.5)];
        let t = track(1);
        for i in 0..t.pts.len() {
            let (a, b, d, len) = leg(t, i);
            let n = d.perp();
            let steps = (len / 2.).max(1.) as usize;
            for k in 0..=steps {
                let p = a + (b - a) * (k as f32 / steps as f32);
                for side in [-1f32, 1.] {
                    for extra in [0., t.half - 0.2, t.half] {
                        let edge = p + n * side * extra;
                        for (x, z, bed) in BEDS {
                            let out = edge.distance(Vec2::new(x, z));
                            assert!(
                                out > bed,
                                "track 1 leg {i} runs {:.2} m into the bed at ({x}, {z})",
                                bed - out
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_guardrail_stands_on_tarmac_at_the_roundabouts() {
        // campus::roads draws each planting island as an asphalt oval (radius
        // 23 m at the east circle, 26 m at the west one) with a stone kerb ring
        // at inner + 0.55 laid on top, and `s.wall` rows inside the planting.
        // A rail panel whose 0.42 m kerb foot lands on that stone rim reads as
        // a corner built on the flower bed, and the driver gets stopped short
        // of it. Every rail vertex has to stay on bare asphalt instead.
        const ISLANDS: [(f32, f32, f32, f32); 2] =
            [(254., -213., 23., 11.5), (-250., -217., 26., 16.5)];
        let foot = 0.21;
        for index in 0..COURSES {
            let t = track(index);
            for side in [-1f32, 1.] {
                let line = offset_loop(t.pts, side * (t.half - 0.15));
                for (i, p) in line.iter().enumerate() {
                    for (x, z, rim, bed) in ISLANDS {
                        let stone = bed + 0.55;
                        let r = p.distance(pt(x, z));
                        if r >= rim + 2. {
                            continue;
                        }
                        assert!(
                            r > stone + foot + 0.1,
                            "track {index} rail {i} sits {:.2} m on the bed kerb at ({x}, {z})",
                            stone + foot - r
                        );
                        assert!(
                            r < rim - foot - 0.1,
                            "track {index} rail {i} hangs {:.2} m over the rim at ({x}, {z})",
                            r + foot - rim
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn corner_hits_never_throw_the_car_across_the_track() {
        for index in 0..COURSES {
            let t = track(index);
            let keep = t.half - RAIL_GAP;
            for i in 0..t.pts.len() {
                let (_, corner, d, _) = leg(t, i);
                let n = d.perp();
                for side in [-1f32, 1.] {
                    for extra in [0.15, 0.8, 2.5] {
                        let p = corner + n * side * (t.half + extra);
                        let Some((q, normal)) = wall_hit(t, p) else {
                            continue;
                        };
                        // A local sideways nudge, never a hop to another leg.
                        assert!(
                            q.distance(p) <= keep + extra + 1.5,
                            "track {index} leg {i} jumped {:.1} m",
                            q.distance(p)
                        );
                        assert!(
                            normal.dot(n * side) < 0.,
                            "track {index} leg {i} normal points outward"
                        );
                        assert!(
                            wall_hit(t, q).is_none(),
                            "track {index} leg {i} still fenced at {q:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_wheel_turns_the_way_the_car_turns() {
        let rest = wheel_angle(0.);
        let right = wheel_angle(1.);
        let left = wheel_angle(-1.);
        // Steering right must move the rim (and the hands on it) clockwise,
        // which on screen is a growing angle and a marker to the right.
        assert!(right > rest && left < rest);
        assert!((right - rest - 0.8).abs() < 1e-6);
        let marker_x = |a: f32| a.cos();
        assert!(marker_x(right) > marker_x(rest) + 0.5);
        assert!(marker_x(left) < marker_x(rest) - 0.5);
    }

    #[test]
    fn the_quiz_holds_the_car_and_counts_the_answers() {
        let mut r = Race::start(0, 13);
        release(&mut r);
        r.open_quiz();
        assert!(r.quiz_active());
        assert_eq!(r.phase, Phase::Quiz);
        assert!(!r.released());
        // The sign-in page ignores answer keys.
        assert!(!r.answer(0));
        let t = track(0);
        let before = r.clock;
        r.tick(1., t.grid, t.grid, t);
        assert!(
            (r.clock - before - 1.).abs() < 1e-4,
            "the clock keeps running"
        );
        assert!(r.penalty > 0.9);
        if let Some(q) = r.quiz.as_mut() {
            q.stage = 1;
        }
        // A wrong answer stays on the same number, counts the attempt and swaps
        // in a question the player has not seen yet.
        let first = r.quiz.map(|q| q.order[0]).unwrap_or(0);
        let wrong = (ASKS[first].right + 1) % 3;
        assert!(!r.answer(wrong));
        assert_eq!(r.quiz.map(|q| q.stage), Some(1), "wrong keeps the question");
        assert_eq!(r.quiz.map(|q| q.tries), Some(1));
        assert_eq!(r.quiz.map(|q| q.picked[0]), Some(-1));
        let swapped = r.quiz.map(|q| q.order[0]).unwrap_or(0);
        assert_ne!(swapped, first, "a wrong answer asks something else");
        assert!(r.quiz.map(|q| q.seen[swapped]).unwrap_or(false));
        assert_eq!(r.quiz.unwrap().submitted.unwrap().0, first);
        // The feedback pause swallows input, then the new question is live.
        assert!(!r.answer(0), "keys are ignored during feedback");
        r.tick(1.6, t.grid, t.grid, t);
        assert!(r.quiz.map(|q| q.feedback().is_none()).unwrap_or(false));
        assert_eq!(r.quiz.unwrap().submitted, None);
        assert_eq!(r.quiz.map(|q| q.stage), Some(1));
        // Three right answers, each after its own feedback pause.
        for i in 0..3usize {
            let slot = r.quiz.map(|q| q.order[i]).unwrap_or(0);
            let right = ASKS[slot].right;
            r.answer(right);
            assert_eq!(
                r.quiz.map(|q| q.stage),
                Some(i as u8 + 1),
                "a right answer waits for its feedback"
            );
            r.tick(0.8, t.grid, t.grid, t);
            if i < 2 {
                assert_eq!(r.quiz.map(|q| q.stage), Some(i as u8 + 2));
            }
        }
        assert!(
            !r.quiz_active(),
            "quiz should end after three right answers"
        );
        assert_eq!(r.phase, Phase::Running);
        assert_eq!(r.quiz_done, Some((3, 1)));
        assert_eq!(r.quiz.map_or(0, |q| q.right), 0);
    }

    #[test]
    fn six_unique_rankings_and_clean_gate_rewards_only_on_long_courses() {
        for i in 0..COURSES {
            let t = track(i);
            let classic = i < TRACKS.len();
            let board = ranked_board(i).unwrap();
            assert!(board.short_label().contains(t.name));
            assert!(!BOARDS[..i].contains(&board));
            if !classic {
                let parent = track(i - TRACKS.len());
                let length = |t: &Track| (0..t.pts.len()).map(|j| leg(t, j).3).sum::<f32>();
                assert!(length(t) > 1.6 * length(parent));
            }
            let mut r = Race::start(i, 7);
            release(&mut r);
            assert!(r.burn());
            pass(&mut r, 1);
            r.penalize(1.);
            for n in 2..=4 {
                pass(&mut r, n);
            }
            assert_eq!(r.nitro, NITRO_USES - 1);
            pass(&mut r, 5);
            assert_eq!(r.nitro, NITRO_USES - u8::from(classic));
        }
    }

    #[test]
    fn the_counsellor_spawns_on_the_road_away_from_the_gates() {
        for index in 0..COURSES {
            let mut r = Race::start(index, 21 + index as u64);
            let t = track(index);
            for _ in 0..6 {
                r.counselor = None;
                r.spawn_counselor(t);
                let at = r.counselor.expect("spawned").at;
                assert!(r.prev.distance(at) > 72.);
                assert!(
                    t.barriers
                        .iter()
                        .chain(t.cones)
                        .all(|p| p.distance(at) > 12.)
                );
                assert!(wall_hit(t, at).is_none(), "track {index} off the road");
                assert!(t.gates.iter().all(|g| g.at.distance(at) > 20.));
            }
        }
    }

    #[test]
    fn host_wires_the_mode_without_touching_the_daily_state() {
        let mut g = Game::default();
        g.journal.records.badges = 5;
        g.visited = 127;
        g.start_race();
        assert_eq!(g.mode, PlayMode::Race);
        assert!(g.driving && g.first_person && !g.bike);
        assert!(g.race.active);
        g.visited = 0;
        g.navigate(&[]);
        assert!(g.path.is_empty());
        g.visited = 127;
        assert_eq!(g.p, track(g.race.track).grid);
        assert_eq!(g.face, track(g.race.track).heading);
        g.stop_race();
        assert_eq!(g.mode, PlayMode::Daily);
        assert!(!g.driving && !g.race.active);
        assert_eq!(g.journal.records.badges, 5);
        assert_eq!(g.visited, 127);
    }

    #[test]
    fn the_workshop_choice_selects_the_track() {
        let mut g = Game::default();
        g.journal.workshop.track = 2;
        g.start_race();
        assert_eq!(g.race.track, 2);
        assert_eq!(g.p, track(2).grid);
        assert_eq!(g.face, track(2).heading);
        // Out of range choices fall back to the last circuit.
        for i in TRACKS.len()..COURSES {
            g.journal.workshop.track = i;
            g.start_race();
            assert_eq!(g.race.track, i);
            g.stop_race();
        }
        g.journal.workshop.track = 9;
        g.start_race();
        assert_eq!(g.race.track, TRACKS.len() - 1);
    }
    #[test]
    fn nothing_stands_in_the_driving_lane() {
        // 外环长线 once ran down the centre of 校园大道, where a row of
        // delineator posts and a planted island sit between the two
        // carriageways. Campus scenery is solid, so the car simply stopped in
        // the middle of the road ("道路中间有花坛，开不过去"). Every point the
        // car centre can reach inside a corridor has to be free of scene
        // solids, not just the centre line.
        let s = crate::campus::world();
        let r = 1.02;
        for index in 0..COURSES {
            let t = track(index);
            let keep = (t.half - RAIL_GAP).max(1.2);
            for i in 0..t.pts.len() {
                let (a, b, d, len) = leg(t, i);
                let n = d.perp();
                let steps = (len / 1.5).max(1.) as usize;
                for k in 0..=steps {
                    let p = a + (b - a) * (k as f32 / steps as f32);
                    // The outermost 30% of a corridor can hold kerbside
                    // street furniture; the lane itself must be clear.
                    for off in [0., keep * 0.35, keep * 0.7] {
                        for side in [-1f32, 1.] {
                            let q = if off == 0. { p } else { p + n * side * off };
                            let g = traversal::vehicle_ground(q);
                            if let Some(solid) = s
                                .contact_candidates(q)
                                .find(|s| s.overlaps(q, r, g + 0.095, g + 1.55))
                            {
                                panic!(
                                    "track {index} leg {i} offset {:.1} blocked by a solid at ({:.1}, {:.1}) r({:.2}, {:.2})",
                                    off * side,
                                    solid.p.x,
                                    solid.p.y,
                                    solid.radius.x,
                                    solid.radius.y
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
