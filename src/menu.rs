//! The title and pause menus share the same navigation, hit boxes and settings.
use super::*;
mod options;
mod paint;
use options::Options;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Title,
    About,
    Workshop(PlayMode),
    Pause,
    Modes(Option<usize>),
    Circuits,
    Notice(Option<usize>, PlayMode),
    Extraction,
    Majors,
    Update,
    Leaderboard,
    Settings,
    Guide,
    Return,
    Exit,
}
use Page::*;

// The final row is native-only. Drawing, hit testing and activation use
// the same order, including when returning from a nested workshop screen.
const TITLE_ROWS: [(Page, &str, usize); 6] = [
    (Modes(None), "开始漫游", 0),
    (Workshop(PlayMode::Sightseeing), "创意工坊", 7),
    (Leaderboard, "云端排行榜", 6),
    (Settings, "游戏设置", 2),
    (About, "关于项目", 10),
    (Exit, "退出游戏", 4),
];
const WORKSHOP_ROW: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mission {
    Defend,
    Extract,
}
impl Mission {
    const ALL: [Self; 2] = [Self::Defend, Self::Extract];

    fn tab(self) -> Rect {
        let x = if self == Self::Defend { 0. } else { 247. };
        Rect::new(x, 172., 239., 52.)
    }
}

fn pace_button(relaxed: bool) -> Rect {
    Rect::new(if relaxed { 247. } else { 24. }, 235., 214., 46.)
}

const HISTORY_BUTTON: Rect = Rect::new(404., 178., 256., 44.);

fn guard_actions() -> [Rect; 2] {
    [
        Rect::new(24., 362., 267., 54.),
        Rect::new(303., 362., 159., 54.),
    ]
}

fn drop_rect(i: usize) -> Rect {
    Rect::new(24. + i as f32 * 148., 460., 140., 56.)
}

impl Page {
    fn count(self) -> usize {
        match self {
            Title => TITLE_ROWS.len() - usize::from(cfg!(target_arch = "wasm32")),
            About => 3,
            Workshop(_) => 0, // The shared workshop picker handles its own focus and hits.
            Pause => 3,
            Leaderboard => 5,
            Settings => 13,
            Guide => 1,
            Modes(None) => 6,
            Circuits => 2 * race::COURSES + 1,
            Modes(Some(_)) => 3,
            Majors => 11,
            Update => 3,
            Notice(..) | Return | Exit => 2,
            Extraction => 3,
        }
    }
    fn width(self) -> f32 {
        match self {
            About => 920.,
            Leaderboard => 660.,
            Modes(_) | Circuits | Notice(..) | Guide => 600.,
            Majors => 504.,
            Update if cfg!(target_arch = "wasm32") => 1100.,
            Update | Extraction => 486.,
            _ => 480.,
        }
    }
    fn row(self, i: usize) -> Rect {
        match self {
            Title => Rect::new(0., 286. + i as f32 * 52., 286., 46.),
            About => match i {
                0 => Rect::new(20., 395., 234., 46.),
                1 => Rect::new(172., 555., 748., 52.),
                _ => Rect::new(0., 555., 154., 52.),
            },
            Pause => Rect::new(0., 304. + i as f32 * 58., 286., 53.),
            Leaderboard => match i {
                0 => Rect::new(0., 178., 250., 44.),
                1 => Rect::new(264., 178., 130., 44.),
                2 => Rect::new(0., 578., 200., 46.),
                3 => Rect::new(214., 578., 230., 46.),
                _ => Rect::new(458., 578., 202., 46.),
            },
            Modes(None) if i + 1 < self.count() => {
                let pitch = 344. / (self.count() - 1) as f32;
                Rect::new(0., 196. + i as f32 * pitch, self.width(), pitch - 5.)
            }
            Circuits if i + 1 < self.count() => {
                let n = race::TRACKS.len();
                let column = i / n;
                Rect::new(
                    [0., 305., 239., 544.][column],
                    194. + (i % n) as f32 * 98.,
                    [234., 234., 56., 56.][column],
                    89.,
                )
            }
            Extraction => Rect::new([0., 174., 366.][i], 548., [158., 175., 116.][i], 56.),
            Modes(_) if i + 1 < self.count() => {
                Rect::new(0., 196. + i as f32 * 118., self.width(), 109.)
            }
            Notice(..) => Rect::new(i as f32 * 308., 556., 292., 56.),
            Majors if i == 0 => Rect::new(0., 184., 504., 46.),
            Majors if i <= 8 => {
                let idx = i - 1;
                Rect::new(
                    (idx % 2) as f32 * 256.,
                    238. + (idx / 2) as f32 * 50.,
                    248.,
                    44.,
                )
            }
            Majors if i == 9 => Rect::new(0., 578., 244., 48.),
            Majors => Rect::new(260., 578., 244., 48.),
            Update if i == 0 => Rect::new(0., 522., 234., 48.),
            Update if i == 1 => Rect::new(252., 522., 234., 48.),
            Update => Rect::new(0., 582., 234., 48.),
            Settings if i < 8 => Rect::new(0., 165. + i as f32 * 46., 480., 44.),
            Settings if i < 10 => Rect::new((i - 8) as f32 * 244., 532., 236., 44.),
            Settings => Rect::new((i - 10) as f32 * 164., 577., 152., 48.),
            Return | Exit => Rect::new(i as f32 * 224., 411., 212., 54.),
            _ => Rect::new(0., 577., 218., 48.),
        }
    }
    fn at(self, p: Vec2) -> Option<usize> {
        (0..self.count()).find(|&i| self.row(i).contains(p))
    }
    fn mission_choice(self, q: bool, e: bool, click: Option<Vec2>) -> Option<Mission> {
        if self != Extraction {
            return None;
        }
        if let Some(p) = click {
            return Mission::ALL.into_iter().find(|m| m.tab().contains(p));
        }
        match (q, e) {
            (true, false) => Some(Mission::Defend),
            (false, true) => Some(Mission::Extract),
            _ => None,
        }
    }
    fn drop_choice(
        self,
        current: usize,
        left: bool,
        right: bool,
        click: Option<Vec2>,
    ) -> Option<usize> {
        if self != Extraction {
            return None;
        }
        let count = invasion::DROP_NAMES.len();
        if let Some(p) = click {
            return (0..count).find(|&i| drop_rect(i).contains(p));
        }
        match (left, right) {
            (true, false) => Some((current + count - 1) % count),
            (false, true) => Some((current + 1) % count),
            _ => None,
        }
    }
}

