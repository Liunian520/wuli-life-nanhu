//! Pre-game fitting room. Only entering commits a changed appearance. Nickname edits
//! use the existing leaderboard form, server acknowledgement and cooldown.
use super::*;
use crate::appearance::{Look, PARTS, Part};
use macroquad::texture::{RenderTargetParams, render_target_ex};
use std::cell::RefCell;

const UNDO: Rect = Rect::new(176., 27., 79., 46.);
const REDO: Rect = Rect::new(263., 27., 79., 46.);
const COMPARE: Rect = Rect::new(350., 27., 128., 46.);
const STAGE: Rect = Rect::new(16., 80., 462., 510.);
const TURN_L: Rect = Rect::new(24., 306., 58., 68.);
const TURN_R: Rect = Rect::new(412., 306., 58., 68.);
const ZOOM: Rect = Rect::new(46., 605., 191., 59.);
const MOTION: Rect = Rect::new(251., 605., 191., 59.);
const NAME: Rect = Rect::new(916., 46., 166., 54.);
const CANCEL_NAME: Rect = Rect::new(785., 46., 120., 54.);
const RESET: Rect = Rect::new(516., 605., 145., 59.);
const LEAVE: Rect = Rect::new(673., 605., 146., 59.);
const APPLY: Rect = Rect::new(831., 605., 251., 59.);
const TABS: [Rect; 2] = [
    Rect::new(516., 161., 278., 54.),
    Rect::new(804., 161., 278., 54.),
];
const ROWS: usize = PARTS.len() / 2;
const INACTIVE: u32 = 0x17384c;
fn row(i: usize) -> Rect {
    Rect::new(516., 226. + i as f32 * 60., 566., 54.)
}

fn layout(w: f32, h: f32) -> Layout {
    let scale = (w / 1120.).min(h / 720.);
    Layout {
        w,
        h,
        scale,
        origin: (pt(w, h) - pt(1120., 720.) * scale) * 0.5,
    }
}
fn center(l: &Layout, font: &Font, r: Rect, label: &str, px: f32, color: Color) {
    let width = text_width(font, label, 36) / 36.;
    let size = px.min((r.w - 16.) / width.max(0.1));
    let p = r.center();
    l.text(
        font,
        label,
        p.x - size * width * 0.5,
        p.y + size * 0.355,
        size,
        color,
    );
}

impl Launch {
    fn label(self) -> &'static str {
        match self {
            Self::Roam(_, Some(_)) => "校园挑战",
            Self::Roam(mode, None) => mode.label(),
            Self::Activity(_) => "创意工坊",
            Self::Invasion(_) => PlayMode::Invasion.label(),
            Self::Library(mission, _) => mission.name(),
            Self::Circuit(i) => race::track(i).name,
        }
    }
}

// This history belongs to one visit. Nickname changes use the separate
// leaderboard form and must never be rolled back by an outfit edit.
#[derive(Default)]
struct History {
    past: Vec<Look>,
    future: Vec<Look>,
}
impl History {
    fn record(&mut self, before: Look, after: Look) {
        if before == after {
            return;
        }
        if self.past.len() == 24 {
            self.past.remove(0);
        }
        self.past.push(before);
        self.future.clear();
    }
    fn step(&mut self, draft: &mut Look, redo: bool) -> bool {
        let (from, to) = if redo {
            (&mut self.future, &mut self.past)
        } else {
            (&mut self.past, &mut self.future)
        };
        let Some(next) = from.pop() else {
            return false;
        };
        to.push(std::mem::replace(draft, next));
        true
    }
}

// Orthographic framing: target height, visible span and camera lift.
const BODY: Vec3 = Vec3::new(0.996, 2.13, 0.22);
const FACE: Vec3 = Vec3::new(1.654, 0.724, 0.015);
const FEET: Vec3 = Vec3::new(0.342, 0.87, 0.81);
const BACK: Vec3 = Vec3::new(1.255, 1.49, 0.31);
fn framing(part: Part) -> Vec3 {
    match part {
        Part::Bag => BACK,
        Part::Shoes => FEET,
        Part::Top | Part::Fabric | Part::Trousers => BODY,
        _ => FACE,
    }
}
fn turn_delta(current: f32, target: f32) -> f32 {
    (target - current + PI).rem_euclid(TAU) - PI
}

