//! Shared cloud leaderboard client for `app.liunianai.cn/api/v1/app/leaderboards`.
//! Zero external crates: uses WinINet HTTPS on Windows and `fetch` bridge on wasm32.
//! Zero admin tokens or static signing secrets are ever embedded in client code.

#[cfg(any(target_os = "windows", test))]
use crate::update;
#[cfg(target_os = "windows")]
use std::sync::mpsc::{self, Receiver};
#[cfg(target_os = "windows")]
use std::thread;

#[cfg(any(target_os = "windows", test))]
const LB_BASE_URL: &str = "https://app.liunianai.cn";
const DEFAULT_DISPLAY_NAME: &str = "南湖学子";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardKey {
    InvasionScore,
    CampusTrial,
    LibraryDefense,
    LibraryRelaxed,
    RaceCentral,
    RaceOuter,
    RaceAcademy,
    RaceSouth,
    RaceDouble,
    RaceSwitchback,
}

impl BoardKey {
    pub fn library(relaxed: bool) -> Self {
        if relaxed {
            Self::LibraryRelaxed
        } else {
            Self::LibraryDefense
        }
    }
    pub fn is_race(self) -> bool {
        matches!(
            self,
            Self::RaceCentral
                | Self::RaceOuter
                | Self::RaceAcademy
                | Self::RaceSouth
                | Self::RaceDouble
                | Self::RaceSwitchback
        )
    }
    pub fn is_library(self) -> bool {
        matches!(self, Self::LibraryDefense | Self::LibraryRelaxed)
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvasionScore => "invasion_score",
            Self::CampusTrial => "campus_trial",
            Self::LibraryDefense => "library_defense",
            Self::LibraryRelaxed => "library_relaxed",
            Self::RaceCentral => "race_central",
            Self::RaceOuter => "race_outer",
            Self::RaceAcademy => "race_academy",
            Self::RaceSouth => "race_south",
            Self::RaceDouble => "race_double",
            Self::RaceSwitchback => "race_switchback",
        }
    }
    pub fn short_label(self) -> &'static str {
        match self {
            Self::InvasionScore => "奶蛙高分榜",
            Self::CampusTrial => "环校竞速榜",
            Self::LibraryDefense => "守馆标准榜",
            Self::LibraryRelaxed => "守馆轻松榜",
            Self::RaceCentral => "飞车 · 中环经典",
            Self::RaceOuter => "飞车 · 外环长线",
            Self::RaceAcademy => "飞车 · 学府环线",
            Self::RaceSouth => "飞车 · 南湖大环",
            Self::RaceDouble => "飞车 · 南北双环",
            Self::RaceSwitchback => "飞车 · 学府折返",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::InvasionScore => Self::CampusTrial,
            Self::CampusTrial => Self::LibraryDefense,
            Self::LibraryDefense => Self::LibraryRelaxed,
            Self::LibraryRelaxed => Self::RaceCentral,
            Self::RaceCentral => Self::RaceOuter,
            Self::RaceOuter => Self::RaceAcademy,
            Self::RaceAcademy => Self::RaceSouth,
            Self::RaceSouth => Self::RaceDouble,
            Self::RaceDouble => Self::RaceSwitchback,
            Self::RaceSwitchback => Self::InvasionScore,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub display_name: String,
    pub score_value: i64,
    pub duration_ms: Option<i64>,
    pub trust_tier: u8,
    pub is_pro_verified: bool,
    pub grade: String,
    pub major: String,
    pub integrity_pct: Option<i64>,
    pub vehicle: String,
    pub fastest_lap_ms: Option<i64>,
    pub edition: String,
}

