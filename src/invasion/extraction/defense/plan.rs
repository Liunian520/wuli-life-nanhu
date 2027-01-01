//! An overhead view of the actual scene. Near clipping removes roofs above
//! the playable deck. Projection and picking use the same floor sample.
use super::works::*;
use super::*;
use crate::overlay::Layout;
const FOV: f32 = 0.88;
pub(super) const LIMITS: [u8; 9] = [3, 3, 3, 3, 6, 3, 255, 255, 2];

struct Grab {
    down: Vec2,
    next: usize,
    dragged: bool,
}

struct Pan {
    down: Vec2,
    center: Vec2,
    dragged: bool,
}

pub(in crate::invasion::extraction) struct Plan {
    pub(super) lift: f32,
    pub(super) returning: bool,
    pub(super) center: Vec2,
    pub(super) altitude: f32,
    pub(super) yaw: f32,
    pub(super) turn: f32,
    pub(super) choices: Option<[usize; 3]>,
    pub(super) kind: usize,
    pub(super) selected: Option<usize>,
    // Picking a blueprint takes precedence over the map icons for one build.
    pub(super) armed: bool,
    pub(super) moving: bool,
    grab: Option<Grab>,
    pan: Option<Pan>,
    pub(super) ghost: Option<(Vec2, bool)>,
    pub(super) notice: &'static str,
    pub(super) timer: f32,
    pub(super) confirm: bool,
    pub(super) confirm_counter: bool,
    last: Vec2,
    dragging: bool,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            lift: 0.,
            returning: false,
            center: pt(0., -115.),
            altitude: 153.,
            yaw: 0.,
            turn: PI,
            choices: None,
            kind: 0,
            selected: None,
            armed: false,
            moving: false,
            grab: None,
            pan: None,
            ghost: None,
            notice: "",
            timer: 0.,
            confirm: false,
            confirm_counter: false,
            last: Vec2::ZERO,
            dragging: false,
        }
    }
}
impl Plan {
    pub(super) fn clear_selection(&mut self) {
        self.selected = None;
        self.armed = false;
        self.moving = false;
        self.grab = None;
        self.ghost = None;
    }
    pub(super) fn message(&mut self, msg: &'static str) {
        self.notice = msg;
        self.timer = 1.8;
    }
    pub(super) fn new_break(&mut self, wave: u32, kills: u32, bonuses: [u8; 9], hp: f32) {
        self.lift = 0.;
        self.returning = false;
        self.confirm = false;
        self.confirm_counter = false;
        self.clear_selection();
        self.pan = None;
        self.timer = 0.;
        self.dragging = false;
        let mut pool: Vec<_> = (0..9)
            .filter(|&i| bonuses[i] < LIMITS[i] && (i != 7 || hp < 100.))
            .collect();
        // At high waves all stackable bonuses may already be capped.
        if pool.len() < 3 {
            pool.extend([9, 10]);
        }
        let mut seed =
            wave.wrapping_mul(2654435761) ^ kills.rotate_left(13) ^ macroquad::rand::rand();
        let mut cards = [6; 3];
        for card in &mut cards {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *card = pool.swap_remove(seed as usize % pool.len());
        }
        self.choices = Some(cards);
    }
    fn right(&self) -> Vec2 {
        pt(self.yaw.cos(), self.yaw.sin())
    }
    fn pan_to(&mut self, mouse: Vec2, l: Layout) -> bool {
        let (down, start, dragged) = {
            let Some(pan) = &mut self.pan else {
                return false;
            };
            pan.dragged |= mouse.distance_squared(pan.down) > 36.;
            (pan.down, pan.center, pan.dragged)
        };
        if dragged {
            let scale = 2. * (FOV * 0.5).tan() * (self.altitude - floor(start)) / l.h;
            let delta = (down - mouse) * scale;
            self.center = (start + self.right() * delta.x + self.right().perp() * delta.y)
                .clamp(pt(-85., -232.), pt(85., -12.));
        }
        dragged
    }
    pub(super) fn project(&self, p: Vec2, l: Layout) -> Vec2 {
        let d = p - self.center;
        let right = self.right();
        pt(l.w, l.h) * 0.5
            + pt(d.dot(right), d.dot(right.perp())) * l.h
                / (2. * (FOV * 0.5).tan() * (self.altitude - floor(p)))
    }
    fn pick(&self, mouse: Vec2, l: Layout) -> Vec2 {
        let ndc = (mouse - pt(l.w, l.h) * 0.5) / l.h;
        let dir = (self.right() * ndc.x + self.right().perp() * ndc.y) * (2. * (FOV * 0.5).tan());
        let mut p = self.center + dir * self.altitude;
        for _ in 0..3 {
            p = self.center + dir * (self.altitude - floor(p));
        }
        // The surveyed library axis lies on a quarter metre, between half-metre cells.
        (p * 4.).round() * 0.25
    }
    pub(super) fn layout() -> Layout {
        let (w, h) = (screen_width(), screen_height());
        let k = (w / 1160.).min(h / 664.).max(0.01);
        Layout {
            w: w / k,
            h: h / k,
            k,
        }
    }
}