// The editor holds the requested start, while the underlying page keeps its
// cursor, mission, route and drop selection. Nothing is issued or timed yet.
#[derive(Clone, Copy)]
enum Launch {
    Roam(PlayMode, Option<usize>),
    Activity(PlayMode),
    Circuit(usize),
    Invasion(usize),
    Library(Mission, usize),
}
enum FitAction {
    Editing,
    Back,
    Enter(Launch),
}

pub(crate) enum Action {
    Stay,
    Play,
    PlayInvasion,
    Quit,
}
pub(crate) struct Menu {
    page: Page,
    from: Page,
    previous: usize,
    selected: usize,
    major_group: usize,
    major_slot: usize,
    mission: Mission,
    relaxed: bool,
    guard_history: bool,
    drop_index: usize,
    replace_until: f64,
    depot: Option<paint::Depot>,
    fitting: Option<Box<paint::Fitting>>,
    cursor: Vec2,
    slider: Option<usize>,
    glow: f32,
    art: Texture2D,
    title: Font,
    #[cfg(local_marks)]
    signature: Texture2D,
    defaults: Options,
    saved: SaveState<Options>,
    updater: update::Updater,
    notice_idx: usize,
}

impl Menu {
    // Web uses the free space alongside the version panel for readable,
    // scrollable announcements. Keep drawing and pointer targets identical.
    fn web_reader(&self) -> bool {
        cfg!(target_arch = "wasm32")
            && self.page == Update
            && !self.updater.announcements().is_empty()
    }

    fn menu_row(&self, i: usize) -> Rect {
        if self.web_reader() {
            return Rect::new(0., 364. + i as f32 * 88., 486., 76.);
        }
        self.page.row(i)
    }

    // The last three Settings rows are buttons (guide, defaults, back).
    fn on_setting_value(&self) -> bool {
        self.page == Settings && self.selected < 10
    }

    pub(crate) fn new() -> Self {
        let title = load_ttf_font_from_bytes(include_bytes!("../assets/title.ttf")).unwrap();
        Self {
            page: Title,
            from: Title,
            previous: 0,
            selected: 0,
            major_group: 0,
            major_slot: 0,
            mission: Mission::Defend,
            relaxed: false,
            guard_history: false,
            drop_index: 0,
            replace_until: 0.,
            depot: None,
            fitting: None,
            cursor: mouse_position().into(),
            slider: None,
            glow: 1.,
            art: Texture2D::from_file_with_format(
                include_bytes!("../assets/nanhu.png"),
                Some(ImageFormat::Png),
            ),
            title,
            #[cfg(local_marks)]
            signature: Texture2D::from_file_with_format(
                include_bytes!("../assets/whut-signature.png"),
                Some(ImageFormat::Png),
            ),
            defaults: Options::default(),
            saved: SaveState::default(),
            updater: update::Updater::default(),
            notice_idx: 0,
        }
    }
    pub(crate) fn start_update_check(&mut self) {
        self.updater.check();
    }