impl LeaderboardEntry {
    pub fn detail(&self, board: BoardKey) -> String {
        let mut parts = Vec::new();
        match board {
            BoardKey::InvasionScore => {
                if !self.grade.is_empty() {
                    parts.push(self.grade.clone());
                }
                if !self.major.is_empty() {
                    parts.push(self.major.clone());
                }
                if let Some(pct) = self.integrity_pct {
                    parts.push(format!("{pct}%"));
                }
            }
            BoardKey::CampusTrial => return self.vehicle.clone(),
            BoardKey::RaceCentral
            | BoardKey::RaceOuter
            | BoardKey::RaceAcademy
            | BoardKey::RaceSouth
            | BoardKey::RaceDouble
            | BoardKey::RaceSwitchback => {
                return self.fastest_lap_ms.map_or_else(
                    || "三圈完赛".to_owned(),
                    |ms| format!("最快圈 {}", race_time(ms)),
                );
            }
            BoardKey::LibraryDefense | BoardKey::LibraryRelaxed => {
                return DefenseScore::detail(self.score_value);
            }
        }
        parts.join(" · ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyStanding {
    pub rank: Option<u32>,
    pub total: u32,
    pub is_public_listed: bool,
    pub score_value: Option<i64>,
    pub trust_level: String,
    pub name: Option<String>,
    pub next_change: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitBanner {
    pub ok: bool,
    pub message: String,
    pub rank: Option<u32>,
    pub total: u32,
}

/// The first wave is the assault. Only the subsequent waves can suffer a breach.
/// The score alone also encodes the breakdown if a cloud list omits metadata.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct DefenseScore {
    pub cleared: u32,
    pub wave_kills: u32,
    pub flawless: u32,
}

impl DefenseScore {
    pub fn bonus(self) -> i64 {
        let defended = self.cleared.saturating_sub(1);
        99 * i64::from(self.flawless.min(defended)) / i64::from(defended.max(1))
    }

    pub fn points(self) -> i64 {
        // A partial wave currently has at most 84 enemies. Even a simultaneous
        // wipe on the last hit must not be worth a completed wave.
        10_000 * i64::from(self.cleared) + 100 * i64::from(self.wave_kills.min(99)) + self.bonus()
    }

    pub fn detail(points: i64) -> String {
        let n = points.max(0);
        format!(
            "{} 波 · 再击败 {} · 完美 +{}",
            n / 10_000,
            n / 100 % 100,
            n % 100
        )
    }
}

pub(crate) fn race_time(ms: i64) -> String {
    let ms = ms.max(0);
    format!("{}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
}

pub fn format_score(board: BoardKey, score_value: i64) -> String {
    match board {
        BoardKey::InvasionScore | BoardKey::LibraryDefense | BoardKey::LibraryRelaxed => {
            format!("{score_value} 分")
        }
        BoardKey::RaceCentral
        | BoardKey::RaceOuter
        | BoardKey::RaceAcademy
        | BoardKey::RaceSouth
        | BoardKey::RaceDouble
        | BoardKey::RaceSwitchback => race_time(score_value),
        BoardKey::CampusTrial => {
            let secs = (score_value.max(0) as f64) / 1000.0;
            format!("{secs:.2} 秒")
        }
    }
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn validate_leaderboard_path(path: &str) -> bool {
    (path == "/api/v1/app/leaderboards"
        || path.starts_with("/api/v1/app/leaderboards/")
        || path.starts_with("/api/v1/app/leaderboards?"))
        && !path.contains("..")
        && !path.contains('\r')
        && !path.contains('\n')
}

mod transport;

pub fn local_board() -> bool {
    // Unit tests never load an installed account or license into mock requests.
    if cfg!(test) {
        return true;
    }
    #[cfg(target_os = "windows")]
    {
        static LOCAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *LOCAL.get_or_init(|| std::env::args().any(|s| s == "--local-board"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        transport::local_board()
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "windows")))]
    false
}

#[derive(Clone, Debug)]
struct ActiveRun {
    board: BoardKey,
    run_uid: String,
    partition: String,
}
#[derive(Debug)]
enum Action {
    Register,
    List(u64),
    Me(u64),
    Run(u64, BoardKey),
    Submit(u64, BoardKey),
    Rename(String),
}
struct Score {
    board: BoardKey,
    score: i64,
    duration_ms: u32,
    meta: String,
}
struct GuestCall {
    action: Action,
    path: String,
    body: Option<String>,
}
struct GuestSession {
    token: String,
    renew_at: f64,
}
impl GuestSession {
    fn parse(raw: &str, now: f64) -> Result<Self, String> {
        let data = parse_json(raw)?;
        let data = data.get("data").ok_or("缺少游客回执")?;
        let token = data
            .get("guest_token")
            .and_then(Json::as_str)
            .filter(|t| {
                t.starts_with("lngt1.") && t.len() < 2048 && t.bytes().all(|b| b.is_ascii_graphic())
            })
            .ok_or("游客凭据格式错误")?;
        let ttl = data
            .get("expires_in")
            .and_then(Json::as_i64)
            .filter(|t| *t > 60)
            .ok_or("游客凭据已过期")?;
        Ok(Self {
            token: token.to_owned(),
            renew_at: now + (ttl.min(3600) - 60) as f64,
        })
    }
    fn headers(&self) -> Vec<(String, String)> {
        vec![("X-LB-Guest-Token".into(), self.token.clone())]
    }
}
pub struct LeaderboardClient {
    pub board: BoardKey,
    pub defense_best: u32,
    pub relaxed_best: u32,
    pub loading: bool,
    pub entries: Vec<LeaderboardEntry>,
    pub total: u32,
    pub my_standing: Option<MyStanding>,
    pub error: String,
    pub status_banner: Option<SubmitBanner>,
    pub display_name: String,
    pub draft: Option<String>,
    #[cfg(target_arch = "wasm32")]
    editing_web: bool,
    pub saving: bool,
    pub next_change: String,
    device: Option<String>,
    session: Option<GuestSession>,
    guest_queue: Vec<GuestCall>,
    active_run: Option<ActiveRun>,
    waiting: Option<Score>,
    run_pending: bool,
    run_error: String,
    run_id: u64,
    view_id: u64,
    requests: Vec<transport::Pending>,
    toast_queue: Option<String>,
}

impl Default for LeaderboardClient {
    fn default() -> Self {
        Self {
            board: BoardKey::InvasionScore,
            defense_best: 0,
            relaxed_best: 0,
            loading: false,
            entries: Vec::new(),
            total: 0,
            my_standing: None,
            error: String::new(),
            status_banner: None,
            display_name: DEFAULT_DISPLAY_NAME.to_owned(),
            draft: None,
            #[cfg(target_arch = "wasm32")]
            editing_web: false,
            saving: false,
            next_change: String::new(),
            device: None,
            session: None,
            guest_queue: Vec::new(),
            active_run: None,
            waiting: None,
            run_pending: false,
            run_error: String::new(),
            run_id: 0,
            view_id: 0,
            requests: Vec::new(),
            toast_queue: None,
        }
    }
}

fn validate_name(name: &str) -> Result<(), &'static str> {
    if !(2..=12).contains(&name.chars().count()) {
        return Err("昵称长度为 2 至 12 个字");
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(&c))
    {
        return Err("只能使用汉字、英文字母和数字");
    }
    let folded = name.to_ascii_lowercase();
    let letters: String = folded.chars().filter(|c| !c.is_ascii_digit()).collect();
    if include_str!("../assets/leaderboard-deny.txt")
        .lines()
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .any(|w| folded.contains(w) || letters.contains(w))
    {
        return Err("昵称含有违规内容，请换一个");
    }
    Ok(())
}

fn sanitize_display_name(raw: &str) -> String {
    if validate_name(raw).is_ok() {
        raw.into()
    } else {
        DEFAULT_DISPLAY_NAME.into()
    }
}

impl LeaderboardClient {
    pub fn has_submit_auth(&self) -> bool {
        self.device.is_some()
    }
    pub fn identity_label(&self) -> &'static str {
        if self.device.is_some() {
            "本机游客"
        } else {
            "本机存储不可用"
        }
    }
    pub fn explain_identity(&mut self) {
        if self.board.is_library() {
            self.banner(
                true,
                "每波 10000 分，未过波每击败 100 分。第二波起完美防守比例 × 99，取整数。",
            );
            return;
        }
        self.banner(
            true,
            "本机四榜共用昵称，奶蛙和守馆保留最高分，竞速保留最短时间",
        );
    }
    pub fn take_toast(&mut self) -> Option<String> {
        self.toast_queue.take()
    }
    fn banner(&mut self, ok: bool, message: impl Into<String>) {
        self.status_banner = Some(SubmitBanner {
            ok,
            message: message.into(),
            rank: None,
            total: self.total,
        });
    }
    pub fn toggle_board(&mut self) {
        self.select_board(self.board.next());
    }
    pub fn select_board(&mut self, board: BoardKey) {
        self.reset_board(board);
        self.refresh();
    }
    fn reset_board(&mut self, board: BoardKey) {
        self.view_id += 1;
        self.board = board;
        self.loading = false;
        self.entries.clear();
        self.my_standing = None;
        self.status_banner = None;
        self.error.clear();
        self.total = 0;
    }
    pub fn edit_name(&mut self) {
        if self.saving {
            return;
        }
        if !self.next_change.is_empty() {
            self.cancel_edit();
            self.banner(
                false,
                format!("下次可改名时间 {}，到时请刷新", self.next_change),
            );
            return;
        }
        if let Some(name) = self.draft.clone() {
            if let Err(e) = validate_name(&name) {
                self.banner(false, e);
                return;
            }
            if name == self.display_name {
                self.cancel_edit();
                return;
            }
            let board = self.board;
            let Some(headers) = self.device_auth() else {
                self.banner(false, "无法读取本机身份");
                return;
            };
            self.saving = true;
            self.cancel_edit();
            self.banner(true, "正在保存昵称…");
            let body = format!(r#"{{"display_name":{}}}"#, json_escape(&name));
            self.start(
                Action::Rename(name),
                format!("{}/profile", board.path()),
                Some(body),
                headers,
            );
            return;
        }
        self.status_banner = None;
        #[cfg(target_arch = "wasm32")]
        {
            self.editing_web = true;
            transport::open_name(&self.display_name);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            while macroquad::prelude::get_char_pressed().is_some() {}
            self.draft = Some(String::new());
            #[cfg(target_os = "windows")]
            crate::controls::windows_keys::edit_name(true);
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_editor_active(&mut self) -> bool {
        if !self.editing_web {
            return false;
        }
        if let std::task::Poll::Ready(value) = transport::poll_name() {
            self.editing_web = false;
            self.draft = value;
            if self.draft.is_some() {
                self.edit_name();
                // A rejected Web entry must not leave the Windows-only
                // keyboard editor active after its HTML form has closed.
                self.draft = None;
            }
        }
        // Consume the closing gesture too, even if the keyboard sent Enter.
        true
    }
    pub fn cancel_edit(&mut self) {
        #[cfg(target_os = "windows")]
        if self.draft.is_some() && !cfg!(test) {
            crate::controls::windows_keys::edit_name(false);
        }
        self.draft = None;
        self.status_banner = None;
    }
    pub fn accept_name_input(&mut self, composing: bool) {
        #[cfg(not(target_os = "windows"))]
        let _ = composing;
        #[cfg(target_os = "windows")]
        {
            use macroquad::prelude::*;
            let Some(text) = self.draft.as_mut() else {
                return;
            };
            let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
            if !composing && ctrl && is_key_pressed(KeyCode::V) {
                *text = read_clipboard_text().chars().take(13).collect();
            } else if !composing && ctrl && is_key_pressed(KeyCode::A) {
                text.clear();
            }
            if !composing && is_key_pressed(KeyCode::Backspace) {
                text.pop();
            }
            while let Some(c) = get_char_pressed() {
                if (!ctrl || composing) && !c.is_control() && text.chars().count() < 13 {
                    text.push(c)
                }
            }
        }
    }
    fn start(
        &mut self,
        action: Action,
        path: String,
        body: Option<String>,
        headers: Vec<(String, String)>,
    ) {
        if cfg!(test) {
            return;
        }
        if headers.is_empty() && !matches!(action, Action::List(_)) {
            if let Some(session) = self
                .session
                .as_ref()
                .filter(|s| s.renew_at > macroquad::miniquad::date::now())
            {
                self.dispatch(action, path, body, session.headers());
                return;
            }
            let Some(key) = self.device.clone() else {
                self.finish(action, Err("无法读取本机身份".into()));
                return;
            };
            // All simultaneous me/run/submit requests share one session exchange.
            self.guest_queue.push(GuestCall { action, path, body });
            if self.guest_queue.len() == 1 {
                self.dispatch(
                    Action::Register,
                    "/api/v1/app/leaderboards/device-session".into(),
                    Some("{}".into()),
                    vec![("X-LB-Device-Key".into(), key)],
                );
            }
        } else {
            self.dispatch(action, path, body, headers);
        }
    }
    fn dispatch(
        &mut self,
        action: Action,
        path: String,
        body: Option<String>,
        headers: Vec<(String, String)>,
    ) {
        self.requests
            .push(transport::Pending::start(action, path, body, headers));
    }

    // All boards, including profile changes, must resolve to the same device.
    // An empty header list queues a short-lived session exchange in start().
    fn device_auth(&mut self) -> Option<Vec<(String, String)>> {
        if self.device.is_none() && !cfg!(test) {
            self.device = transport::device();
        }
        let key = self.device.as_ref()?;
        Some(if local_board() {
            vec![("X-LB-Guest-Token".into(), key.clone())]
        } else {
            Vec::new()
        })
    }
    pub fn refresh(&mut self) {
        if self.loading
            && self
                .requests
                .iter()
                .any(|r| matches!(r.action, Action::List(id) if id==self.view_id))
        {
            return;
        }
        self.reload();
    }
    const FILTER: &'static str = "partition=default&period=current&min_trust=guest";

    // The pre-game editor only needs the current nickname. Opening it
    // repeatedly must not refresh standings or enqueue duplicate requests.
    pub(crate) fn ensure_profile(&mut self) {
        let pending = |a: &Action| matches!(a, Action::Me(id) if *id == self.view_id);
        if self.my_standing.is_some()
            || self.saving
            || self.requests.iter().any(|r| pending(&r.action))
            || self.guest_queue.iter().any(|call| pending(&call.action))
        {
            return;
        }
        if let Some(headers) = self.device_auth() {
            self.start(
                Action::Me(self.view_id),
                format!("{}/me?{}", self.board.path(), Self::FILTER),
                None,
                headers,
            );
        }
    }

    fn reload(&mut self) {
        self.view_id += 1;
        self.loading = true;
        self.my_standing = None;
        self.error.clear();
        self.status_banner = None;
        let path = self.board.path();
        let filter = Self::FILTER;
        self.start(
            Action::List(self.view_id),
            format!("{path}?{filter}&limit=10"),
            None,
            vec![],
        );
        self.ensure_profile();
    }
    pub fn begin_run(&mut self, board: BoardKey) {
        if cfg!(test) {
            return;
        }
        #[cfg(target_os = "windows")]
        if std::env::args().any(|a| matches!(a.as_str(), "--survey" | "--demo")) {
            return;
        }
        self.run_id += 1;
        self.active_run = None;
        self.waiting = None;
        self.run_error.clear();
        self.run_pending = false;
        let Some(headers) = self.device_auth() else {
            self.run_error = "无法读取本机身份".into();
            return;
        };
        self.run_pending = true;
        self.start(
            Action::Run(self.run_id, board),
            format!("{}/runs", board.path()),
            Some(r#"{"partition_key":"default"}"#.into()),
            headers,
        );
    }
    #[allow(clippy::too_many_arguments)]
    pub fn submit_invasion(
        &mut self,
        score: u32,
        duration_ms: u32,
        grade: &str,
        major: &str,
        integrity_pct: u32,
        mini_frogs: usize,
        rescued: usize,
    ) {
        let meta = format!(
            r#"{{"grade":{},"major":{},"integrity_pct":{},"mini_frogs":{},"rescued":{},"edition":{}}}"#,
            json_escape(grade),
            json_escape(major),
            integrity_pct,
            mini_frogs,
            rescued,
            json_escape(EDITION)
        );
        self.submit(Score {
            board: BoardKey::InvasionScore,
            score: score.into(),
            duration_ms,
            meta,
        });
    }
    pub(crate) fn submit_defense(&mut self, score: DefenseScore, duration_ms: u32, relaxed: bool) {
        if score.cleared == 0 {
            return;
        }
        let board = BoardKey::library(relaxed);
        if self.board != board {
            self.reset_board(board);
        }
        let meta = format!(
            r#"{{"cleared":{},"wave_kills":{},"flawless":{},"edition":{}}}"#,
            score.cleared,
            score.wave_kills,
            score.flawless,
            json_escape(EDITION)
        );
        self.submit(Score {
            board,
            score: score.points(),
            duration_ms: duration_ms.max(1),
            meta,
        });
    }
    pub(crate) fn submit_race(&mut self, board: BoardKey, laps: [u32; 3], added_ms: u32) {
        let Some(total) = laps.iter().try_fold(0u32, |sum, &lap| sum.checked_add(lap)) else {
            return;
        };
        if !board.is_race()
            || laps.contains(&0)
            || total <= added_ms
            || self
                .active_run
                .as_ref()
                .is_some_and(|run| run.board != board)
        {
            return;
        }
        self.reset_board(board);
        let meta = format!(
            r#"{{"lap1_ms":{},"lap2_ms":{},"lap3_ms":{},"added_ms":{},"edition":{}}}"#,
            laps[0],
            laps[1],
            laps[2],
            added_ms,
            json_escape(EDITION)
        );
        // The three splits already contain every penalty. Only fixed time
        // additions are excluded from elapsed play time (quiz time is real).
        self.submit(Score {
            board,
            score: i64::from(total),
            duration_ms: total - added_ms,
            meta,
        });
    }

    pub fn submit_trial(&mut self, elapsed_secs: f32, vehicle: &str) {
        let ms = (elapsed_secs.max(0.) * 1000.).round() as u32;
        let meta = format!(
            r#"{{"vehicle":{},"edition":{}}}"#,
            json_escape(vehicle),
            json_escape(EDITION)
        );
        self.submit(Score {
            board: BoardKey::CampusTrial,
            score: ms.into(),
            duration_ms: ms,
            meta,
        });
    }
    fn submit(&mut self, s: Score) {
        if self.run_pending {
            self.waiting = Some(s);
            return;
        }
        let board = s.board;
        if self
            .active_run
            .as_ref()
            .is_some_and(|run| run.board != board)
        {
            return;
        }
        let Some(run) = self.active_run.take() else {
            if board.is_race() {
                self.banner(false, "未取得开局回执，本次成绩未上传");
            }
            let error = if self.run_error.is_empty() {
                "未取得开局回执"
            } else {
                &self.run_error
            };
            self.toast_queue = Some(if board.is_library() {
                format!("{}未连接，成绩未上传", board.short_label())
            } else {
                format!("成绩未上传：{error}")
            });
            return;
        };
        let Some(headers) = self.device_auth() else {
            if board.is_race() {
                self.banner(false, "无法读取本机身份，本次成绩未上传");
            }
            self.toast_queue = Some("授权凭据不可用".into());
            return;
        };
        let body = format!(
            r#"{{"run_uid":{0},"idempotency_key":{0},"partition_key":{1},"score_value":{2},"duration_ms":{3},"metadata":{4}}}"#,
            json_escape(&run.run_uid),
            json_escape(&run.partition),
            s.score,
            s.duration_ms,
            s.meta
        );
        self.start(
            Action::Submit(self.run_id, board),
            format!("{}/submit", board.path()),
            Some(body),
            headers,
        );
    }

    pub fn poll(&mut self) {
        let mut i = 0;
        while i < self.requests.len() {
            let Some(result) = self.requests[i].poll() else {
                i += 1;
                continue;
            };
            let request = self.requests.swap_remove(i);
            self.finish(request.action, result);
        }
    }
    fn finish(&mut self, action: Action, result: Result<HttpResp, String>) {
        match &action {
            Action::List(id) | Action::Me(id) if *id != self.view_id => return,
            Action::Run(id, _) | Action::Submit(id, _) if *id != self.run_id => return,
            _ => {}
        }
        let response = result.and_then(|r| {
            if (200..300).contains(&r.status) {
                Ok(r.body)
            } else if r.status == 401 {
                self.session = None;
                Err("游客凭据已过期，请刷新".into())
            } else {
                Err(extract_error_msg(&r.body, r.status))
            }
        });
        match action {
            Action::Register => {
                let result = response
                    .and_then(|raw| GuestSession::parse(&raw, macroquad::miniquad::date::now()));
                let calls = std::mem::take(&mut self.guest_queue);
                match result {
                    Ok(session) => {
                        for call in calls {
                            if matches!(call.action,Action::Run(id,_) if id!=self.run_id)
                                || matches!(call.action,Action::Me(id) if id!=self.view_id)
                            {
                                continue;
                            }
                            self.dispatch(call.action, call.path, call.body, session.headers());
                        }
                        self.session = Some(session);
                    }
                    Err(e) => {
                        self.session = None;
                        for call in calls {
                            self.finish(call.action, Err(e.clone()))
                        }
                    }
                }
            }
            Action::List(_) => {
                self.loading = false;
                match response.and_then(|raw| parse_standings_json(&raw)) {
                    Ok((rows, total)) => {
                        self.entries = rows;
                        self.total = total;
                        self.error.clear();
                    }
                    Err(e) => self.error = e,
                }
            }
            Action::Me(_) => match response.and_then(|raw| parse_me_json(&raw)) {
                Ok(me) => {
                    if let Some(name) = &me.name {
                        self.display_name = name.clone();
                    }
                    self.next_change = me.next_change.clone();
                    self.my_standing = Some(me);
                }
                Err(e) => {
                    if !self.saving {
                        self.banner(false, e)
                    }
                }
            },
            Action::Run(_, board) => {
                self.run_pending = false;
                match response.and_then(|raw| parse_run_json(&raw, board)) {
                    Ok(r) => self.active_run = Some(r),
                    Err(e) => self.run_error = e,
                }
                if let Some(score) = self.waiting.take().filter(|s| s.board == board) {
                    self.submit(score)
                }
            }
            Action::Submit(_, board) => match response.and_then(|raw| parse_submit_json(&raw)) {
                Ok(b) => {
                    self.toast_queue = Some(format!("{}：{}", board.short_label(), b.message));
                    if self.board == board {
                        self.reload();
                        self.status_banner = Some(b)
                    }
                }
                Err(e) => {
                    self.toast_queue = Some(format!("排行榜上传未完成：{e}"));
                    if self.board == board {
                        self.banner(false, e)
                    }
                }
            },
            Action::Rename(name) => {
                self.saving = false;
                let result = response.and_then(|raw| {
                    let profile = parse_json(&raw)?;
                    let data = profile.get("data").ok_or("缺少昵称回执")?;
                    if profile.get("ok").and_then(Json::as_bool) != Some(true)
                        || data.get("display_name").and_then(Json::as_str) != Some(&name)
                    {
                        return Err("昵称保存失败".into());
                    }
                    Ok(data
                        .get("next_change_at")
                        .and_then(Json::as_str)
                        .unwrap_or("")
                        .to_owned())
                });
                match result {
                    Ok(next) => {
                        self.display_name = name;
                        self.next_change = next;
                        self.reload();
                        self.banner(true, "昵称已保存，各榜单同步更新");
                    }
                    Err(e) => self.banner(false, e),
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
const EDITION: &str = update::EDITION_ID;
#[cfg(not(target_os = "windows"))]
const EDITION: &str = "standard";
impl BoardKey {
    fn path(self) -> String {
        format!("/api/v1/app/leaderboards/{}", self.as_str())
    }
}

// Minimal zero-dependency JSON parser & serializer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(pairs) = self {
            pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }
    fn as_str(&self) -> Option<&str> {
        if let Json::Str(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }
    fn as_i64(&self) -> Option<i64> {
        if let Json::Num(n) = self {
            n.is_finite().then_some(*n as i64)
        } else {
            None
        }
    }
    fn as_bool(&self) -> Option<bool> {
        if let Json::Bool(b) = self {
            Some(*b)
        } else {
            None
        }
    }
    fn as_arr(&self) -> Option<&[Json]> {
        if let Json::Arr(a) = self {
            Some(a.as_slice())
        } else {
            None
        }
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            i: 0,
        }
    }
    fn skip_ws(&mut self) {
        while self.i < self.bytes.len() && self.bytes[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn parse_val(&mut self) -> Result<Json, String> {
        self.skip_ws();
        let Some(&b) = self.bytes.get(self.i) else {
            return Err("JSON 意外结束".to_owned());
        };
        match b {
            b'"' => self.parse_str().map(Json::Str),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' => self.expect(b"true").map(|_| Json::Bool(true)),
            b'f' => self.expect(b"false").map(|_| Json::Bool(false)),
            b'n' => self.expect(b"null").map(|_| Json::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err("JSON 语法无效".to_owned()),
        }
    }
    fn expect(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.bytes[self.i..].starts_with(lit) {
            self.i += lit.len();
            Ok(())
        } else {
            Err("JSON 字面量无效".to_owned())
        }
    }
    fn parse_hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.bytes.len() {
            return Err("JSON Unicode 转义不完整".to_owned());
        }
        let s = std::str::from_utf8(&self.bytes[self.i..self.i + 4])
            .map_err(|_| "JSON Unicode 转义无效".to_owned())?;
        let v = u16::from_str_radix(s, 16).map_err(|_| "JSON Unicode 转义无效".to_owned())?;
        self.i += 4;
        Ok(v)
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.i += 1; // opening '"'
        let mut out = String::new();
        while self.i < self.bytes.len() {
            let b = self.bytes[self.i];
            if b == b'"' {
                self.i += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.i += 1;
                let Some(&esc) = self.bytes.get(self.i) else {
                    return Err("JSON 转义不完整".to_owned());
                };
                self.i += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code)
                            && self.bytes.get(self.i) == Some(&b'\\')
                            && self.bytes.get(self.i + 1) == Some(&b'u')
                        {
                            self.i += 2;
                            let low = self.parse_hex4()?;
                            if (0xDC00..=0xDFFF).contains(&low) {
                                let cp = 0x10000
                                    + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                if let Some(ch) = char::from_u32(cp) {
                                    out.push(ch);
                                }
                            }
                        } else if let Some(ch) = char::from_u32(code as u32) {
                            out.push(ch);
                        }
                    }
                    _ => return Err("JSON 未知转义".to_owned()),
                }
            } else {
                let rest = std::str::from_utf8(&self.bytes[self.i..])
                    .map_err(|_| "JSON UTF-8 无效".to_owned())?;
                let ch = rest.chars().next().ok_or("JSON 意外结束")?;
                out.push(ch);
                self.i += ch.len_utf8();
            }
        }
        Err("JSON 字符串未闭合".to_owned())
    }
    fn parse_num(&mut self) -> Result<Json, String> {
        let start = self.i;
        if self.bytes.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        while self
            .bytes
            .get(self.i)
            .is_some_and(|b| matches!(b, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'))
        {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.i])
            .map_err(|_| "JSON 数字无效".to_owned())?;
        s.parse::<f64>()
            .map(Json::Num)
            .map_err(|_| "JSON 数字解析失败".to_owned())
    }
    fn parse_arr(&mut self) -> Result<Json, String> {
        self.i += 1;
        let mut out = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.i) == Some(&b']') {
            self.i += 1;
            return Ok(Json::Arr(out));
        }
        loop {
            out.push(self.parse_val()?);
            self.skip_ws();
            match self.bytes.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::Arr(out));
                }
                _ => return Err("JSON 数组语法错误".to_owned()),
            }
        }
    }
    fn parse_obj(&mut self) -> Result<Json, String> {
        self.i += 1;
        let mut out = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Ok(Json::Obj(out));
        }
        loop {
            self.skip_ws();
            if self.bytes.get(self.i) != Some(&b'"') {
                return Err("JSON 对象键必须是字符串".to_owned());
            }
            let key = self.parse_str()?;
            self.skip_ws();
            if self.bytes.get(self.i) != Some(&b':') {
                return Err("JSON 缺少冒号".to_owned());
            }
            self.i += 1;
            let val = self.parse_val()?;
            out.push((key, val));
            self.skip_ws();
            match self.bytes.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Obj(out));
                }
                _ => return Err("JSON 对象语法错误".to_owned()),
            }
        }
    }
}