impl Raid {
    pub(crate) fn planning(&self) -> bool {
        self.sortie
            .as_ref()
            .and_then(|s| s.defense.as_ref())
            .is_some_and(|d| d.break_time > 0.)
            && !self.finished()
    }
    pub(crate) fn build_camera(&self, mut cam: Camera3D) -> Camera3D {
        if !self.planning() {
            return cam;
        }
        let p = &self.sortie.as_ref().unwrap().defense.as_ref().unwrap().plan;
        let t = p.lift * p.lift * (3. - 2. * p.lift);
        let fwd = (cam.target - cam.position).normalize_or_zero();
        let side = fwd.cross(cam.up).normalize_or_zero();
        let basis = Quat::from_mat3(&Mat3::from_cols(side, side.cross(fwd), -fwd));
        let right = xyz(p.right(), 0.);
        let top = Quat::from_mat3(&Mat3::from_cols(right, Vec3::Y.cross(right), Vec3::Y));
        let rot = basis.slerp(top, t);
        cam.position = cam.position.lerp(xyz(p.center, p.altitude), t);
        cam.up = rot * Vec3::Y;
        cam.target = cam.position - rot * Vec3::Z * ((1. - t) + t * p.altitude);
        cam.fovy += (FOV - cam.fovy) * t;
        cam.z_near = cam.z_near.max((cam.position.y - 9.6) * t);
        cam.z_far = 2200.;
        cam
    }
    pub(crate) fn cancel_plan_drag(&mut self) {
        if let Some(d) = self.sortie.as_mut().and_then(|s| s.defense.as_mut()) {
            d.plan.grab = None;
            d.plan.pan = None;
            d.plan.ghost = None;
            d.plan.moving = false;
            d.plan.dragging = false;
        }
    }
    pub(crate) fn plan_input(&mut self, dt: f32) {
        let s = self.sortie.as_mut().unwrap();
        let d = s.defense.as_mut().unwrap();
        if d.plan.returning {
            d.plan.lift = (d.plan.lift - dt * 1.7).max(0.);
            if d.plan.lift == 0. {
                d.launch();
                s.notify("博学主楼来袭 · 守住图书馆");
            }
            return;
        }
        if d.plan.lift < 1. {
            d.plan.lift = (d.plan.lift + dt * 1.42).min(1.);
            return;
        }
        let l = Plan::layout();
        let mouse = Vec2::from(mouse_position()) / l.k;
        let click = is_mouse_button_pressed(MouseButton::Left);
        d.plan.timer = (d.plan.timer - dt).max(0.);
        d.plan.ghost = None;
        let grid_for = |at| {
            s.hall
                .as_ref()
                .filter(|_| hall::inside(at))
                .map(|h| &h.grid)
                .or(self.mini_walls.as_ref())
        };
        let action = d
            .buttons(l, crate::controls::touch_screen())
            .into_iter()
            .find(|(r, _)| r.contains(mouse))
            .map(|(_, a)| a);
        // A grab owns the release even over a button, where it must cancel.
        if d.plan.grab.is_some() {
            if is_mouse_button_down(MouseButton::Left)
                || is_mouse_button_released(MouseButton::Left)
            {
                let blocked = action.is_some() || d.hud_area(l, mouse);
                d.drag_tower(
                    l,
                    mouse,
                    is_mouse_button_released(MouseButton::Left),
                    blocked,
                    grid_for,
                    self.player,
                );
            } else {
                d.plan.grab = None;
            }
            return;
        }
        if let Some(a) = action
            && click
        {
            if a == Action::Rotate {
                d.rotate(grid_for, self.player);
            } else if let Action::Quick(slot) = a {
                d.quick_at(slot, self.player);
            } else if d.command(a) {
                self.finish_defense(true);
            }
            return;
        }
        let touch = crate::controls::touch_screen();
        let inside = mouse.x >= 0. && mouse.y >= 0. && mouse.x < l.w && mouse.y < l.h;
        let blocked = !inside || action.is_some() || d.hud_area(l, mouse);
        let held = is_mouse_button_down(MouseButton::Left);
        let p = &mut d.plan;
        let wheel = mouse_wheel().1.clamp(-1., 1.);
        p.altitude = (p.altitude * (1. - wheel * 0.12)).clamp(36., 315.);
        let mut place = click;
        if p.pan.is_some() {
            let dragged = inside && p.pan_to(mouse, l);
            if held {
                return;
            }
            p.pan = None;
            // Neither a drag nor a cancelled pointer may buy a tower.
            if dragged || blocked || !is_mouse_button_released(MouseButton::Left) {
                return;
            }
            place = true;
        }
        let axis = |a, b| i32::from(is_key_down(a)) as f32 - i32::from(is_key_down(b)) as f32;
        let mut delta = pt(axis(KeyCode::D, KeyCode::A), axis(KeyCode::S, KeyCode::W));
        if !touch && !blocked && !held && !place && p.choices.is_none() && !p.dragging {
            let edge = |x: f32, width: f32| {
                ((x - width + 15.) / 15.).clamp(0., 1.) - ((15. - x) / 15.).clamp(0., 1.)
            };
            delta += pt(edge(mouse.x, l.w), edge(mouse.y, l.h)) * 0.8;
        }
        p.center += (p.right() * delta.x + p.right().perp() * delta.y) * dt * p.altitude * 0.64;
        p.center = p.center.clamp(pt(-85., -232.), pt(85., -12.));
        if d.plan.choices.is_some() {
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
                .iter()
                .enumerate()
            {
                if is_key_pressed(*key) {
                    d.pick(i);
                }
            }
            return;
        }
        if crate::controls::command_pressed(KeyCode::Enter) {
            d.command(Action::Start);
            return;
        }
        for (i, key) in [KeyCode::Key4, KeyCode::Key5, KeyCode::Key6]
            .iter()
            .enumerate()
        {
            if is_key_pressed(*key) {
                d.quick_at(i, self.player);
                return;
            }
        }
        let p = &mut d.plan;
        if is_mouse_button_down(MouseButton::Right) {
            if p.dragging {
                p.yaw += (mouse.x - p.last.x) * 0.006;
            }
            p.dragging = true;
        } else {
            p.dragging = false;
        }
        p.last = mouse;
        if is_key_pressed(KeyCode::R) {
            d.rotate(grid_for, self.player);
            return;
        }
        if is_key_pressed(KeyCode::Delete) {
            d.command(Action::Sell);
            return;
        }
        if blocked {
            return;
        }
        let at = d.plan.pick(mouse, l);
        if !d.plan.moving && !d.plan.armed && d.pick_marker(l, mouse, place, held) {
            return;
        }
        if click && held {
            d.plan.pan = Some(Pan {
                down: mouse,
                center: d.plan.center,
                dragged: false,
            });
            return;
        }
        if d.plan.moving {
            d.preview_move(at, grid_for(at), self.player, place);
            return;
        }
        if d.plan.selected.is_some() {
            if place {
                d.command(Action::Deselect);
            }
            return;
        }
        let grid = grid_for(at);
        let valid = d.validate(d.plan.kind, at, d.plan.turn, grid, self.player);
        d.plan.ghost = Some((at, valid.is_ok()));
        if place {
            if let Err(msg) = valid {
                d.plan.message(msg);
            } else {
                d.place(d.plan.kind, at, d.plan.turn);
                d.plan.armed = false;
                d.plan.ghost = None;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Card(usize),
    Kind(usize),
    Quick(usize),
    Start,
    Counter,
    Cash,
    Rotate,
    Move,
    Sell,
    Repair,
    Upgrade,
    Focus(usize),
    Zoom(bool),
    Deselect,
}
// (facility, number of sites) for the keyboard and touch presets.
pub(super) const PRESETS: [(usize, usize); 3] = [(10, 2), (1, 2), (3, 1)];

impl Defense {
    fn select(&mut self, i: usize) {
        self.plan.selected = Some(i);
        self.plan.kind = self.towers[i].kind;
        self.plan.confirm = false;
        self.plan.timer = 0.;
    }

    // Defer cycling until release, so grabbing a selected tower in a stack
    // moves exactly that tower, even if its icon is covered by newer ones.
    fn pick_marker(&mut self, l: Layout, mouse: Vec2, click: bool, held: bool) -> bool {
        let distance = |i: usize| {
            self.plan
                .project(self.towers[i].p, l)
                .distance_squared(mouse)
        };
        let hit = |&i: &usize| distance(i) < 18. * 18.;
        let len = self.towers.len();
        if !click {
            return (0..len).any(|i| hit(&i));
        }
        let (i, next) = if let Some(i) = self.plan.selected.filter(hit) {
            let next = (0..i)
                .rev()
                .chain((i + 1..len).rev())
                .find(hit)
                .unwrap_or(i);
            (i, next)
        } else if let Some(i) = (0..len)
            .rev()
            .filter(hit)
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
        {
            (i, i)
        } else {
            return false;
        };
        if held {
            self.select(i);
            self.plan.grab = Some(Grab {
                down: mouse,
                next,
                dragged: false,
            });
        } else {
            // Press and release can arrive in a single frame on touchscreens.
            self.select(next);
        }
        true
    }

    fn drag_tower<'a>(
        &mut self,
        l: Layout,
        mouse: Vec2,
        released: bool,
        blocked: bool,
        grid_for: impl Fn(Vec2) -> Option<&'a mini_walls::Grid>,
        player: Vec2,
    ) {
        let Some(mut grab) = self.plan.grab.take() else {
            return;
        };
        let Some(i) = self.plan.selected else {
            return;
        };
        let delta = mouse - grab.down;
        grab.dragged |= delta.length_squared() > 6. * 6.;
        if !grab.dragged {
            if released {
                self.select(grab.next);
            }
        } else if blocked || !Rect::new(0., 0., l.w, l.h).contains(mouse) {
            if released {
                self.plan.message("移动取消，已保留原位");
            }
        } else {
            let at = self
                .plan
                .pick(self.plan.project(self.towers[i].p, l) + delta, l);
            self.preview_move(at, grid_for(at), player, released);
        }
        if !released {
            self.plan.grab = Some(grab);
        }
    }

    fn preview_move(
        &mut self,
        at: Vec2,
        grid: Option<&mini_walls::Grid>,
        player: Vec2,
        commit: bool,
    ) {
        let Some(i) = self.plan.selected else {
            return;
        };
        let b = &self.towers[i];
        let valid = self.validate(b.kind, at, b.yaw, grid, player);
        if commit {
            self.plan.moving = false;
            self.plan.ghost = None;
            if let Err(msg) = valid {
                self.plan.message(msg);
            } else {
                self.towers[i].p = at;
                self.plan.message("已移动 · 等级保留");
            }
        } else {
            self.plan.ghost = Some((at, valid.is_ok()));
        }
    }

    fn rotate<'a>(
        &mut self,
        grid_for: impl Fn(Vec2) -> Option<&'a mini_walls::Grid>,
        player: Vec2,
    ) {
        if let Some(i) = self.plan.selected {
            let b = &self.towers[i];
            let yaw = (b.yaw + PI * 0.5) % TAU;
            match self.validate(b.kind, b.p, yaw, grid_for(b.p), player) {
                Ok(()) => self.towers[i].yaw = yaw,
                Err(msg) => self.plan.message(msg),
            }
        } else {
            self.plan.turn = (self.plan.turn + PI * 0.5) % TAU;
        }
    }
    fn covers_guard(kind: usize, p: Vec2, yaw: f32, player: Vec2) -> bool {
        let feet = floor(player);
        Tower::new(kind, p, yaw)
            .solids()
            .any(|s| s.overlaps(player, 0.32, feet, feet + 1.8))
    }
    fn validate(
        &self,
        kind: usize,
        p: Vec2,
        yaw: f32,
        grid: Option<&mini_walls::Grid>,
        player: Vec2,
    ) -> std::result::Result<(), &'static str> {
        if self.plan.selected.is_none() && self.cash < COST[kind] {
            return Err("余额不足");
        }
        if Self::covers_guard(kind, p, yaw, player) {
            return Err("请避开守卫和目标");
        }
        let q = p - library::CENTER;
        let width = half_width(kind);
        let along = pt(yaw.cos(), -yaw.sin());
        for offset in -4..=4 {
            let sample = p + along * width * offset as f32 / 4.;
            let local = sample - library::CENTER;
            // Leave the two stair flights clear from the first tread to
            // the upper landing. The library is offset from the plaza.
            let courtyard =
                sample.x.abs() <= 49. && sample.y >= -216. && local.y < -library::STAIR_END;
            let platform = local.x.abs() < 49.
                && (-library::APRON + 1. ..=-library::HALF_DEPTH).contains(&local.y);
            let lobby = local.x.abs() < 9. && (-33. ..=-9.).contains(&local.y);
            if !(courtyard || platform || lobby) || hall::inside(sample) != hall::inside(p) {
                return Err("请在广场、平台或馆内中庭布防");
            }
            if !platform && !grid.is_some_and(|g| clear(g.near(sample), sample, 0.78)) {
                return Err("建筑或道路设施阻挡");
            }
            if sample.distance(approach::GOAL) < 2.7 || sample.distance(player) < 1.35 {
                return Err("请避开守卫和目标");
            }
        }
        if q.y > -library::DOOR - 2. && q.y < -library::DOOR + 2. {
            return Err("请留出入口");
        }
        // Player-built structures can share the same footprint.
        Ok(())
    }
    pub(super) fn place(&mut self, kind: usize, p: Vec2, yaw: f32) {
        self.cash -= COST[kind];
        self.towers.push(Tower::new(kind, p, yaw));
        self.plan.message("部署成功");
    }
    fn quick_at(&mut self, slot: usize, player: Vec2) {
        self.plan.confirm = false;
        self.plan.armed = false;
        self.plan.moving = false;
        if (0..PRESETS[slot].1).any(|lane| {
            let p = site(slot, lane);
            p.distance(player) < 2.7 || Self::covers_guard(PRESETS[slot].0, p, PI, player)
        }) {
            self.plan.message("请避开守卫和目标");
        } else {
            self.quick(slot);
        }
    }
    pub(super) fn quick(&mut self, slot: usize) {
        let (kind, count) = PRESETS[slot];
        let sites = [site(slot, 0), site(slot, 1)];
        let positions = &sites[..count];
        let cost = COST[kind] * positions.len() as u32;
        if self.cash < cost {
            self.plan.message("快捷余额不足");
            return;
        }
        // Only a matching tower on the preset's snapped tile can be upgraded.
        // Validate both lanes first so a failed pair never spends half the price.
        let mut upgrades = [None; 2];
        for (lane, &p) in positions.iter().enumerate() {
            let mut matching = self
                .towers
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, b)| b.kind == kind && b.p.distance_squared(p) <= 0.18 * 0.18)
                .peekable();
            if matching.peek().is_some() {
                let Some((i, _)) = matching.find(|(_, b)| b.level < self.max_level()) else {
                    self.plan.message("预设工事已满级，可手动叠放");
                    return;
                };
                upgrades[lane] = Some(i);
            }
        }
        for (lane, &p) in positions.iter().enumerate() {
            if let Some(i) = upgrades[lane] {
                self.towers[i].level += 1;
                self.cash -= COST[kind];
            } else {
                self.place(kind, p, PI);
            }
        }
        self.plan.message("快捷部署完成");
    }
    pub(super) fn command(&mut self, action: Action) -> bool {
        use self::Action::*;
        if action != Cash {
            self.plan.confirm = false;
        }
        if action != Counter {
            self.plan.confirm_counter = false;
        }
        if self.plan.choices.is_some() && !matches!(action, Card(_) | Cash) {
            return false;
        }
        let i = self.plan.selected;
        match action {
            Cash => {
                if self.plan.confirm {
                    return true;
                }
                self.plan.confirm = true;
            }
            Card(n) => self.pick(n),
            Kind(k) => {
                self.plan.armed = true;
                self.plan.timer = 0.;
                self.plan.moving = false;
                self.plan.kind = k;
                self.plan.selected = None;
            }
            Start => {
                self.plan.returning = true;
                self.plan.ghost = None;
            }
            Counter => {
                if self.cleared < 20 {
                    return false;
                }
                if !self.plan.confirm_counter {
                    self.plan.confirm_counter = true;
                    self.plan.message("反攻为本局决战，保留已守波次和积分");
                    return false;
                }
                self.counter = true;
                self.plan.returning = true;
                self.plan.ghost = None;
            }
            Move => {
                if i.is_some() {
                    self.plan.moving = !self.plan.moving;
                    self.plan.timer = 0.;
                }
            }
            Deselect => self.plan.clear_selection(),
            Rotate | Quick(_) => unreachable!("placement needs scene collision data"),
            Repair => self.repair_works(),
            Sell => {
                if let Some(i) = i {
                    let b = self.towers.remove(i);
                    self.cash = self.cash.saturating_add(b.refund());
                    self.sunk = self.sunk.saturating_add(u64::from(b.repair_cost()));
                    self.plan.clear_selection();
                    self.plan.message(if b.wear > 0. {
                        "回收已扣维修费"
                    } else {
                        "已全额回收"
                    });
                }
            }
            Upgrade => {
                if let Some(i) = i {
                    let k = self.towers[i].kind;
                    if self.towers[i].level >= self.max_level() {
                        self.plan.message("设施已满级");
                    } else if self.cash < COST[k] {
                        self.plan.message("余额不足");
                    } else {
                        self.cash -= COST[k];
                        self.towers[i].level += 1;
                        self.plan.message("升级完成");
                    }
                }
            }
            Focus(n) => {
                let (c, h) = [
                    (pt(0., -134.), 145.),
                    (library::CENTER + pt(0., -52.), 101.),
                    (approach::hub(), 48.),
                ][n];
                self.plan.center = c;
                self.plan.altitude = h;
                self.plan.yaw = 0.;
            }
            Zoom(closer) => {
                self.plan.altitude =
                    (self.plan.altitude * if closer { 0.8 } else { 1.25 }).clamp(36., 315.)
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_pan_has_tap_slop_and_tracks_rotation_without_drift() {
        let l = Layout {
            w: 1160.,
            h: 664.,
            k: 1.,
        };
        for yaw in [0., PI * 0.5] {
            let mut p = Plan {
                yaw,
                ..Default::default()
            };
            let down = pt(580., 332.);
            let start = p.center;
            p.pan = Some(Pan {
                down,
                center: start,
                dragged: false,
            });
            assert!(!p.pan_to(down + pt(2., 3.), l));
            assert_eq!(p.center, start);
            let end = down + pt(65., 32.);
            assert!(p.pan_to(end, l));
            assert!(p.project(start, l).distance(end) < 0.1);
            assert!(p.pan_to(down, l));
            assert_eq!(p.center, start);
        }
    }
    #[test]
    fn touch_presets_only_appear_after_draft_and_respect_guard_positions() {
        let mut d = Defense::new();
        let layout = Layout {
            w: 1160.,
            h: 664.,
            k: 1.,
        };
        let is_quick = |action| matches!(action, Action::Quick(_));
        d.reward(0);
        assert!(!d.buttons(layout, true).iter().any(|(_, a)| is_quick(*a)));
        d.pick(0);
        assert!(!d.buttons(layout, false).iter().any(|(_, a)| is_quick(*a)));
        let buttons = d.buttons(layout, true);
        let mut found = 0;
        for (rect, action) in &buttons {
            let Action::Quick(slot) = *action else {
                continue;
            };
            assert!(
                buttons
                    .iter()
                    .all(|(r, a)| a == action || !rect.overlaps(r))
            );
            d.cash = 2500;
            d.quick_at(slot, site(slot, PRESETS[slot].1 - 1));
            assert_eq!(d.cash, 2500);
            assert!(d.towers.is_empty());
            found += 1;
        }
        assert_eq!(found, 3);
    }

    #[test]
    fn turnstile_posts_clear_the_platform_and_preserve_the_paired_presets() {
        let mut d = Defense::new();
        d.cash = 5000;
        let player = approach::hub();
        let landing = library::CENTER + pt(library::NORTH_STAIR_X, library::NORTH_LANDING_Z);
        d.validate(10, landing, PI, None, player).unwrap();
        assert!(
            d.validate(10, landing, PI, None, landing + pt(3., 0.))
                .is_err()
        );
        assert!(
            d.validate(10, landing + pt(3., 0.), PI, None, player)
                .is_err()
        );
        d.place(10, landing, PI);
        // An adjacent launcher can intersect the gate post.
        d.validate(1, landing + pt(-4., 0.), PI, None, player)
            .unwrap();
        for slots in [[0, 1], [1, 0]] {
            let mut d = Defense::new();
            d.cash = 3000;
            for slot in slots {
                d.quick(slot);
            }
            assert_eq!(d.cash, 0);
            assert_eq!(d.towers.len(), 4);
        }
    }

    #[test]
    fn stacked_towers_cycle_and_drag_only_the_selected_layer() {
        let mut d = Defense::new();
        let l = Layout {
            w: 1160.,
            h: 664.,
            k: 1.,
        };
        let player = approach::hub();
        let at = library::CENTER + pt(library::NORTH_STAIR_X - 4., library::NORTH_LANDING_Z);
        let to = library::CENTER + pt(-(library::NORTH_STAIR_X - 4.), library::NORTH_LANDING_Z);
        d.plan.center = (at + to) * 0.5;
        d.cash = 2 * COST[0] + COST[1];
        d.validate(0, at, 0., None, player).unwrap();
        d.place(0, at, 0.);
        d.select(0);
        d.command(Action::Upgrade);
        d.command(Action::Deselect);
        d.validate(1, at, PI, None, player).unwrap();
        d.place(1, at, PI);
        let a = d.plan.project(at, l);
        let b = d.plan.project(to, l);
        assert!(d.pick_marker(l, a, true, true));
        d.drag_tower(l, a, true, false, |_| None, player);
        assert_eq!(d.plan.selected, Some(1));
        assert!(d.pick_marker(l, a, true, false));
        assert_eq!(d.plan.selected, Some(0));
        assert!(d.pick_marker(l, a, true, true));
        d.drag_tower(l, b, false, false, |_| None, player);
        assert_eq!(d.plan.ghost, Some((to, true)));
        assert_eq!(d.towers[0].p, at);
        d.drag_tower(l, b, true, false, |_| None, player);
        let moved = &d.towers[0];
        assert_eq!((moved.p, moved.level, moved.yaw, d.cash), (to, 2, 0., 0));
        assert_eq!(d.towers[1].p, at);
        // Release over a button, or try to move onto the guard.
        assert!(d.pick_marker(l, b, true, true));
        d.drag_tower(l, a, true, true, |_| None, player);
        assert_eq!(d.towers[0].p, to);
        d.command(Action::Move);
        d.preview_move(at, None, at, true);
        assert_eq!(d.towers[0].p, to);
        d.command(Action::Move);
        d.preview_move(at, None, player, true);
        assert_eq!(d.towers[0].p, at);
        d.command(Action::Sell);
        assert_eq!(
            (d.towers.len(), d.towers[0].kind, d.cash),
            (1, 1, 2 * COST[0])
        );
    }

    #[test]
    fn quick_build_only_upgrades_matching_towers_at_the_preset() {
        let mut d = Defense::new();
        d.cash = 10000;
        let p = site(0, 0);
        d.place(10, p + Vec2::X, PI);
        d.quick(0);
        d.place(0, p, PI);
        d.quick(0);
        assert_eq!(
            d.towers.iter().map(|b| b.level).collect::<Vec<_>>(),
            [1, 2, 2, 1]
        );
        d.towers[2].level = d.max_level();
        let cash = d.cash;
        d.quick(0);
        assert_eq!((d.cash, d.towers[1].level), (cash, 2));
    }

    #[test]
    fn cash_is_shared_by_presets_and_manual_builds_past_the_old_limit() {
        let mut d = Defense::new();
        let landing = library::CENTER + pt(library::NORTH_STAIR_X, library::NORTH_LANDING_Z);
        let player = approach::hub();
        for i in 0..28 {
            d.towers.push(Tower::new(
                1,
                pt(-38. + (i % 14) as f32 * 5., -177. + (i / 14) as f32 * 5.),
                PI,
            ));
        }
        d.cash = 1499;
        d.validate(10, landing, PI, None, player).unwrap();
        d.place(10, landing, PI);
        assert_eq!(d.cash, 999);
        d.quick_at(0, player);
        assert_eq!((d.cash, d.towers.len()), (999, 29));
        d.cash += 1;
        d.quick_at(0, player);
        assert_eq!((d.cash, d.towers.len()), (0, 31));
        d.plan.selected = Some(28);
        d.command(Action::Sell);
        assert_eq!((d.cash, d.towers.len()), (500, 30));
    }

    #[test]
    fn even_a_maxed_build_offers_three_distinct_rewards() {
        let mut d = Defense::new();
        d.bonuses = LIMITS;
        d.bonuses[6] = 0;
        d.bonuses[7] = 0;
        d.wave = 10000;
        for perk in [6, 9, 10] {
            d.reward(500);
            assert!(d.surge.is_none());
            let mut keys = d.plan.choices.unwrap();
            keys.sort();
            assert_eq!(keys, [6, 9, 10]);
            d.pick(
                d.plan
                    .choices
                    .unwrap()
                    .iter()
                    .position(|&k| k == perk)
                    .unwrap(),
            );
            assert_eq!(d.surge, (perk >= 9).then_some(perk));
            assert!(d.plan.choices.is_none());
        }
    }
    #[test]
    fn build_on_campus_select_rotate_upgrade_and_refund() {
        let mut g = Game::default();
        g.deploy_defense(0);
        g.step_insertion(0., &campus::world(), true);
        let r = &g.raid;
        let grid = r.mini_walls.as_ref();
        let mut d = Defense::new();
        let l = Layout::new(1280., 720.);
        let player = approach::hub();
        let pos = pt(-22., -130.);
        for yaw in [0., 1.4, PI] {
            d.plan.yaw = yaw;
            for at in [pos, library::CENTER + pt(0., -28.)] {
                assert_eq!(d.plan.pick(d.plan.project(at, l), l), at);
            }
        }
        assert!(d.validate(0, pos, PI, grid, player).is_err());
        d.cash = 1500;
        assert!(d.validate(0, pos, PI, grid, pos).is_err());
        assert!(d.validate(0, pt(-65., -130.), PI, grid, player).is_err());
        d.validate(0, pos, PI, grid, player).unwrap();
        d.place(0, pos, PI);
        d.validate(0, pos, PI, grid, player).unwrap();
        d.plan.selected = Some(0);
        for _ in 0..3 {
            d.command(Action::Upgrade);
        }
        assert_eq!((d.cash, d.towers[0].level), (0, 3));
        d.rotate(|_| grid, pos + pt(0., 4.));
        assert_eq!(d.towers[0].yaw, PI);
        d.rotate(|_| grid, player);
        assert_ne!(d.towers[0].yaw, PI);
        d.command(Action::Sell);
        assert_eq!(d.cash, 1500);
        assert!(d.towers.is_empty());
        let hall_grid = r.sortie.as_ref().unwrap().hall.as_ref().map(|h| &h.grid);
        d.validate(1, library::CENTER + pt(0., -28.), PI, hall_grid, player)
            .unwrap();
    }
}