    fn change(&mut self, page: Page, row: usize) {
        self.depot = None;
        self.fitting = None;
        self.page = page;
        self.guard_history = false;
        self.replace_until = 0.;
        self.selected = row;
        self.slider = None;
        self.glow = 0.;
        self.cursor = mouse_position().into();
    }
    pub(crate) fn pause(&mut self) {
        self.change(Pause, 0);
    }
    pub(crate) fn open_armory(&mut self) {
        self.depot = Some(paint::Depot::new(self.mission == Mission::Defend));
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn showing_guns(&self) -> bool {
        self.depot.as_ref().is_some_and(paint::Depot::showing_guns)
    }
    pub(crate) fn open_extraction(&mut self) {
        #[cfg(target_arch = "wasm32")]
        invasion::web_pack::FIELD.prefetch();
        self.from = Modes(None);
        self.previous = 3;
        self.change(Extraction, 0);
    }
    pub(crate) fn open_majors(&mut self, current_major: usize) {
        let total = invasion::majors::MAJORS.len();
        let id = current_major % total;
        self.major_group = id / invasion::majors::PER_GROUP;
        self.major_slot = id % invasion::majors::PER_GROUP;
        self.from = Pause;
        self.previous = 0;
        self.change(Majors, 1 + self.major_slot);
    }
    fn open(&mut self, page: Page) {
        self.from = self.page;
        self.previous = self.selected;
        self.change(page, 0);
    }
    fn back(&mut self) {
        match self.page {
            // The guide is nested. Keep the original title/pause caller for Settings.
            Guide => self.change(Settings, 10),
            Modes(None) => self.change(Title, 0),
            Modes(Some(_)) => self.change(self.from, 0),
            Workshop(_) => self.change(Title, WORKSHOP_ROW),
            Extraction => self.change(Modes(None), 3),
            Circuits => self.change(Modes(None), 4),
            Notice(route, mode) => self.change(
                Modes(route),
                match mode {
                    PlayMode::Sightseeing => 0,
                    PlayMode::Daily => 1,
                    PlayMode::Invasion => 2,
                    PlayMode::Race => 4,
                },
            ),
            Majors if self.from == Pause => self.change(Pause, 0),
            Majors => self.change(Notice(None, PlayMode::Invasion), 0),
            _ => self.change(self.from, self.previous),
        }
    }

    fn dress_before_start(&mut self, g: &mut Game, launch: Launch) -> Action {
        g.lb.ensure_profile();
        self.fitting = Some(Box::new(paint::Fitting::new(g.look, launch)));
        Action::Stay
    }

    fn enter(&mut self, launch: Launch, g: &mut Game, scene: &Scene, hide: &mut bool) -> Action {
        let action = match launch {
            Launch::Roam(mode, route) => {
                g.mode = mode;
                if let Some(i) = route {
                    g.start_campus_route(&scene.walls, i);
                }
                Action::Play
            }
            Launch::Circuit(track) => {
                g.start_circuit(track);
                Action::Play
            }
            Launch::Activity(mode) => {
                g.mode = mode;
                g.start_workshop();
                Action::Play
            }
            Launch::Invasion(id) => {
                g.start_invasion(id);
                Action::PlayInvasion
            }
            Launch::Library(mission, drop) => {
                match mission {
                    Mission::Defend => g.start_guard(drop, self.relaxed),
                    Mission::Extract => g.deploy(drop),
                }
                Action::PlayInvasion
            }
        };
        *hide = false;
        action
    }

    pub(crate) fn update(
        &mut self,
        g: &mut Game,
        controls: &mut controls::Controls,
        music: &mut music::Music,
        scene: &Scene,
        hide: &mut bool,
    ) -> Action {
        use KeyCode::{
            Backspace, Down, Enter, Escape, Left, LeftShift, Right, RightShift, S, Space, Tab, Up,
            W,
        };
        if !controls::focused() {
            self.slider = None;
            return Action::Stay;
        }
        self.updater.poll();
        let notice_len = self.updater.announcements().len();
        if notice_len == 0 {
            self.notice_idx = 0;
        } else if self.notice_idx >= notice_len {
            self.notice_idx = notice_len - 1;
        }
        if self.page == Title && self.updater.take_auto_prompt() {
            self.open(Update);
            return Action::Stay;
        }
        let esc = is_key_pressed(Escape);
        if self.page == Leaderboard || self.fitting.is_some() {
            #[cfg(target_arch = "wasm32")]
            if g.lb.web_editor_active() {
                return Action::Stay;
            }
            if g.lb.draft.is_some() {
                let click = is_mouse_button_pressed(MouseButton::Left);
                let pos = mouse_position().into();
                let (confirm, cancel, reopen) = if self.fitting.is_some() {
                    let (ok, cancel) = paint::Fitting::name_hit(pos);
                    (ok, cancel, false)
                } else {
                    let hit = self.page.at(paint::Layout::new(self.page).local(pos));
                    (hit == Some(2), hit == Some(4), hit == Some(3))
                };
                #[cfg(not(target_arch = "wasm32"))]
                let _ = reopen;
                #[cfg(target_os = "windows")]
                let composing = controls::windows_keys::composition_active();
                #[cfg(not(target_os = "windows"))]
                let composing = false;
                if (esc && !composing) || (click && cancel) {
                    g.lb.cancel_edit();
                } else {
                    g.lb.accept_name_input(composing);
                    if (!composing && crate::controls::command_pressed(Enter)) || (click && confirm)
                    {
                        g.lb.edit_name();
                    }
                    #[cfg(target_arch = "wasm32")]
                    if click && reopen {
                        g.lb.cancel_edit();
                        g.lb.edit_name();
                    }
                }
                return Action::Stay;
            }
            if let Some(fitting) = &mut self.fitting {
                let result = fitting.update(g);
                if matches!(result, FitAction::Editing) {
                    return Action::Stay;
                }
                self.fitting = None;
                self.cursor = mouse_position().into();
                return match result {
                    FitAction::Enter(launch) => self.enter(launch, g, scene, hide),
                    _ => Action::Stay,
                };
            }
        }
        // Modal input takes precedence over workshop back and armory B.
        if matches!(self.page, Workshop(_))
            && (esc || is_key_pressed(Backspace))
            && g.journal.workshop.back_in_picker()
        {
            return Action::Stay;
        }
        if let Some(depot) = &mut self.depot {
            if depot.update(g) {
                self.change(Extraction, 0);
            }
            return Action::Stay;
        }
        if self.page == Extraction && is_key_pressed(KeyCode::B) {
            self.open_armory();
            return Action::Stay;
        }
        if esc || is_key_pressed(Backspace) {
            match self.page {
                Pause if esc => return Action::Play,
                Title | Pause => {}
                _ => self.back(),
            }
            return Action::Stay;
        }
        if let Workshop(mode) = self.page {
            use workshop::PickerAction;
            match g.workshop_menu_input() {
                PickerAction::Back => self.back(),
                PickerAction::Switch => {
                    let next = if mode == PlayMode::Sightseeing {
                        PlayMode::Daily
                    } else {
                        PlayMode::Sightseeing
                    };
                    self.change(Workshop(next), 0);
                }
                PickerAction::Challenge(i) => {
                    self.open(Modes(Some(i)));
                    self.selected = usize::from(mode == PlayMode::Daily);
                }
                PickerAction::Start => {
                    return self.dress_before_start(g, Launch::Activity(mode));
                }
                PickerAction::Stay => {}
            }
            return Action::Stay;
        }
        if self.page == Title && controls::command_pressed(KeyCode::Key7) {
            self.selected = WORKSHOP_ROW;
            self.open(TITLE_ROWS[WORKSHOP_ROW].0);
            return Action::Stay;
        }
        if matches!(self.page, Title | Pause) && is_key_pressed(KeyCode::U) {
            self.open(Update);
            return Action::Stay;
        }
        if matches!(self.page, Title | Pause) && is_key_pressed(KeyCode::B) {
            g.lb.refresh();
            self.open(Leaderboard);
            return Action::Stay;
        }
        let mouse: Vec2 = mouse_position().into();
        let layout = paint::Layout::new(self.page);
        let pos = layout.local(mouse);
        let click = is_mouse_button_pressed(MouseButton::Left);
        if self.page == Title && click && paint::update_badge_rect(&layout).contains(pos) {
            self.open(Update);
            return Action::Stay;
        }
        if self.page == Title
            && click
            && self.updater.primary_announcement().is_some()
            && paint::notice_capsule_rect(&layout).is_some_and(|r| r.contains(pos))
        {
            self.notice_idx = 0;
            self.open(Update);
            return Action::Stay;
        }
        #[cfg(target_arch = "wasm32")]
        if self.page == Update && notice_len > 1 {
            let step = update::wasm::nanhu_notice_step();
            if step != 0 {
                self.notice_idx =
                    (self.notice_idx as i32 + step).rem_euclid(notice_len as i32) as usize;
                return Action::Stay;
            }
        }
        if self.page == Extraction && self.mission == Mission::Defend {
            for (key, relaxed) in [(KeyCode::Key1, false), (KeyCode::Key2, true)] {
                if controls::command_pressed(key) || click && pace_button(relaxed).contains(pos) {
                    self.relaxed = relaxed;
                    self.replace_until = 0.;
                    return Action::Stay;
                }
            }
            let [resume, scores] = guard_actions();
            if is_key_pressed(KeyCode::L) || click && scores.contains(pos) {
                g.lb.select_board(leaderboard::BoardKey::library(self.relaxed));
                self.open(Leaderboard);
                return Action::Stay;
            }
            if g.guard.wave.is_some()
                && (is_key_pressed(KeyCode::C) || click && resume.contains(pos))
            {
                if g.continue_guard() {
                    self.relaxed = g.guard.relaxed;
                    *hide = false;
                    return Action::PlayInvasion;
                }
                return Action::Stay;
            }
        }
        let hit = (0..self.page.count()).find(|&i| self.menu_row(i).contains(pos));
        let old = self.selected;
        if self.slider.is_none() && (click || mouse.distance_squared(self.cursor) > 1.) {
            self.cursor = mouse;
            if let Some(i) = hit {
                self.selected = i;
            }
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.slider = None;
        }
        if self.page == Settings
            && click
            && let Some(i @ (0 | 4)) = hit
            && (168. ..=345.).contains(&pos.x)
        {
            self.slider = Some(i);
        }
        let enter = crate::controls::command_pressed(Enter);
        if let Some(i) = self.slider {
            self.adjust(
                i,
                0,
                Some(((pos.x - 175.) / 160.).clamp(0., 1.)),
                g,
                controls,
                music,
            );
            // End a drag before the frame's settings sync reads the final value.
            if enter {
                self.back();
            }
            return Action::Stay;
        }
        let tab = is_key_pressed(Tab);
        let reverse = is_key_down(LeftShift) || is_key_down(RightShift);
        let left = is_key_pressed(Left) || is_key_pressed(KeyCode::A);
        let right = is_key_pressed(Right) || is_key_pressed(KeyCode::D);
        if let Some(mission) = self.page.mission_choice(
            is_key_pressed(KeyCode::Q),
            is_key_pressed(KeyCode::E),
            click.then_some(pos),
        ) {
            self.replace_until = 0.;
            self.mission = mission;
            self.selected = 0;
            self.glow = 0.;
            return Action::Stay;
        }
        if let Some(i) = self
            .page
            .drop_choice(self.drop_index, left, right, click.then_some(pos))
        {
            self.replace_until = 0.;
            self.drop_index = i;
            self.selected = 0;
            self.glow = 0.;
            return Action::Stay;
        }
        let groups = invasion::majors::GROUPS.len();
        if self.page == Majors {
            if is_key_pressed(KeyCode::Q) {
                self.major_group = (self.major_group + groups - 1) % groups;
                self.glow = 0.;
            } else if is_key_pressed(KeyCode::E) {
                self.major_group = (self.major_group + 1) % groups;
                self.glow = 0.;
            }
            if is_key_pressed(Up) || is_key_pressed(W) {
                self.selected = match self.selected {
                    0 => 9,
                    1 | 2 => 0,
                    3..=8 => self.selected - 2,
                    _ => 7 + (self.selected - 9),
                };
            } else if is_key_pressed(Down) || is_key_pressed(S) {
                self.selected = match self.selected {
                    0 => 1 + (self.major_slot % 2),
                    1..=6 => self.selected + 2,
                    7 | 8 => 9 + (self.selected - 7),
                    _ => 0,
                };
            } else if tab {
                self.selected = if reverse {
                    (self.selected + self.page.count() - 1) % self.page.count()
                } else {
                    (self.selected + 1) % self.page.count()
                };
            } else if left {
                match self.selected {
                    0 => self.major_group = (self.major_group + groups - 1) % groups,
                    i @ 1..=8 if (i - 1) % 2 == 1 => self.selected -= 1,
                    1..=8 => {
                        self.major_group = (self.major_group + groups - 1) % groups;
                        self.selected += 1;
                    }
                    10 => self.selected = 9,
                    _ => self.selected = 10,
                }
            } else if right {
                match self.selected {
                    0 => self.major_group = (self.major_group + 1) % groups,
                    i @ 1..=8 if (i - 1) % 2 == 0 => self.selected += 1,
                    1..=8 => {
                        self.major_group = (self.major_group + 1) % groups;
                        self.selected -= 1;
                    }
                    9 => self.selected = 10,
                    _ => self.selected = 9,
                }
            }
            if (1..=8).contains(&self.selected) {
                self.major_slot = self.selected - 1;
            }
            if self.selected != old {
                self.glow = 0.;
            }
            self.glow = (self.glow + get_frame_time() * 6.).min(1.);
            let confirm = enter || is_key_pressed(Space) || click && hit.is_some();
            if !confirm {
                return Action::Stay;
            }
            match self.selected {
                0 => {
                    let step = if click && pos.x < 252. { groups - 1 } else { 1 };
                    self.major_group = (self.major_group + step) % groups;
                    self.glow = 0.;
                }
                1..=9 => {
                    let id = self.major_group * invasion::majors::PER_GROUP + self.major_slot;
                    return self.dress_before_start(g, Launch::Invasion(id));
                }
                _ => self.back(),
            }
            return Action::Stay;
        }
        if self.page == Update && notice_len > 1 {
            if left {
                self.notice_idx = (self.notice_idx + notice_len - 1) % notice_len;
            } else if right {
                self.notice_idx = (self.notice_idx + 1) % notice_len;
            }
        }
        if self.page == Leaderboard {
            if g.lb.board.is_library()
                && (is_key_pressed(KeyCode::L) || click && HISTORY_BUTTON.contains(pos))
            {
                self.guard_history = !self.guard_history;
                if !self.guard_history {
                    g.lb.refresh();
                }
                return Action::Stay;
            }
            if is_key_pressed(Left) || (tab && reverse) {
                self.selected = (self.selected + self.page.count() - 1) % self.page.count();
            } else if is_key_pressed(Right) || tab {
                self.selected = (self.selected + 1) % self.page.count();
            } else if is_key_pressed(Up)
                || is_key_pressed(Down)
                || is_key_pressed(W)
                || is_key_pressed(S)
            {
                self.selected = match self.selected {
                    0 => 2,
                    1 => 3,
                    2 => 0,
                    _ => 1,
                };
            }
            if self.selected != old {
                self.glow = 0.;
            }
            self.glow = (self.glow + get_frame_time() * 6.).min(1.);
            let confirm = enter || (click && hit.is_some());
            if !confirm {
                return Action::Stay;
            }
            self.guard_history = false;
            match self.selected {
                0 => g.lb.toggle_board(),
                1 => g.lb.refresh(),
                2 => g.lb.edit_name(),
                3 => g.lb.explain_identity(),
                _ => self.back(),
            }
            return Action::Stay;
        }
        if self.page == Circuits
            && is_key_pressed(KeyCode::B)
            && self.selected + 1 < self.page.count()
        {
            self.selected %= race::COURSES;
            g.lb.select_board(race::BOARDS[self.selected]);
            self.open(Leaderboard);
            return Action::Stay;
        }
        if self.page == Circuits
            && let Some(i) = race::SELECT_KEYS
                .into_iter()
                .position(controls::command_pressed)
        {
            self.selected = i;
            return self.dress_before_start(g, Launch::Circuit(i));
        }
        let pair = matches!(self.page, Return | Exit | Notice(..) | About | Circuits)
            || (self.page == Update && notice_len <= 1);
        if self.page == Circuits && (left || right) && self.selected + 1 < self.page.count() {
            let n = race::TRACKS.len();
            // Each of the two course columns has its own adjacent trophy.
            let columns = [0, 2, 1, 3];
            let column = columns[self.selected / n];
            self.selected =
                columns[(column + if right { 1 } else { 3 }) % 4] * n + self.selected % n;
        } else if is_key_pressed(Up) || is_key_pressed(W) || tab && reverse || pair && left {
            self.selected = (self.selected + self.page.count() - 1) % self.page.count();
        } else if is_key_pressed(Down) || is_key_pressed(S) || tab || pair && right {
            self.selected = (self.selected + 1) % self.page.count();
        }
        if self.selected != old {
            self.glow = 0.;
        }
        self.glow = (self.glow + get_frame_time() * 6.).min(1.);
        let activate = is_key_pressed(Space) || click && hit.is_some();
        if self.on_setting_value() {
            // Edits apply immediately. Enter confirms the current value, even
            // when the last arrow press arrived in the same frame.
            if left || right || activate {
                if self.selected >= 8 {
                    g.select_sky(self.selected == 9, left);
                } else {
                    let delta = if left || (click && pos.x < 350.) {
                        -1
                    } else {
                        1
                    };
                    self.adjust(self.selected, delta, None, g, controls, music);
                }
            }
            if enter {
                self.back();
            }
            return Action::Stay;
        }
        if !(enter || activate) {
            return Action::Stay;
        }
        match (self.page, self.selected) {
            (Pause, 0) => return Action::Play,
            (Title, i) => {
                let page = TITLE_ROWS[i].0;
                if page == Leaderboard {
                    g.lb.refresh();
                }
                self.open(page);
            }
            (Pause, 1) => self.open(Settings),
            (About, 0) => update::AboutLink::Profile.open(),
            (About, 1) => update::AboutLink::Repository.open(),
            (Pause, 2) => self.open(Return),
            (Modes(None), 2) => {
                #[cfg(target_arch = "wasm32")]
                invasion::web_pack::RAID.prefetch();
                self.change(Notice(None, PlayMode::Invasion), 0);
            }
            (Modes(None), 3) => {
                #[cfg(target_arch = "wasm32")]
                invasion::web_pack::RAID.prefetch();
                // Fresh entries start on defense. Returning from a round
                // or the armory keeps both the selected mission and drop.
                self.mission = Mission::Defend;
                self.open_extraction();
            }
            (Modes(None), 4) => {
                self.change(Circuits, g.journal.workshop.track.min(race::COURSES - 1))
            }
            (Circuits, i) if (race::COURSES..2 * race::COURSES).contains(&i) => {
                self.selected = i - race::COURSES;
                g.lb.select_board(race::BOARDS[self.selected]);
                self.open(Leaderboard);
            }
            (Circuits, i) if i < race::COURSES => {
                return self.dress_before_start(g, Launch::Circuit(i));
            }
            (Extraction, 0) => {
                if g.guard.wallet_pending() {
                    return Action::Stay;
                }
                if self.mission == Mission::Defend
                    && g.guard.wave.is_some()
                    && self.replace_until <= get_time()
                {
                    self.replace_until = get_time() + 4.;
                    return Action::Stay;
                }
                self.replace_until = 0.;
                return self.dress_before_start(g, Launch::Library(self.mission, self.drop_index));
            }
            (Extraction, 1) => self.open_armory(),
            (Modes(route), i @ 0..=1) => {
                let mode = if i == 0 {
                    PlayMode::Sightseeing
                } else {
                    PlayMode::Daily
                };
                self.change(Notice(route, mode), 0);
            }
            (Notice(route, mode), 0) => {
                if mode == PlayMode::Invasion {
                    self.change(Majors, 1 + self.major_slot);
                    return Action::Stay;
                }
                return self.dress_before_start(g, Launch::Roam(mode, route));
            }
            (Settings, 10) => self.change(Guide, 0),
            (Settings, 11) => self.adjust(8, 0, None, g, controls, music),
            (Update, 0) => match (self.updater.state(), self.updater.download_state()) {
                (_, update::DownloadState::ReadyToInstall { .. }) => {
                    if self.updater.install_and_restart() {
                        return Action::Quit;
                    }
                }
                (
                    _,
                    update::DownloadState::Downloading { .. } | update::DownloadState::Verifying,
                ) => {
                    self.updater.cancel_download();
                }
                (update::UpdateState::Available(_), _) => self.updater.start_download(),
                _ => self.updater.check(),
            },
            (Update, 1) => match self.updater.download_state() {
                update::DownloadState::ReadyToInstall { .. } => self.updater.open_download_folder(),
                update::DownloadState::Idle
                    if self
                        .updater
                        .announcements()
                        .get(self.notice_idx)
                        .is_some_and(|a| a.action_url.is_some()) =>
                {
                    self.updater.open_announcement(self.notice_idx);
                }
                _ => self.updater.open_download(),
            },
            (Return, 1) => {
                g.mode = PlayMode::Daily;
                g.reset_round(false);
                g.advance_sky(0., true);
                *hide = false;
                self.change(Title, 0);
            }
            (Exit, 1) => return Action::Quit,
            _ => self.back(),
        }
        Action::Stay
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn preview(&mut self, index: usize, g: &mut Game) -> Option<&'static str> {
        let (page, file) = *[
            (Title, "title.png"),
            (Modes(None), "modes.png"),
            (Notice(None, PlayMode::Sightseeing), "sightseeing.png"),
            (Notice(None, PlayMode::Daily), "daily.png"),
            (Notice(None, PlayMode::Invasion), "invasion.png"),
            (Extraction, "extraction.png"),
            (Majors, "majors.png"),
            (Update, "update.png"),
            (Settings, "settings.png"),
            (Workshop(PlayMode::Sightseeing), "routes.png"),
            (Guide, "guide.png"),
            (Pause, "pause.png"),
            (Return, "return.png"),
            (Extraction, "extraction-loot.png"),
            (Extraction, "depot.png"),
            (Extraction, "shop.png"),
            (Extraction, "knives.png"),
            (Extraction, "gloves.png"),
            (Extraction, "skins.png"),
            (Extraction, "fitting.png"),
            (Extraction, "checkout.png"),
            (Extraction, "match.png"),
            (Extraction, "glove-detail.png"),
            (Extraction, "skin-detail.png"),
            (Extraction, "blade-fit.png"),
            (Extraction, "original.png"),
            (About, "about.png"),
            (Workshop(PlayMode::Sightseeing), "workshop.png"),
            (Notice(None, PlayMode::Daily), "character.png"),
            (Notice(None, PlayMode::Daily), "character-face.png"),
            (Notice(None, PlayMode::Daily), "character-back.png"),
            (Notice(None, PlayMode::Daily), "character-shoes.png"),
        ]
        .get(index)?;
        g.journal.workshop.campus = (file == "routes.png").then_some(0);
        self.change(page, 0);
        self.mission = if file == "extraction-loot.png" {
            Mission::Extract
        } else {
            Mission::Defend
        };
        const DEPOT_START: usize = 14;
        if index >= DEPOT_START && page == Extraction {
            self.depot = Some(paint::Depot::preview(index - DEPOT_START));
        }
        if file.starts_with("character") {
            self.fitting = Some(Box::new(paint::Fitting::preview(g.look, file)));
        }
        self.glow = 1.;
        Some(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn about_links_match_public_project_and_owner() {
        let repo = env!("CARGO_PKG_REPOSITORY");
        assert_eq!(update::AboutLink::Repository.url(), repo);
        assert_eq!(
            update::AboutLink::Profile.url(),
            repo.rsplit_once('/').unwrap().0
        );
        assert_eq!(Title.at(pt(115., 517.)), Some(4));
        assert_eq!(TITLE_ROWS[4].0, About);
        assert_eq!(About.at(pt(65., 415.)), Some(0));
        assert_eq!(About.at(pt(480., 580.)), Some(1));
        assert_eq!(About.at(pt(80., 580.)), Some(2));
    }

    #[test]
    fn title_has_one_workshop_entry_and_no_challenge_row() {
        assert_eq!(Title.at(pt(115., 361.)), Some(WORKSHOP_ROW));
        assert_eq!(TITLE_ROWS[WORKSHOP_ROW].0, Workshop(PlayMode::Sightseeing));
        assert_eq!(
            TITLE_ROWS
                .iter()
                .filter(|(p, _, _)| matches!(p, Workshop(_)))
                .count(),
            1
        );
        assert!(TITLE_ROWS.iter().all(|(_, name, _)| *name != "校园挑战"));
        assert_eq!(TITLE_ROWS[2].0, Leaderboard);
        assert_eq!(TITLE_ROWS[3].0, Settings);
        assert_eq!(
            TITLE_ROWS[Title.count() - 1].0,
            if cfg!(target_arch = "wasm32") {
                About
            } else {
                Exit
            }
        );
        assert_eq!(Title.at(pt(115., 621.)), None);
    }

    #[test]
    fn nested_menu_rows_fit_and_hit_after_resizing() {
        for page in [
            About,
            Extraction,
            Settings,
            Leaderboard,
            Modes(None),
            Circuits,
            Modes(Some(0)),
            Notice(None, PlayMode::Daily),
            Guide,
            Majors,
            Update,
            Return,
            Pause,
        ] {
            for (w, h) in [
                (320., 640.),
                (480., 660.),
                (568., 320.),
                (844., 390.),
                (1024., 768.),
                (1920., 1080.),
            ] {
                let l = paint::Layout::for_size(page, w, h);
                for i in 0..page.count() {
                    let r = page.row(i);
                    let edge = l.point(r.x + r.w, r.y + r.h);
                    assert!(edge.x < w && edge.y < h, "{page:?} row {i} at {w}x{h}");
                    assert_eq!(
                        page.at(l.local(l.point(r.center().x, r.center().y))),
                        Some(i)
                    );
                }
            }
        }
    }

    #[test]
    fn pace_buttons_are_separate_from_deploy_resume_and_drop_selection() {
        assert!(!pace_button(true).overlaps(&pace_button(false)));
        for relaxed in [false, true] {
            let area = pace_button(relaxed);
            for rect in guard_actions()
                .into_iter()
                .chain(Mission::ALL.map(Mission::tab))
                .chain((0..3).flat_map(|i| [drop_rect(i), Extraction.row(i)]))
            {
                assert!(!area.overlaps(&rect));
            }
        }
    }

    #[test]
    fn mission_tabs_do_not_select_a_drop_or_deploy() {
        for m in Mission::ALL {
            let tab = m.tab();
            let click = Some(tab.center());
            let q = m == Mission::Defend;
            assert_eq!(Extraction.mission_choice(q, !q, None), Some(m));
            assert_eq!(Extraction.mission_choice(false, false, click), Some(m));
            assert_eq!(Guide.mission_choice(q, !q, click), None);
            assert_eq!(Extraction.drop_choice(0, false, false, click), None);
            assert_eq!(Extraction.at(tab.center()), None);
            assert!(tab.h >= 44. && tab.y + tab.h < drop_rect(0).y);
        }
        assert!(!Mission::Defend.tab().overlaps(&Mission::Extract.tab()));
        assert_eq!(Extraction.mission_choice(true, true, None), None);
    }

    #[test]
    fn extraction_drops_wrap_and_do_not_trigger_start_or_guide() {
        let last = invasion::DROP_NAMES.len() - 1;
        assert_eq!(Extraction.drop_choice(0, true, false, None), Some(last));
        assert_eq!(Extraction.drop_choice(last, false, true, None), Some(0));
        for i in 0..=last {
            let r = drop_rect(i);
            let click = Some(r.center());
            assert_eq!(Extraction.drop_choice(0, false, false, click), Some(i));
            assert_eq!(Guide.drop_choice(0, false, false, click), None);
            assert!(r.h >= 44. && r.y + r.h < Extraction.row(0).y);
            assert_eq!(Extraction.at(r.center()), None);
            for j in 0..i {
                assert!(!r.overlaps(&drop_rect(j)));
            }
        }
        for i in 0..Extraction.count() {
            let click = Some(Extraction.row(i).center());
            assert_eq!(Extraction.drop_choice(0, false, false, click), None);
        }
    }

    #[test]
    fn menu_focus_and_click_targets_match_without_overlap() {
        for page in [
            Title,
            About,
            Pause,
            Guide,
            Modes(None),
            Circuits,
            Modes(Some(1)),
            Notice(None, PlayMode::Invasion),
            Extraction,
            Majors,
            Update,
            Leaderboard,
            Notice(None, PlayMode::Daily),
            Settings,
            Return,
            Exit,
        ] {
            for i in 0..page.count() {
                let r = page.row(i);
                assert!(r.h >= 44. && r.y + r.h < 650.);
                assert_eq!(page.at(r.center()), Some(i));
                for j in 0..i {
                    assert!(!r.overlaps(&page.row(j)));
                }
            }
            assert_eq!(page.at(pt(-1., -1.)), None);
        }
    }
}