fn parse_json(s: &str) -> Result<Json, String> {
    Parser::new(s).parse_val()
}

fn extract_error_msg(body: &str, status: u32) -> String {
    if let Ok(obj) = parse_json(body)
        && let Some(msg) = obj.get("message").and_then(Json::as_str)
        && !msg.trim().is_empty()
    {
        return msg.trim().to_owned();
    }
    format!("服务器返回 HTTP {status}")
}

fn parse_standings_json(body: &str) -> Result<(Vec<LeaderboardEntry>, u32), String> {
    let root = parse_json(body)?;
    if root.get("ok").and_then(Json::as_bool) != Some(true) {
        return Err(root
            .get("message")
            .and_then(Json::as_str)
            .unwrap_or("排行榜返回异常")
            .to_owned());
    }
    let data = root.get("data").ok_or("缺少 data 字段")?;
    let total = data.get("total").and_then(Json::as_i64).unwrap_or(0).max(0) as u32;
    let mut entries = Vec::new();
    if let Some(arr) = data.get("entries").and_then(Json::as_arr) {
        for (idx, item) in arr.iter().enumerate() {
            let meta = item.get("metadata");
            entries.push(LeaderboardEntry {
                rank: item
                    .get("rank")
                    .and_then(Json::as_i64)
                    .unwrap_or((idx + 1) as i64)
                    .max(1) as u32,
                display_name: item
                    .get("display_name")
                    .and_then(Json::as_str)
                    .map(sanitize_display_name)
                    .unwrap_or_else(|| DEFAULT_DISPLAY_NAME.to_owned()),
                score_value: item.get("score_value").and_then(Json::as_i64).unwrap_or(0),
                duration_ms: item.get("duration_ms").and_then(Json::as_i64),
                trust_tier: item
                    .get("trust_tier")
                    .and_then(Json::as_i64)
                    .unwrap_or(0)
                    .clamp(0, 255) as u8,
                is_pro_verified: item
                    .get("is_pro_verified")
                    .and_then(Json::as_bool)
                    .unwrap_or(false),
                grade: meta
                    .and_then(|m| m.get("grade"))
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned(),
                major: meta
                    .and_then(|m| m.get("major"))
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned(),
                integrity_pct: meta
                    .and_then(|m| m.get("integrity_pct"))
                    .and_then(Json::as_i64),
                fastest_lap_ms: ["lap1_ms", "lap2_ms", "lap3_ms"]
                    .iter()
                    .filter_map(|k| meta?.get(k)?.as_i64())
                    .filter(|&ms| ms > 0)
                    .min(),
                vehicle: meta
                    .and_then(|m| m.get("vehicle"))
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned(),
                edition: meta
                    .and_then(|m| m.get("edition"))
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned(),
            });
        }
    }
    Ok((entries, total))
}

