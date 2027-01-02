use super::*;

/// Match discrete commands on either keyboard block. Keep text input and
/// movement on the original events so IME composition and held keys are intact.
pub(crate) fn command_pressed(key: KeyCode) -> bool {
    use KeyCode::*;
    if is_key_pressed(key) {
        return true;
    }
    is_key_pressed(match key {
        Enter => KpEnter,
        Key0 => Kp0,
        Key1 => Kp1,
        Key2 => Kp2,
        Key3 => Kp3,
        Key4 => Kp4,
        Key5 => Kp5,
        Key6 => Kp6,
        Key7 => Kp7,
        Key8 => Kp8,
        Key9 => Kp9,
        _ => return false,
    })
}

#[cfg(target_os = "windows")]
mod focus;
#[cfg(target_os = "windows")]
pub(crate) mod windows_keys;
#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetActiveWindow() -> isize;
    fn GetForegroundWindow() -> isize;
    fn GetCursorPos(p: *mut [i32; 2]) -> i32;
    fn GetClientRect(hwnd: isize, rect: *mut [i32; 4]) -> i32;
    fn ClientToScreen(hwnd: isize, p: *mut [i32; 2]) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_status() -> i32;
    fn nanhu_dx() -> f32;
    fn nanhu_dy() -> f32;
    fn nanhu_mode(mode: i32);
    fn nanhu_resume();
    fn nanhu_event(active: i32);
    pub(crate) safe fn nanhu_workshop_guide(open: i32);
    pub(crate) safe fn nanhu_touch(state: i32) -> i32;
}
// Negative states distinguish the title (-1), submenus (-2), guide (-5) and a read-only
// query (-3). Non-negative values carry HUD flags to the browser.
pub(crate) fn touch_screen() -> bool {
    #[cfg(target_arch = "wasm32")]
    return nanhu_touch(-3) != 0;
    #[cfg(not(target_arch = "wasm32"))]
    false
}
pub(crate) fn focused() -> bool {
    #[cfg(target_os = "windows")]
    // Both handles must refer to this thread's active game window.
    unsafe {
        let active = GetActiveWindow();
        active != 0 && active == GetForegroundWindow()
    }
    #[cfg(target_arch = "wasm32")]
    unsafe {
        nanhu_status() >= 0
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    {
        true
    }
}
// Some Windows devices send absolute WM_INPUT positions. Read a pair of
// local cursor samples instead, re-anchoring only when we run out of space.
#[derive(Default)]
struct Look {
    #[cfg(target_os = "windows")]
    previous: Option<Vec2>,
    smooth: Vec2,
}
impl Look {
    #[cfg(target_os = "windows")]
    fn sample(&mut self) -> Vec2 {
        let mut p = [0; 2];
        let mut origin = [0; 2];
        let mut rect = [0; 4];
        // SAFETY: all buffers have the layout of Win32 POINT or RECT, and
        // changes to the pointer are limited to our active, captured client.
        unsafe {
            let hwnd = GetActiveWindow();
            if hwnd == 0
                || hwnd != GetForegroundWindow()
                || GetClientRect(hwnd, &mut rect) == 0
                || ClientToScreen(hwnd, &mut origin) == 0
                || GetCursorPos(&mut p) == 0
                || rect[2] < 80
                || rect[3] < 80
            {
                self.previous = None;
                return Vec2::ZERO;
            }
            let size = pt(rect[2] as f32, rect[3] as f32);
            let at = pt((p[0] - origin[0]) as f32, (p[1] - origin[1]) as f32);
            let delta = at - self.previous.unwrap_or(at);
            self.previous = Some(at);
            if at.min(size - at).min_element() < 16. && hwnd == GetForegroundWindow() {
                let (x, y) = (rect[2] / 2, rect[3] / 2);
                if SetCursorPos(origin[0] + x, origin[1] + y) != 0 {
                    self.previous = Some(pt(x as f32, y as f32));
                }
            }
            delta
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn sample(&mut self) -> Vec2 {
        unsafe { pt(nanhu_dx(), nanhu_dy()) }
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    fn sample(&mut self) -> Vec2 {
        -mouse_delta_position() * pt(screen_width(), screen_height()) * 0.5
    }
    fn direct(&mut self, raw: Vec2, dt: f32) -> Vec2 {
        self.smooth = Vec2::ZERO;
        if raw.is_finite() && dt > 0. && dt <= 0.15 && raw.length_squared() <= 800. * 800. {
            raw
        } else {
            Vec2::ZERO
        }
    }
    fn filter(&mut self, raw: Vec2, dt: f32) -> Vec2 {
        // Mouse deltas are distances, not rates. Never discard a real flick
        // just because several events arrived in one render frame.
        if !raw.is_finite()
            || !dt.is_finite()
            || dt <= 0.
            || dt > 0.15
            || raw.length_squared() > 800. * 800.
        {
            self.smooth = Vec2::ZERO;
            return Vec2::ZERO;
        }
        let step = dt.min(0.05);
        self.smooth += raw;
        // Sub-frame damping for fine adjustments, with a short spillover
        // budget for isolated spikes. No long tail after the mouse stops.
        let turn = (self.smooth * (1. - (-step * 180.).exp())).clamp_length_max(13000. * step);
        self.smooth = (self.smooth - turn).clamp_length_max(180.);
        if self.smooth.length_squared() < 0.000001 {
            self.smooth = Vec2::ZERO;
        }
        turn
    }
}
#[test]
fn look_discards_warps_and_keeps_short_motion() {
    let mut filter = Look::default();
    let mut total = filter.filter(pt(48., -18.), 0.016);
    for _ in 0..10 {
        total += filter.filter(Vec2::ZERO, 0.016);
    }
    assert!(total.distance(pt(48., -18.)) < 0.02);
    for delta in [pt(800., 510.), pt(0., -9000.), Vec2::NAN] {
        assert_eq!(filter.filter(delta, 0.016), Vec2::ZERO);
    }
    assert!(filter.filter(pt(300., 0.), 0.016).length() < 210.);
    assert_eq!(filter.filter(pt(15., 0.), 0.5), Vec2::ZERO);
}
#[test]
fn mouse_turns_preserve_distance_across_frame_rates() {
    for fps in [30, 60, 144, 240] {
        let dt = 1. / fps as f32;
        let mut look = Look::default();
        let mut sum = Vec2::ZERO;
        for _ in 0..fps {
            sum += look.filter(pt(7200., -900.) * dt, dt);
        }
        for _ in 0..20 {
            sum += look.filter(Vec2::ZERO, dt);
        }
        assert!(sum.distance(pt(7200., -900.)) < 0.1);
        assert_eq!(look.filter(Vec2::ZERO, dt), Vec2::ZERO);
    }
}
fn pointer_locked() -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        nanhu_status() > 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Playing,
    Map,
    Directory,
    Journal,
    Lesson(usize),
    Paused,
}
// Both the roaming countdown and a raid result can replace the round
// without ever leaving Playing. Neither is a mouse-mode shortcut screen.
fn ending(g: &Game) -> bool {
    g.event_active() || (g.mode == PlayMode::Invasion && g.raid.finished())
}

#[test]
fn mouse_capture_boundary_includes_manual_and_timed_respawn() {
    for (timer, enter) in [
        (incident::RESTART_READY, true),
        (incident::AUTO_RESTART, false),
    ] {
        let mut g = Game {
            first_person: true,
            ..Game::default()
        };
        assert!(!ending(&g));
        g.lose_health(g.health);
        assert!(ending(&g));
        g.downed = timer;
        assert!(g.step_ending(0., enter));
        assert!(!ending(&g));
        assert!(g.first_person && !g.chase.free);
    }
}

pub struct Controls {
    planning: bool,
    mode: Mode,
    #[cfg(target_os = "windows")]
    focus: focus::Focus,
    pub(crate) paused_for_focus: bool,
    block_held_fire: bool,
    click_start: Option<Vec2>,
    ignore: std::collections::HashSet<KeyCode>,
    pub mouse: Vec2,
    settling: u8,
    look: Look,
    size: Vec2,
    pub(crate) sensitivity: f32,
    #[cfg(not(target_arch = "wasm32"))]
    drag: bool,
    #[cfg(target_arch = "wasm32")]
    last_status: i32,
}
impl Controls {
    pub fn new(preview: bool) -> Self {
        #[cfg(target_os = "windows")]
        macroquad::miniquad::window::set_ime_enabled(false);
        let mut c = Self {
            mode: Mode::Paused,
            planning: false,
            #[cfg(target_os = "windows")]
            focus: Default::default(),
            paused_for_focus: false,
            block_held_fire: false,
            click_start: None,
            ignore: Default::default(),
            mouse: Vec2::ZERO,
            settling: 2,
            look: Look::default(),
            size: Vec2::ZERO,
            sensitivity: 1.,
            #[cfg(not(target_arch = "wasm32"))]
            drag: false,
            #[cfg(target_arch = "wasm32")]
            last_status: 0,
        };
        if !preview {
            c.apply();
        }
        c
    }
    pub fn down(&self, k: KeyCode) -> bool {
        is_key_down(k) && !self.ignore.contains(&k)
    }
    pub(crate) fn combat_crouch(&self) -> bool {
        let left = self.down(KeyCode::LeftControl);
        let right = self.down(KeyCode::RightControl);
        #[cfg(target_os = "windows")]
        return windows_keys::crouch_held(left, right);
        #[cfg(not(target_os = "windows"))]
        {
            left || right
        }
    }

    pub(crate) fn dragging(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.last_status == 2
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.drag
        }
    }
    pub(crate) fn firing(&self) -> bool {
        if self.dragging() {
            self.attack_pressed()
        } else {
            !self.block_held_fire
                && (is_mouse_button_down(MouseButton::Left)
                    || is_mouse_button_pressed(MouseButton::Left))
        }
    }
    pub fn attack_pressed(&self) -> bool {
        if self.dragging() {
            self.click_start.is_some() && is_mouse_button_released(MouseButton::Left)
        } else {
            is_mouse_button_pressed(MouseButton::Left)
        }
    }
    pub fn lesson(&self) -> Option<usize> {
        if let Mode::Lesson(page) = self.mode {
            Some(page)
        } else {
            None
        }
    }
    pub fn journal(&self) -> bool {
        self.mode == Mode::Journal
    }
    pub fn paused(&self) -> bool {
        self.mode == Mode::Paused
    }
    pub(crate) fn suspended(&self) -> bool {
        #[cfg(target_os = "windows")]
        if self.focus.suspended() {
            return true;
        }
        self.paused()
    }
    pub(crate) fn pause_now(&mut self) {
        self.paused_for_focus = false;
        self.mode = Mode::Paused;
        self.apply();
    }
    pub(crate) fn resume_mission(&mut self, planning: bool) {
        self.planning = planning;
        self.resume();
    }
    pub(crate) fn resume(&mut self) {
        self.paused_for_focus = false;
        #[cfg(target_arch = "wasm32")]
        if !self.planning {
            unsafe { nanhu_resume() };
        }
        self.mode = Mode::Playing;
        self.apply();
    }
    fn apply(&mut self) {
        let grab = self.mode == Mode::Playing && !self.planning;
        #[cfg(target_arch = "wasm32")]
        let grab = grab && unsafe { nanhu_status() == 1 };
        #[cfg(not(target_arch = "wasm32"))]
        let grab = grab && !self.drag;
        set_cursor_grab(grab);
        self.look = Look::default();
        self.size = pt(screen_width(), screen_height());
        show_mouse(!grab);
        self.settling = 2;
        self.click_start = None;
        // A click that closed a panel or activated the window isn't a shot.
        self.block_held_fire = is_mouse_button_down(MouseButton::Left);
        self.ignore = get_keys_down();
        self.mouse = Vec2::ZERO;
        #[cfg(target_arch = "wasm32")]
        unsafe {
            nanhu_mode(match self.mode {
                Mode::Paused => 5,
                // Map shortcuts restore pointer lock. Building uses those
                // same numbers while the pointer must remain free.
                Mode::Playing if self.planning => 7,
                Mode::Playing => 1,
                Mode::Map => 2,
                Mode::Directory => 3,
                Mode::Journal => 4,
                Mode::Lesson(_) => 6,
            });
        }
        clear_input_queue();
    }
    pub fn update(&mut self, g: &mut Game, hide: &mut bool, scene: &Scene) {
        let prev = self.mode;
        let active = focused();
        #[cfg(target_os = "windows")]
        let active = match self.focus.sample(prev, active, std::time::Instant::now()) {
            focus::Action::Release => {
                set_cursor_grab(false);
                show_mouse(true);
                return;
            }
            focus::Action::Wait => return,
            focus::Action::Restore => {
                self.apply();
                return;
            }
            focus::Action::Pause => false,
            focus::Action::Input => true,
        };
        self.ignore
            .retain(|k| is_key_down(*k) && !is_key_pressed(*k));
        // A fresh sprint request cancels an existing crouch. Leave a fresh
        // Ctrl press alone, including a deliberate crouch during a burst.
        #[cfg(target_os = "windows")]
        if active
            && self.mode == Mode::Playing
            && g.raid.extracting()
            && g.motion.stance == traversal::Stance::Squat
            && self.down(KeyCode::W)
            && is_key_pressed(KeyCode::LeftShift)
        {
            for key in [KeyCode::LeftControl, KeyCode::RightControl] {
                if self.down(key) && !is_key_pressed(key) {
                    self.ignore.insert(key);
                }
            }
        }
        let click = is_mouse_button_pressed(MouseButton::Left);
        self.block_held_fire &= is_mouse_button_down(MouseButton::Left) && !click;
        let esc = is_key_pressed(KeyCode::Escape);
        let m = is_key_pressed(KeyCode::M);
        if !active {
            if self.mode == Mode::Journal {
                g.journal.workshop.close_guide();
            }
            self.paused_for_focus = true;
            self.mode = Mode::Paused;
        } else {
            match self.mode {
                Mode::Paused => {}
                Mode::Lesson(page) => {
                    self.mode = tutor::input(page, click).map_or(Mode::Playing, Mode::Lesson);
                }
                Mode::Journal => {
                    let back = esc || is_key_pressed(KeyCode::F2);
                    if !(back && g.journal.workshop.back_in_picker())
                        && (back || g.journal_input(click, &scene.walls))
                    {
                        self.mode = Mode::Playing;
                    }
                }
                Mode::Map if g.raid.extracting() => {
                    if m || esc {
                        self.mode = Mode::Playing;
                    }
                }
                Mode::Map | Mode::Directory => {
                    let mut close = m || esc || g.ride_shortcut(&scene.walls);
                    if is_key_pressed(KeyCode::L) {
                        if g.directory {
                            close = true;
                        } else {
                            g.directory = true;
                            self.mode = Mode::Directory;
                        }
                    }
                    if let Some(i) = guide::shortcut() {
                        g.visit(i, true);
                        close = true;
                    }
                    if click {
                        let (mid, k) = map_rect();
                        let cursor: Vec2 = mouse_position().into();
                        let choice = (0..STOPS.len())
                            .filter(|&i| !g.trial || g.visited & (1 << i) == 0)
                            .filter_map(|i| {
                                let delta = cursor - marker(i, mid, k);
                                let label_x = if left_label(i) { -delta.x } else { delta.x };
                                let w = STOPS[i].0.chars().count() as f32 * 15. + 28.;
                                (delta.length() < 15.
                                    || ((12. ..w).contains(&label_x) && delta.y.abs() < 13.))
                                    .then_some((delta.length_squared(), i))
                            })
                            .min_by(|a, b| a.0.total_cmp(&b.0));
                        if let Some((i, fast)) = guide::pick(g, cursor) {
                            g.visit(i, fast);
                            close = true;
                        } else if let Some(i) =
                            zhiyuan::pick(cursor).or_else(|| guide::map_place(cursor))
                        {
                            g.visit(i, false);
                            close = true;
                        } else if let Some((_, i)) = choice {
                            g.select_stop(i);
                            close = true;
                        }
                    }
                    if is_key_pressed(KeyCode::Z) {
                        g.visit_zhiyuan();
                        close = true;
                    }
                    if close {
                        self.mode = Mode::Playing;
                    }
                }
                Mode::Playing => {
                    if g.raid.planning() {
                        g.prepare_defense_resume(scene);
                        *hide = false;
                        if esc {
                            self.mode = Mode::Paused;
                        } else {
                            g.raid.plan_input(get_frame_time().min(0.1));
                            if is_mouse_button_pressed(MouseButton::Left)
                                || is_mouse_button_released(MouseButton::Left)
                                || get_last_key_pressed().is_some()
                            {
                                g.guard_changed();
                            }
                            g.settle_bag();
                        }
                    } else if self.planning {
                        // A paused run was replaced by another mission.
                    } else if m && g.raid.extracting() && !g.raid.finished() && !g.raid.dropping() {
                        self.mode = Mode::Map;
                        *hide = false;
                    } else if !(esc
                        || g.race.active
                        || g.raid.extracting()
                        || g.event_active()
                        || g.wildlife.watching
                        || g.mode == PlayMode::Invasion && g.raid.finished())
                        && (is_key_pressed(KeyCode::F6)
                            || (is_key_pressed(KeyCode::G) && g.can_ask_lecturer(scene)))
                    {
                        self.mode = Mode::Lesson(tutor::initial(g));
                    } else if is_key_pressed(KeyCode::F2)
                        && g.can_travel()
                        && !g.trial
                        && !g.race.active
                    {
                        g.journal.workshop.campus = None;
                        g.journal.workshop.browsing = g.journal.workshop.target().is_some();
                        self.mode = Mode::Journal;
                        *hide = false;
                    } else if (m || is_key_pressed(KeyCode::L)) && g.can_travel() && !g.race.active
                    {
                        g.wildlife.watching = false;
                        g.directory = is_key_pressed(KeyCode::L);
                        self.mode = if g.directory {
                            Mode::Directory
                        } else {
                            Mode::Map
                        };
                        *hide = false;
                    } else if esc || !pointer_locked() {
                        self.mode = Mode::Paused;
                    } else {
                        if is_key_pressed(KeyCode::H) {
                            if g.raid.extracting() {
                                g.raid.use_med();
                            } else {
                                *hide = !*hide;
                            }
                        }
                        if g.raid.field_weapons()
                            && !g.bike
                            && !g.driving
                            && !g.bird
                            && !g.motion.dive.submerged()
                            && is_key_pressed(if g.raid.extracting() {
                                KeyCode::F
                            } else {
                                KeyCode::I
                            })
                        {
                            g.raid.inspect_gun();
                        }
                        let size = pt(screen_width(), screen_height());
                        if size != self.size {
                            self.look = Look::default();
                            self.size = size;
                            self.settling = 2;
                        }
                        let in_event = ending(g);
                        #[cfg(not(target_arch = "wasm32"))]
                        let raw = {
                            if !in_event && is_key_pressed(KeyCode::V) {
                                self.drag = !self.drag;
                                self.apply();
                                g.say(
                                    if self.drag {
                                        "按住左键拖动视角"
                                    } else {
                                        "鼠标锁定"
                                    }
                                    .into(),
                                );
                            }
                            if self.drag {
                                if is_mouse_button_pressed(MouseButton::Left)
                                    || !is_mouse_button_down(MouseButton::Left)
                                {
                                    self.look = Look::default();
                                    Vec2::ZERO
                                } else {
                                    -mouse_delta_position() * size * 0.5
                                }
                            } else {
                                self.look.sample()
                            }
                        };
                        #[cfg(target_arch = "wasm32")]
                        let raw = {
                            let status = unsafe { nanhu_status() };
                            if self.last_status != status {
                                self.last_status = status;
                                self.look = Look::default();
                                self.settling = 2;
                            }
                            self.look.sample()
                        };
                        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::Equal) {
                            self.sensitivity = (self.sensitivity
                                + if is_key_pressed(KeyCode::Minus) {
                                    -0.1
                                } else {
                                    0.1
                                })
                            .clamp(0.3, 2.);
                            g.say(format!("鼠标灵敏度  {:.0}%", self.sensitivity * 100.));
                        }
                        if self.settling > 0 {
                            self.settling -= 1;
                            self.mouse = Vec2::ZERO;
                        } else {
                            self.mouse = if g.raid.extracting() {
                                self.look.direct(raw, get_frame_time())
                            } else {
                                self.look.filter(raw, get_frame_time())
                            } * self.sensitivity;
                        }
                        if self.dragging() {
                            let cursor = Vec2::from(mouse_position());
                            if click {
                                self.click_start = Some(cursor);
                            }
                            if self
                                .click_start
                                .is_some_and(|start| start.distance_squared(cursor) > 25.)
                            {
                                self.click_start = None;
                            }
                        } else {
                            self.click_start = None;
                        }
                        // At 13 FPS an ordinary frame takes 77 ms (up to 100 ms
                        // with display quantization). Keep timers in real time.
                        g.tick(get_frame_time().min(0.1), scene, self);
                        if is_mouse_button_released(MouseButton::Left) {
                            self.click_start = None;
                        }
                        let now_ending = ending(g);
                        if in_event && !now_ending {
                            *hide = false;
                            // Construction takes over the pointer below.
                            if !g.raid.planning() {
                                self.apply();
                            }
                        }
                        #[cfg(target_arch = "wasm32")]
                        if in_event != now_ending && !g.raid.planning() {
                            unsafe {
                                nanhu_event(now_ending as i32);
                            }
                        }
                    }
                }
            }
        }
        g.map = matches!(self.mode, Mode::Map | Mode::Directory);
        if self.mode == Mode::Paused && g.raid.planning() {
            g.raid.cancel_plan_drag();
        }
        let switched_plan = self.planning != g.raid.planning();
        self.planning = g.raid.planning();
        if switched_plan
            || self.mode != prev && !matches!((prev, self.mode), (Mode::Lesson(_), Mode::Lesson(_)))
        {
            self.apply();
        }
    }
}

#[test]
fn direct_mouse_stops_on_the_same_frame() {
    let mut l = Look::default();
    for dt in [1. / 30., 1. / 60., 1. / 144.] {
        let delta = pt(260., -110.);
        assert_eq!(l.direct(delta, dt), delta);
        assert_eq!(l.direct(Vec2::ZERO, dt), Vec2::ZERO);
        assert_eq!(l.direct(delta * 4., dt), Vec2::ZERO);
    }
}