pub(in crate::menu) struct Fitting {
    launch: Launch,
    draft: Look,
    tab: usize,
    focus: usize,
    angle: f32,
    history: History,
    framing: Vec3,
    target: Vec3,
    turn: Option<f32>,
    comparing: bool,
    walking: bool,
    dragging: Option<f32>,
    failed: bool,
    studio: RefCell<Studio>,
}
impl Fitting {
    pub(in crate::menu) fn new(draft: Look, launch: Launch) -> Self {
        Self {
            launch,
            draft,
            tab: 0,
            focus: 0,
            angle: -0.17,
            history: History::default(),
            framing: BODY,
            target: BODY,
            turn: None,
            comparing: false,
            walking: false,
            dragging: None,
            failed: false,
            studio: RefCell::new(Studio::new()),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(in crate::menu) fn preview(look: Look, file: &str) -> Self {
        let mut page = Self::new(look, Launch::Roam(PlayMode::Daily, None));
        let part = match file {
            "character-back.png" => Part::Bag,
            "character-shoes.png" => Part::Shoes,
            "character-face.png" => Part::Expression,
            _ => return page,
        };
        page.tab = part as usize / ROWS;
        page.focus = part as usize % ROWS;
        page.draft.pick(part, 1);
        page.history.record(look, page.draft);
        page.highlight(part);
        page.animate(0., true);
        page
    }
    fn highlight(&mut self, part: Part) {
        self.target = framing(part);
        // Leave a deliberately rotated view alone while trying variations.
        let facing = self.angle.cos();
        self.turn = match part {
            Part::Bag if facing > -0.65 => Some(PI - 0.34),
            Part::Shoes if !(0.3..=0.95).contains(&facing) => Some(-0.67),
            _ if self.target == FACE && facing < 0.5 => Some(-0.17),
            _ if self.target == BODY && facing < -0.3 => Some(-0.17),
            _ => None,
        };
    }
    fn animate(&mut self, dt: f32, calm: bool) {
        let k = if calm { 1. } else { 1. - (-dt * 12.).exp() };
        self.framing = self.framing.lerp(self.target, k);
        if self.framing.distance_squared(self.target) < 0.000001 {
            self.framing = self.target;
        }
        if let Some(target) = self.turn {
            self.angle += k * turn_delta(self.angle, target);
            if turn_delta(self.angle, target).abs() < 0.001 {
                self.angle = target;
                self.turn = None;
            }
        }
        self.angle = self.angle.rem_euclid(TAU);
    }
    pub(in crate::menu) fn name_hit(point: Vec2) -> (bool, bool) {
        let p = layout(screen_width(), screen_height()).local(point);
        (NAME.contains(p), CANCEL_NAME.contains(p))
    }
    pub(in crate::menu) fn update(&mut self, g: &mut Game) -> FitAction {
        use KeyCode::*;
        let pressed = crate::controls::command_pressed;
        let pos = layout(screen_width(), screen_height()).local(mouse_position().into());
        let down = is_mouse_button_pressed(MouseButton::Left);
        let hit = |r: Rect| down && r.contains(pos);
        self.comparing = false;
        if pressed(Escape) || pressed(Backspace) || hit(LEAVE) {
            return FitAction::Back;
        }
        if hit(NAME) || pressed(N) {
            g.lb.edit_name();
            return FitAction::Editing;
        }
        if pressed(Enter) || hit(APPLY) {
            if self.draft == g.look || self.draft.save() {
                g.look = self.draft;
                return FitAction::Enter(self.launch);
            }
            self.failed = true;
            return FitAction::Editing;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.dragging = None;
        }
        self.comparing = is_key_down(B)
            || (self.dragging.is_none()
                && is_mouse_button_down(MouseButton::Left)
                && COMPARE.contains(pos));
        self.animate(get_frame_time(), g.calm);
        if self.comparing {
            return FitAction::Editing;
        }
        let before = self.draft;
        let redo = hit(REDO) || pressed(Y);
        if redo || hit(UNDO) || pressed(Z) {
            if self.history.step(&mut self.draft, redo) {
                let mut changed = PARTS
                    .into_iter()
                    .filter(|&part| before.get(part) != self.draft.get(part));
                if let Some(part) = changed.next() {
                    if changed.next().is_none() {
                        self.tab = part as usize / ROWS;
                        self.focus = part as usize % ROWS;
                        self.highlight(part);
                    } else {
                        self.highlight(Part::Top);
                    }
                }
            }
            return FitAction::Editing;
        }
        if hit(RESET) || pressed(R) {
            if self.failed {
                g.look = self.draft;
                return FitAction::Enter(self.launch);
            }
            self.draft = Look::default();
            self.highlight(Part::Top);
        }
        if hit(ZOOM) || pressed(Space) {
            if self.target == BODY {
                self.highlight(Part::Face);
            } else {
                self.target = BODY;
            }
        }
        if hit(MOTION) || pressed(M) {
            self.walking = !self.walking;
            self.target = BODY;
        }
        if hit(STAGE) || is_key_down(Q) || is_key_down(E) {
            self.turn = None;
        }
        if hit(TURN_L) {
            self.angle -= PI / 4.;
        } else if hit(TURN_R) {
            self.angle += PI / 4.;
        } else if hit(STAGE) {
            self.dragging = Some(pos.x);
        }
        if let Some(x) = &mut self.dragging {
            self.angle += (pos.x - *x) * 0.014;
            *x = pos.x;
        }
        self.angle +=
            (i32::from(is_key_down(E)) - i32::from(is_key_down(Q))) as f32 * get_frame_time() * 2.9;
        self.angle = self.angle.rem_euclid(TAU);

        let previous = (self.tab, self.focus);
        if pressed(Tab) || hit(TABS[1 - self.tab]) {
            self.tab = 1 - self.tab;
            self.focus = 0;
        }
        if pressed(Up) || pressed(W) {
            self.focus = (self.focus + ROWS - 1) % ROWS;
        }
        if pressed(Down) || pressed(S) {
            self.focus = (self.focus + 1) % ROWS;
        }
        if previous != (self.tab, self.focus) {
            self.highlight(PARTS[self.tab * ROWS + self.focus]);
        }
        let left = pressed(Left) || pressed(A);
        let right = pressed(Right) || pressed(D);
        for i in 0..ROWS {
            let r = row(i);
            let part = PARTS[self.tab * ROWS + i];
            if hit(r) {
                self.focus = i;
                if let Some(j) = (0..part.palette().len()).find(|&j| swatch(r, j).contains(pos)) {
                    self.draft.pick(part, j);
                } else if part.palette().is_empty()
                    || (580.0..624.0).contains(&pos.x)
                    || pos.x >= 1030.
                {
                    self.draft.cycle(part, pos.x >= r.center().x);
                }
            } else if i == self.focus && (left || right) {
                self.draft.cycle(part, right);
            } else {
                continue;
            }
            self.highlight(part);
        }
        self.history.record(before, self.draft);
        FitAction::Editing
    }

    pub(in crate::menu) fn draw(&self, font: &Font, cloud: &Font, has_cloud: bool, g: &Game) {
        let l = layout(screen_width(), screen_height());
        let mouse = l.local(mouse_position().into());
        let lb = &g.lb;
        let editing = lb.draft.is_some();
        draw_rectangle(0., 0., l.w, l.h, overlay::tint(0x031625, 0.69));
        l.rect(
            Rect::new(0., 17., 1120., 686.),
            overlay::tint(0x071e31, 0.96),
        );
        l.rect(Rect::new(0., 17., 494., 686.), c(0x10364a));
        l.rect(Rect::new(0., 17., 494., 4.), c(MINT));
        l.text(font, "角色打扮", 34., 64., 31., WHITE);
        let comparing = self.comparing && !editing;
        let shown = if comparing { g.look } else { self.draft };
        let button = |r: Rect, txt: &str, active: bool| {
            let hover = r.contains(mouse) && (!editing || r == NAME || r == CANCEL_NAME);
            let fill = if active {
                SUN
            } else if hover {
                0x29566a
            } else {
                INACTIVE
            };
            l.tab(r, c(fill));
            center(&l, font, r, txt, 22., if active { c(NAVY) } else { WHITE });
        };
        for (r, text, enabled) in [
            (UNDO, "撤回", !self.history.past.is_empty()),
            (REDO, "重做", !self.history.future.is_empty()),
        ] {
            if enabled {
                button(r, text, false);
            } else {
                l.tab(r, c(0x123043));
                center(&l, font, r, text, 20., c(0x809faf));
            }
        }
        button(
            COMPARE,
            if comparing {
                "原形象"
            } else {
                "按住对比"
            },
            comparing,
        );
        let mid = l.point(247., 321.);
        for (r, col) in [(211., 0x154052), (186., 0x1b4a5c), (164., 0x235468)] {
            draw_circle(mid.x, mid.y, r * l.scale, c(col));
        }
        l.ring(pt(247., 321.), 199., 1., overlay::tint(0xb1ece4, 0.28));
        if self.framing == BODY || self.framing == FEET {
            let shoes = self.framing == FEET;
            let p = l.point(247., STAGE.y + STAGE.h * if shoes { 0.887 } else { 0.918 });
            for i in 0..6 {
                let r = (119. - i as f32 * 13.) * if shoes { 1.45 } else { 1. };
                draw_ellipse(
                    p.x,
                    p.y,
                    r * l.scale,
                    0.16 * r * l.scale,
                    0.,
                    overlay::tint(0x001322, 0.20),
                );
            }
        }
        self.studio.borrow_mut().draw(&l, self, shown, g.calm);
        for (r, d) in [(TURN_L, -1.), (TURN_R, 1.)] {
            let p = r.center();
            let ink = if r.contains(mouse) { c(SUN) } else { WHITE };
            l.ring(p, 22., 1.6, overlay::tint(0x9adee2, 0.62));
            l.chevron(p.x, p.y, d, ink);
        }
        button(
            ZOOM,
            if self.target != BODY {
                "查看全身"
            } else {
                "面部特写"
            },
            false,
        );
        button(
            MOTION,
            if self.walking {
                "站立预览"
            } else {
                "走动预览"
            },
            false,
        );

        l.text(font, "排行榜昵称", 522., 53., 17., c(MINT));
        let text = lb.draft.as_ref().unwrap_or(&lb.display_name);
        let label = if editing {
            format!("{text}|")
        } else {
            text.clone()
        };
        if has_cloud {
            flush_cloud_glyphs(&label);
        }
        l.nickname(cloud, &label, 522., 91., if editing { 18. } else { 25. });
        if editing {
            #[cfg(target_os = "windows")]
            {
                let p = l.point(522., 95.);
                macroquad::miniquad::window::set_ime_position(p.x as i32, p.y as i32);
            }
            button(CANCEL_NAME, "取消", false);
        }
        button(
            NAME,
            if editing {
                "确认改名"
            } else if lb.saving {
                "保存中…"
            } else {
                "修改昵称"
            },
            editing,
        );
        let (msg, ink) = if let Some(b) = &lb.status_banner {
            (b.message.clone(), if b.ok { MINT } else { 0xffa987 })
        } else if editing {
            (
                "2 至 12 个汉字、字母或数字，改名后一个月内不能再改".into(),
                SUN,
            )
        } else if !lb.next_change.is_empty() {
            (format!("下次可改名时间 {}", lb.next_change), PALE)
        } else {
            ("改名对所有榜单生效，每月限改一次。".into(), 0xb3d1d9)
        };
        if has_cloud {
            flush_cloud_glyphs(&msg);
        }
        l.fit(cloud, &msg, pt(522., 130.), 18., 552., c(ink));
        for (i, label) in ["发型与面容", "服装与配件"].iter().enumerate() {
            let active = self.tab == i;
            let r = TABS[i];
            l.tab(r, if active { c(MINT) } else { c(INACTIVE) });
            center(
                &l,
                font,
                r,
                label,
                24.,
                if active { c(NAVY) } else { WHITE },
            );
        }
        for i in 0..ROWS {
            let part = PARTS[self.tab * ROWS + i];
            let r = row(i);
            let y = r.center().y;
            let selected = shown.get(part);
            let value = part.options()[selected];
            let active = self.focus == i;
            l.rect(
                r,
                c(if active {
                    0x24495d
                } else if r.contains(mouse) {
                    0x1e4054
                } else {
                    0x102f44
                }),
            );
            if active {
                l.rect(Rect::new(r.x, r.y, 4., r.h), c(SUN));
            }
            l.text(
                font,
                part.label(),
                537.,
                y + 7.,
                21.,
                c(if active { SUN } else { PALE }),
            );
            let pal = part.palette();
            if pal.is_empty() {
                center(&l, font, Rect::new(665., r.y, 260., r.h), value, 24., WHITE);
                let counter = format!("{:02} / {:02}", selected + 1, part.options().len());
                l.text(font, &counter, 957., y + 6., 17., c(0xa1c0cb));
            } else {
                for (j, &color) in pal.iter().enumerate() {
                    let slot = swatch(r, j);
                    let p = l.point(slot.center().x, y);
                    l.ring(
                        slot.center(),
                        17.5,
                        2.5,
                        if j == selected {
                            c(SUN)
                        } else {
                            overlay::tint(0xf2f7fb, 0.22)
                        },
                    );
                    draw_circle(p.x, p.y, 14. * l.scale, c(color));
                }
                center(&l, font, Rect::new(946., r.y, 85., r.h), value, 18., WHITE);
            }
            for (x, d) in [(603., -1.), (1051., 1.)] {
                l.chevron(x, y, d, c(if active { SUN } else { PALE }));
            }
        }
        button(
            RESET,
            if self.failed {
                "仅本次使用"
            } else {
                "恢复默认"
            },
            false,
        );
        button(LEAVE, "返回上一步", false);
        button(
            APPLY,
            if self.failed {
                "重试并进入"
            } else if self.draft == g.look {
                "进入游戏"
            } else {
                "保存并进入"
            },
            true,
        );
        if self.failed {
            l.text(
                font,
                "本机存储不可用，可重试或仅本次使用",
                522.,
                690.,
                17.,
                c(0xffa987),
            );
        } else {
            l.text(
                font,
                &format!("{}   /   进入后自动保存形象到本机", self.launch.label()),
                522.,
                690.,
                17.,
                c(0xaccdd5),
            );
        }
        #[cfg(target_arch = "wasm32")]
        if controls::nanhu_touch(-3) != 0 {
            center(
                &l,
                font,
                Rect::new(16., 668., 462., 29.),
                "拖动旋转    按住对比查看原形象",
                16.,
                c(0xaccdd5),
            );
            return;
        }
        l.text(
            font,
            "Q E 旋转   空格 特写   Z Y 撤回重做   B 对比   Tab 换页",
            39.,
            690.,
            15.,
            c(0xaccdd5),
        );
    }
}
fn swatch(r: Rect, i: usize) -> Rect {
    Rect::new(624. + 40. * i as f32, r.y, 40., r.h)
}

// A small independent depth buffer keeps UI and scene state untouched.
// Reuse mesh storage between frames, and keep a still portrait when calm.
struct Studio {
    target: RenderTarget,
    scene: Scene,
    previous: Option<(Look, f32, Vec3, bool, u32)>,
}
impl Studio {
    fn new() -> Self {
        let target = render_target_ex(
            770,
            850,
            RenderTargetParams {
                sample_count: 1,
                depth: true,
            },
        );
        Self {
            target,
            scene: Scene::render_only(),
            previous: None,
        }
    }
    fn draw(&mut self, l: &Layout, page: &Fitting, shown: Look, calm: bool) {
        let clock = if calm && !page.walking {
            0
        } else {
            (get_time() * 30.) as u32
        };
        let key = (shown, page.angle, page.framing, page.walking, clock);
        if self.previous != Some(key) {
            self.previous = Some(key);
            self.scene.reset_render(clock as f32 / 30.);
            models::fitting(&mut self.scene, shown, page.angle, page.walking);
            let target = Vec3::Y * page.framing.x;
            let camera = Camera3D {
                position: target + vec3(0., page.framing.z, -3.5),
                target,
                up: Vec3::Y,
                projection: Projection::Orthographics,
                fovy: page.framing.y,
                z_near: 0.2,
                z_far: 8.,
                render_target: Some(self.target.clone()),
                ..Default::default()
            };
            set_camera(&camera);
            clear_background(BLANK);
            // Softbox from image left, cool edge from behind. Only the
            // temporary studio mesh is lit here. Gameplay uses campus lighting.
            for v in self
                .scene
                .parts
                .iter_mut()
                .flat_map(|mesh| &mut mesh.vertices)
            {
                let n = v.normal.truncate();
                let key = n.dot(vec3(0.44, 0.56, -0.70));
                let edge =
                    (1. - n.z.abs()).clamp(0., 1.).powi(3) * n.y.max(-0.4).mul_add(0.55, 0.75);
                let gain = 0.76 + key.max(0.) * 0.44 + key.min(0.) * 0.16;
                for (k, ch) in v.color[..3].iter_mut().enumerate() {
                    *ch = (*ch as f32 * gain + edge * [14., 21., 27.][k]) as u8;
                }
            }
            self.scene.draw();
            set_default_camera();
        }
        let origin = l.point(STAGE.x, STAGE.y);
        draw_texture_ex(
            &self.target.texture,
            origin.x,
            origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(pt(STAGE.w, STAGE.h) * l.scale),
                flip_y: true,
                ..Default::default()
            },
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_undo_redo_and_new_edits_only_affect_the_draft() {
        let mut history = History::default();
        let saved = Look::default();
        let mut draft = saved;
        draft.pick(Part::Bag, 2);
        let changed = draft;
        history.record(saved, changed);
        history.record(changed, saved);
        draft = saved;
        assert!(history.step(&mut draft, false));
        assert_eq!(draft, changed);
        history.record(changed, changed);
        assert!(history.step(&mut draft, true));
        assert_eq!(draft, saved);
        assert!(history.step(&mut draft, false));
        draft.pick(Part::Shoes, 3);
        history.record(changed, draft);
        assert!(!history.step(&mut draft, true));
        assert_eq!(draft.get(Part::Shoes), 3);
        for _ in 0..30 {
            let before = draft;
            draft.cycle(Part::Skin, true);
            history.record(before, draft);
        }
        assert_eq!(history.past.len(), 24);
    }
    #[test]
    fn framing_follows_accessories_without_spinning_a_full_turn() {
        assert_eq!(framing(Part::Expression), FACE);
        assert_eq!(framing(Part::Bag), BACK);
        assert_eq!(framing(Part::Shoes), FEET);
        assert!((turn_delta(TAU - 0.14, 0.12) - 0.26).abs() < 0.001);
        assert!((turn_delta(0.12, TAU - 0.14) + 0.26).abs() < 0.001);
    }
    #[test]
    fn controls_and_swatch_contacts_stay_separate() {
        let mut targets = vec![
            UNDO,
            REDO,
            COMPARE,
            TURN_L,
            TURN_R,
            ZOOM,
            MOTION,
            NAME,
            CANCEL_NAME,
            RESET,
            LEAVE,
            APPLY,
        ];
        targets.extend(TABS);
        targets.extend((0..ROWS).map(row));
        for (w, h) in [(568., 320.), (844., 390.), (1280., 720.), (2560., 1080.)] {
            let l = layout(w, h);
            for (i, r) in targets.iter().enumerate() {
                let p = l.point(r.center().x, r.center().y);
                assert!(Rect::new(0., 0., w, h).contains(p) && r.contains(l.local(p)));
                for other in &targets[..i] {
                    assert!(!r.overlaps(other));
                }
            }
            for i in 0..8 {
                let p = swatch(row(1), i).center();
                assert!(row(1).contains(p));
                assert_eq!((0..8).find(|&k| swatch(row(1), k).contains(p)), Some(i));
            }
        }
        assert_eq!(Title.at(pt(387., 309.)), None);
    }
}