fn parse_me_json(body: &str) -> Result<MyStanding, String> {
    let root = parse_json(body)?;
    if root.get("ok").and_then(Json::as_bool) != Some(true) {
        return Err("查询个人名次失败".to_owned());
    }
    let data = root.get("data").ok_or("缺少 data 字段")?;
    let rank = data
        .get("rank")
        .and_then(Json::as_i64)
        .map(|v| v.max(1) as u32);
    let total = data.get("total").and_then(Json::as_i64).unwrap_or(0).max(0) as u32;
    let is_public_listed = data
        .get("is_public_listed")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let score_value = data
        .get("my_entry")
        .and_then(|e| e.get("score_value"))
        .and_then(Json::as_i64);
    let trust_level = data
        .get("trust_level")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_owned();
    let name = data
        .get("display_name")
        .or_else(|| data.get("my_entry")?.get("display_name"))
        .and_then(Json::as_str)
        .map(sanitize_display_name);
    let next_change = data
        .get("next_change_at")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_owned();
    Ok(MyStanding {
        name,
        next_change,
        rank,
        total,
        is_public_listed,
        score_value,
        trust_level,
    })
}

fn parse_run_json(body: &str, board: BoardKey) -> Result<ActiveRun, String> {
    let root = parse_json(body)?;
    if root.get("ok").and_then(Json::as_bool) != Some(true) {
        return Err("签发开局回执失败".to_owned());
    }
    let data = root.get("data").ok_or("缺少 data 字段")?;
    let run_uid = data
        .get("run_uid")
        .and_then(Json::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("缺少 run_uid")?
        .to_owned();
    let partition = data
        .get("partition_key")
        .and_then(Json::as_str)
        .unwrap_or("default")
        .to_owned();
    Ok(ActiveRun {
        board,
        run_uid,
        partition,
    })
}

fn parse_submit_json(body: &str) -> Result<SubmitBanner, String> {
    let root = parse_json(body)?;
    if root.get("ok").and_then(Json::as_bool) != Some(true) {
        return Err(root
            .get("message")
            .and_then(Json::as_str)
            .unwrap_or("成绩提交失败")
            .to_owned());
    }
    let data = root.get("data").ok_or("缺少 data 字段")?;
    let decision = data
        .get("decision")
        .and_then(Json::as_str)
        .ok_or("缺少成绩回执")?;
    let rank = data
        .get("rank")
        .and_then(Json::as_i64)
        .map(|v| v.max(1) as u32);
    let total = data.get("total").and_then(Json::as_i64).unwrap_or(0).max(0) as u32;
    if !matches!(
        decision,
        "accepted" | "pending" | "ignored_not_better" | "updated" | "inserted"
    ) {
        return Err("成绩未通过服务器审核".into());
    }
    let message = match decision {
        "ignored_not_better" => match rank {
            Some(r) => format!("未破最佳纪录，当前第 {r} 名（共 {total} 人）"),
            None => "已保存成绩（未破个人最佳）".to_owned(),
        },
        "pending" => "成绩已进入人工复核队列".to_owned(),
        _ => match rank {
            Some(r) => format!("上榜成功！第 {r} 名（共 {total} 人）"),
            None => "成绩已同步至云端".to_owned(),
        },
    };
    Ok(SubmitBanner {
        ok: true,
        message,
        rank,
        total,
    })
}

// ---------------------------------------------------------------------------
// Win32 clipboard for nickname entry
#[cfg(target_os = "windows")]
fn read_clipboard_text() -> String {
    use std::ffi::c_void;
    const CF_UNICODETEXT: u32 = 13;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(hwnd: isize) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(h_mem: *mut c_void) -> *mut u16;
        fn GlobalUnlock(h_mem: *mut c_void) -> i32;
    }
    // SAFETY: Standard Win32 clipboard read; handle unlocked and clipboard closed before return.
    unsafe {
        if OpenClipboard(0) == 0 {
            return String::new();
        }
        let h_data = GetClipboardData(CF_UNICODETEXT);
        let mut out = String::new();
        if !h_data.is_null() {
            let ptr = GlobalLock(h_data);
            if !ptr.is_null() {
                let mut len = 0usize;
                while len < 2048 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                out = String::from_utf16_lossy(slice);
                GlobalUnlock(h_data);
            }
        }
        CloseClipboard();
        out
    }
}

// ---------------------------------------------------------------------------
// WinINet HTTPS transport (Windows only, zero external crates)
// ---------------------------------------------------------------------------

struct HttpResp {
    status: u32,
    body: String,
}

#[cfg(target_os = "windows")]
fn wininet_request(
    method: &str,
    path: &str,
    body_json: Option<&str>,
    extra_headers: &[(String, String)],
) -> Result<HttpResp, String> {
    use std::ffi::c_void;
    use std::ptr::null;

    if !validate_leaderboard_path(path)
        || (path != "/api/v1/app/leaderboards/device-session"
            && extra_headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("X-LB-Device-Key")))
    {
        return Err("安全拦截：仅允许访问公开排行榜接口".to_owned());
    }

    const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
    const INTERNET_SERVICE_HTTP: u32 = 3;
    const INTERNET_DEFAULT_HTTPS_PORT: u16 = 443;
    const INTERNET_FLAG_SECURE: u32 = 0x0080_0000;
    const INTERNET_FLAG_NO_AUTO_REDIRECT: u32 = 0x0020_0000;
    const INTERNET_FLAG_RELOAD: u32 = 0x8000_0000;
    const INTERNET_FLAG_NO_CACHE_WRITE: u32 = 0x0400_0000;
    const INTERNET_FLAG_NO_COOKIES: u32 = 0x0008_0000;
    const INTERNET_OPTION_CONNECT_TIMEOUT: u32 = 2;
    const INTERNET_OPTION_SEND_TIMEOUT: u32 = 5;
    const INTERNET_OPTION_RECEIVE_TIMEOUT: u32 = 6;
    const HTTP_QUERY_STATUS_CODE: u32 = 19;
    const HTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    const MAX_BYTES: usize = 256 * 1024;

    #[link(name = "wininet")]
    unsafe extern "system" {
        fn InternetOpenA(
            agent: *const u8,
            access_type: u32,
            proxy: *const u8,
            proxy_bypass: *const u8,
            flags: u32,
        ) -> *mut c_void;
        fn InternetSetOptionA(
            internet: *mut c_void,
            option: u32,
            buffer: *const c_void,
            buffer_length: u32,
        ) -> i32;
        fn InternetConnectA(
            internet: *mut c_void,
            server_name: *const u8,
            server_port: u16,
            user_name: *const u8,
            password: *const u8,
            service: u32,
            flags: u32,
            context: usize,
        ) -> *mut c_void;
        fn HttpOpenRequestA(
            connect: *mut c_void,
            verb: *const u8,
            object_name: *const u8,
            version: *const u8,
            referer: *const u8,
            accept_types: *const *const u8,
            flags: u32,
            context: usize,
        ) -> *mut c_void;
        fn HttpSendRequestA(
            request: *mut c_void,
            headers: *const u8,
            headers_length: u32,
            optional: *const c_void,
            optional_length: u32,
        ) -> i32;
        fn HttpQueryInfoA(
            request: *mut c_void,
            info_level: u32,
            buffer: *mut c_void,
            buffer_length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn InternetReadFile(
            file: *mut c_void,
            buffer: *mut u8,
            bytes_to_read: u32,
            bytes_read: *mut u32,
        ) -> i32;
        fn InternetCloseHandle(internet: *mut c_void) -> i32;
    }

    let local = local_board();
    if local && extra_headers.iter().any(|(k, _)| k != "X-LB-Guest-Token") {
        return Err("本地测试榜仅使用本机游客身份".into());
    }
    let host = if local {
        "127.0.0.1"
    } else {
        LB_BASE_URL
            .strip_prefix("https://")
            .unwrap_or("app.liunianai.cn")
    };
    let agent_c = format!("wuli-life-nanhu/{}\0", update::APP_VERSION_NAME);
    let host_c = format!("{host}\0");
    let verb_c = format!("{}\0", method.to_ascii_uppercase());
    let path_c = format!("{path}\0");

    let mut hdr_buf = format!(
        "Accept: application/json\r\nX-App-Package: {}\r\nX-App-Version-Code: {}\r\nX-App-Version-Name: {}\r\nX-App-Channel: {}\r\n",
        update::APP_PACKAGE,
        update::APP_VERSION_CODE,
        update::APP_VERSION_NAME,
        update::APP_CHANNEL
    );
    if body_json.is_some() {
        hdr_buf.push_str("Content-Type: application/json; charset=utf-8\r\n");
    }
    for (k, v) in extra_headers {
        if !k.contains('\r') && !k.contains('\n') && !v.contains('\r') && !v.contains('\n') {
            hdr_buf.push_str(&format!("{k}: {v}\r\n"));
        }
    }
    hdr_buf.push('\0');
    let timeout_ms: u32 = 15_000;

    // SAFETY: All strings are NUL-terminated valid buffers and all WinINet handles are closed before return.
    unsafe {
        let h_net = InternetOpenA(
            agent_c.as_ptr(),
            if local {
                1
            } else {
                INTERNET_OPEN_TYPE_PRECONFIG
            },
            null(),
            null(),
            0,
        );
        if h_net.is_null() {
            return Err("无法初始化网络连接".to_owned());
        }
        let _ = InternetSetOptionA(
            h_net,
            INTERNET_OPTION_CONNECT_TIMEOUT,
            &timeout_ms as *const u32 as *const c_void,
            4,
        );
        let _ = InternetSetOptionA(
            h_net,
            INTERNET_OPTION_SEND_TIMEOUT,
            &timeout_ms as *const u32 as *const c_void,
            4,
        );
        let _ = InternetSetOptionA(
            h_net,
            INTERNET_OPTION_RECEIVE_TIMEOUT,
            &timeout_ms as *const u32 as *const c_void,
            4,
        );
        let h_conn = InternetConnectA(
            h_net,
            host_c.as_ptr(),
            if local {
                19792
            } else {
                INTERNET_DEFAULT_HTTPS_PORT
            },
            null(),
            null(),
            INTERNET_SERVICE_HTTP,
            0,
            0,
        );
        if h_conn.is_null() {
            InternetCloseHandle(h_net);
            return Err("无法连接排行榜服务器".to_owned());
        }
        let h_req = HttpOpenRequestA(
            h_conn,
            verb_c.as_ptr(),
            path_c.as_ptr(),
            c"HTTP/1.1".as_ptr().cast::<u8>(),
            null(),
            null(),
            (if local { 0 } else { INTERNET_FLAG_SECURE })
                | INTERNET_FLAG_NO_AUTO_REDIRECT
                | INTERNET_FLAG_RELOAD
                | INTERNET_FLAG_NO_CACHE_WRITE
                | INTERNET_FLAG_NO_COOKIES,
            0,
        );
        if h_req.is_null() {
            InternetCloseHandle(h_conn);
            InternetCloseHandle(h_net);
            return Err("无法创建排行榜请求".to_owned());
        }
        let (opt_ptr, opt_len) = match body_json {
            Some(b) => (b.as_ptr() as *const c_void, b.len() as u32),
            None => (null(), 0),
        };
        let sent = HttpSendRequestA(
            h_req,
            hdr_buf.as_ptr(),
            (hdr_buf.len() - 1) as u32,
            opt_ptr,
            opt_len,
        );
        if sent == 0 {
            InternetCloseHandle(h_req);
            InternetCloseHandle(h_conn);
            InternetCloseHandle(h_net);
            return Err("排行榜请求发送失败（请检查网络）".to_owned());
        }
        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        let mut idx: u32 = 0;
        let _ = HttpQueryInfoA(
            h_req,
            HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
            &mut status as *mut u32 as *mut c_void,
            &mut slen,
            &mut idx,
        );
        let mut raw = Vec::new();
        let mut buf = [0u8; 4096];
        while raw.len() < MAX_BYTES {
            let mut read: u32 = 0;
            if InternetReadFile(h_req, buf.as_mut_ptr(), buf.len() as u32, &mut read) == 0
                || read == 0
            {
                break;
            }
            let take = (read as usize).min(MAX_BYTES - raw.len());
            raw.extend_from_slice(&buf[..take]);
        }
        InternetCloseHandle(h_req);
        InternetCloseHandle(h_conn);
        InternetCloseHandle(h_net);
        Ok(HttpResp {
            status,
            body: String::from_utf8_lossy(&raw).into_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(raw: &str) -> Result<HttpResp, String> {
        Ok(HttpResp {
            status: 200,
            body: raw.into(),
        })
    }

    #[test]
    fn signed_guest_credentials_expire_and_never_forward_the_device_key() {
        let raw = r#"{"ok":true,"data":{"guest_token":"lngt1.local.test","expires_in":3600}}"#;
        let session = GuestSession::parse(raw, 110.).unwrap();
        assert_eq!(session.renew_at, 3650.);
        let headers = session.headers();
        assert_eq!(headers[0].0, "X-LB-Guest-Token");
        assert!(headers[0].1 == "lngt1.local.test");
        assert!(GuestSession::parse(&raw.replace("3600", "0"), 0.).is_err());
        assert!(GuestSession::parse(&raw.replace("lngt1.", "raw."), 0.).is_err());
    }

    #[test]
    fn checks_name_length_hidden_characters_and_content() {
        for s in ["AB", "玩家01", "123456789012"] {
            assert!(validate_name(s).is_ok());
        }
        for s in [
            "a",
            "1234567890123",
            "a b",
            "a\u{200B}b",
            "a=b",
            "a\nb",
            "aDm1in",
            "fUcK",
        ] {
            assert!(validate_name(s).is_err());
        }
    }
    #[test]
    fn refresh_cannot_consume_a_run_or_reuse_old_list() {
        let mut c = LeaderboardClient {
            device: Some("a".repeat(64)),
            run_id: 3,
            run_pending: true,
            ..Default::default()
        };
        let board = BoardKey::InvasionScore;
        c.refresh();
        let old = c.view_id;
        c.toggle_board();
        c.finish(
            Action::List(old),
            ok(r#"{"ok":true,"data":{"entries":[],"total":46}}"#),
        );
        assert!(c.loading);
        assert_eq!(c.total, 0);
        c.finish(Action::Run(2, board), Err("offline".into()));
        assert!(c.run_pending);
        c.finish(
            Action::Run(3, board),
            ok(r#"{"ok":true,"data":{"run_uid":"r1"}}"#),
        );
        assert_eq!(c.active_run.unwrap().run_uid, "r1");
    }
    #[test]
    fn guest_waits_for_receipt_and_reports_real_rejection() {
        let mut c = LeaderboardClient {
            device: Some("a".repeat(64)),
            run_id: 1,
            run_pending: true,
            ..Default::default()
        };
        let key = BoardKey::CampusTrial;
        let me = c.device_auth().unwrap();
        c.toggle_board();
        assert_eq!(me, c.device_auth().unwrap());
        assert_eq!(me[0].0, "X-LB-Guest-Token");
        c.submit_trial(63.2, "bike");
        assert!(c.waiting.is_some());
        c.finish(
            Action::Run(1, key),
            ok(r#"{"ok":true,"data":{"run_uid":"r2"}}"#),
        );
        assert!(c.waiting.is_none() && c.active_run.is_none());
        assert!(parse_submit_json(r#"{"ok":true,"data":{"decision":"rejected"}}"#).is_err());
    }
    #[test]
    fn race_receipt_is_specific_to_the_final_grid_and_counts_penalty_once() {
        let mut c = LeaderboardClient {
            run_id: 3,
            run_pending: true,
            ..Default::default()
        };
        let board = BoardKey::RaceOuter;
        c.submit_race(board, [61000, 62000, 63000], 3000);
        let waiting = c.waiting.as_ref().unwrap();
        assert_eq!(waiting.score, 186000);
        assert_eq!(waiting.duration_ms, 183000);
        assert!(waiting.meta.contains("\"lap2_ms\":62000"));
        assert_eq!(format_score(board, 186007), "3:06.007");
        assert_eq!(format_score(board, 59999), "0:59.999");
        c.finish(Action::Run(2, BoardKey::RaceCentral), Err("stale".into()));
        assert!(c.waiting.is_some() && c.active_run.is_none());
        c.finish(Action::Run(3, board), Err("offline".into()));
        assert!(!c.status_banner.unwrap().ok);
        assert_eq!(c.board, board);
        for i in 0..crate::race::COURSES {
            let track = crate::race::track(i);
            assert!(crate::race::BOARDS[i].short_label().contains(track.name));
            assert_eq!(
                crate::race::BOARDS[i].next(),
                if i + 1 == crate::race::COURSES {
                    BoardKey::InvasionScore
                } else {
                    crate::race::BOARDS[i + 1]
                }
            );
        }
    }

    #[test]
    fn defense_uses_its_own_receipt_and_keeps_the_breakdown_until_registered() {
        let board = BoardKey::LibraryDefense;
        assert_eq!(BoardKey::CampusTrial.next(), board);
        assert_eq!(board.next(), BoardKey::LibraryRelaxed);
        assert_eq!(board.next().next(), BoardKey::RaceCentral);
        let mut current = board.next();
        for race_board in crate::race::BOARDS {
            current = current.next();
            assert_eq!(current, race_board);
        }
        assert_eq!(current.next(), BoardKey::InvasionScore);
        assert_eq!(board.path(), "/api/v1/app/leaderboards/library_defense");
        let mut c = LeaderboardClient {
            device: Some("c".repeat(64)),
            run_pending: true,
            run_id: 7,
            ..Default::default()
        };
        c.submit_defense(DefenseScore::default(), 10, false);
        assert!(c.waiting.is_none());
        let score = DefenseScore {
            cleared: 3,
            wave_kills: 5,
            flawless: 1,
        };
        c.submit_defense(score, 54000, false);
        assert_eq!(c.board, board);
        let pending = c.waiting.as_ref().unwrap();
        assert_eq!(
            (pending.board, pending.score, pending.duration_ms),
            (board, 30549, 54000)
        );
        let meta = parse_json(&pending.meta).unwrap();
        for (key, val) in [("cleared", 3), ("wave_kills", 5), ("flawless", 1)] {
            assert_eq!(meta.get(key).and_then(Json::as_i64), Some(val));
        }
        c.toggle_board();
        assert_eq!(c.board, BoardKey::LibraryRelaxed);
        c.toggle_board();
        c.finish(Action::Run(6, board), Err("old receipt".into()));
        assert!(c.waiting.is_some());
        c.finish(
            Action::Run(7, board),
            ok(r#"{"ok":true,"data":{"run_uid":"guard1"}}"#),
        );
        assert!(c.waiting.is_none() && c.active_run.is_none());
        assert_eq!(c.board, BoardKey::RaceCentral);
        assert_eq!(format_score(board, 30549), "30549 分");
        assert_eq!(DefenseScore::detail(30549), "3 波 · 再击败 5 · 完美 +49");
    }

    #[test]
    fn library_difficulty_keeps_rankings_and_stale_responses_separate() {
        let mut c = LeaderboardClient::default();
        let standard = BoardKey::library(false);
        let relaxed = BoardKey::library(true);
        assert_eq!(relaxed.path(), "/api/v1/app/leaderboards/library_relaxed");
        c.select_board(standard);
        let old = c.view_id;
        let rows = r#"{"ok":true,"data":{"entries":[{"display_name":"守卫","score_value":30549}],"total":1}}"#;
        c.finish(Action::List(old), ok(rows));
        assert_eq!(c.entries[0].detail(standard), "3 波 · 再击败 5 · 完美 +49");
        c.select_board(relaxed);
        c.finish(Action::List(old), ok(rows));
        assert!(c.loading && c.entries.is_empty() && c.total == 0);
        c.finish(Action::List(c.view_id), ok(rows));
        assert_eq!(c.entries[0].detail(relaxed), DefenseScore::detail(30549));
        assert_eq!(format_score(relaxed, 30549), "30549 分");
        c.select_board(relaxed);
        c.finish(Action::List(c.view_id), Err("offline".into()));
        assert!(c.entries.is_empty() && !c.error.is_empty());
    }

    #[test]
    fn relaxed_score_uses_mainline_protocol_and_cannot_spend_a_standard_receipt() {
        let mut c = LeaderboardClient {
            run_pending: true,
            run_id: 4,
            ..Default::default()
        };
        let score = DefenseScore {
            cleared: 3,
            wave_kills: 5,
            flawless: 1,
        };
        c.submit_defense(score, 54000, true);
        assert_eq!(c.board, BoardKey::LibraryRelaxed);
        let pending = c.waiting.as_ref().unwrap();
        assert_eq!(
            (pending.board, pending.score, pending.duration_ms),
            (c.board, 30549, 54000)
        );
        let meta = parse_json(&pending.meta).unwrap();
        for (key, val) in [("cleared", 3), ("wave_kills", 5), ("flawless", 1)] {
            assert_eq!(meta.get(key).and_then(Json::as_i64), Some(val));
        }
        assert_eq!(meta.get("edition").and_then(Json::as_str), Some(EDITION));
        c.finish(
            Action::Submit(3, BoardKey::LibraryDefense),
            Err("old run".into()),
        );
        assert!(c.take_toast().is_none() && c.waiting.is_some());
        c.finish(
            Action::Run(4, BoardKey::LibraryDefense),
            ok(r#"{"ok":true,"data":{"run_uid":"standard-only"}}"#),
        );
        assert!(c.waiting.is_none());
        c.submit_defense(score, 54000, true);
        assert_eq!(
            c.active_run.as_ref().unwrap().board,
            BoardKey::LibraryDefense
        );
    }

    #[test]
    fn only_save_a_confirmed_rename_and_keep_cooldown_across_boards() {
        let mut c = LeaderboardClient {
            device: Some("b".repeat(64)),
            draft: Some("Nanhu42".into()),
            ..Default::default()
        };
        c.edit_name();
        assert!(c.saving);
        assert_eq!(c.display_name, DEFAULT_DISPLAY_NAME);
        c.finish(Action::Rename("Nanhu42".into()), Err("offline".into()));
        assert_eq!(c.display_name, DEFAULT_DISPLAY_NAME);
        c.finish(Action::Rename("Nanhu42".into()),ok(r#"{"ok":true,"data":{"display_name":"Nanhu42","next_change_at":"2027-01-26 13:01:00"}}"#));
        c.toggle_board();
        c.edit_name();
        assert_eq!(c.display_name, "Nanhu42");
        assert!(c.draft.is_none() && !c.saving);
        assert!(!c.status_banner.unwrap().ok);
    }

    #[test]
    fn parses_standings_me_run_and_submit_payloads() {
        let standings = r#"{
            "ok": true,
            "data": {
                "total": 2,
                "entries": [
                    {
                        "rank": 1,
                        "display_name": "\u6b66\u7406\u9ad8\u624b",
                        "score_value": 8120,
                        "duration_ms": 65430,
                        "trust_tier": 30,
                        "is_pro_verified": true,
                        "metadata": {"grade":"SSS","major":"计算机科学与技术","integrity_pct":94,"edition":"pro"}
                    }
                ]
            }
        }"#;
        let (rows, total) = parse_standings_json(standings).expect("valid standings");
        assert_eq!(total, 2);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].display_name, "武理高手");
        assert_eq!(rows[0].score_value, 8120);
        assert!(rows[0].is_pro_verified);
        assert_eq!(rows[0].grade, "SSS");
        assert_eq!(rows[0].integrity_pct, Some(94));

        let me = r#"{"ok":true,"data":{"rank":1,"total":2,"is_public_listed":true,"trust_level":"license_dpop","my_entry":{"score_value":8120}}}"#;
        let m = parse_me_json(me).expect("valid me");
        assert_eq!(m.rank, Some(1));
        assert!(m.is_public_listed);
        assert_eq!(m.score_value, Some(8120));

        let run = r#"{"ok":true,"data":{"run_uid":"u-1","partition_key":"default"}}"#;
        let ar = parse_run_json(run, BoardKey::CampusTrial).expect("valid run");
        assert_eq!(ar.run_uid, "u-1");
        assert_eq!(ar.board, BoardKey::CampusTrial);

        let sub = r#"{"ok":true,"data":{"decision":"accepted","rank":1,"total":3}}"#;
        let sb = parse_submit_json(sub).expect("valid submit");
        assert!(sb.ok && sb.rank == Some(1) && sb.total == 3);
        assert!(sb.message.contains("第 1 名"));
    }

    #[test]
    fn formats_scores_sanitizes_names_and_guards_paths() {
        assert_eq!(format_score(BoardKey::InvasionScore, 7800), "7800 分");
        assert_eq!(format_score(BoardKey::CampusTrial, 65432), "65.43 秒");
        assert_eq!(sanitize_display_name("a"), "南湖学子");
        assert_eq!(sanitize_display_name("武理=学子\n测试"), "南湖学子");
        assert!(validate_leaderboard_path("/api/v1/app/leaderboards"));
        assert!(validate_leaderboard_path(
            "/api/v1/app/leaderboards/invasion_score?partition=default"
        ));
        assert!(!validate_leaderboard_path(
            "/api/v1/agent/apps/wuli-life-nanhu/leaderboards"
        ));
        assert!(!validate_leaderboard_path(
            "/api/v1/app/leaderboards/../agent"
        ));
    }
}
