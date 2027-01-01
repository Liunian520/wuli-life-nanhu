//! Local fitting room. Only "保存形象" commits the preview. Nickname edits
//! use the existing leaderboard form, server acknowledgement and cooldown.
use super::*;
use crate::appearance::{Look, PARTS};
use macroquad::texture::{RenderTargetParams, render_target_ex};
use std::cell::RefCell;

pub(in crate::menu) const DRESS: Rect = Rect::new(306., 286., 184., 46.);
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

pub(super) fn entry(l: &Layout, font: &Font) {
    let active = DRESS.contains(l.local(mouse_position().into()));
    let ink = if active { c(NAVY) } else { c(MINT) };
    l.tab(
        DRESS,
        if active {
            c(MINT)
        } else {
            overlay::tint(0x09263a, 0.94)
        },
    );
    let p = DRESS.center() - pt(58., 0.);
    l.ring(p - pt(0., 6.), 5., 2., ink);
    for a in [-1., 1.] {
        l.line(p + pt(0., 2.), p + pt(10. * a, 6.), 2., ink);
        l.line(p + pt(10. * a, 6.), p + pt(10. * a, 11.), 2., ink);
    }
    l.text(font, "角色打扮", p.x + 21., p.y + 7., 21., ink);
    #[cfg(target_arch = "wasm32")]
    if controls::nanhu_touch(-3) != 0 {
        return;
    }
    if !active {
        l.key(font, "C", p.x + 115., p.y - 12., 22.);
    }
}

pub(in crate::menu) struct Fitting {
    draft: Look,
    tab: usize,
    focus: usize,
    angle: f32,
    close: bool,
    walking: bool,
    dragging: Option<f32>,
    failed: bool,
    studio: RefCell<Studio>,
}
impl Fitting {
    pub(in crate::menu) fn new(draft: Look) -> Self {
        Self {
            draft,
            tab: 0,
            focus: 0,
            angle: -0.17,
            close: false,
            walking: false,
            dragging: None,
            failed: false,
            studio: RefCell::new(Studio::new()),
        }
    }
    pub(in crate::menu) fn name_hit(point: Vec2) -> (bool, bool) {
        let p = layout(screen_width(), screen_height()).local(point);
        (NAME.contains(p), CANCEL_NAME.contains(p))
    }
    pub(in crate::menu) fn update(&mut self, g: &mut Game) -> bool {
        use KeyCode::*;
        let pressed = is_key_pressed;
        let pos = layout(screen_width(), screen_height()).local(mouse_position().into());
        let down = is_mouse_button_pressed(MouseButton::Left);
        let hit = |r: Rect| down && r.contains(pos);
        if pressed(Escape) || pressed(Backspace) || hit(LEAVE) {
            return true;
        }
        if hit(NAME) || pressed(N) {
            g.lb.edit_name();
            return false;
        }
        if pressed(Enter) || hit(APPLY) {
            if self.draft.save() {
                g.look = self.draft;
                return true;
            }
            self.failed = true;
            return false;
        }
        if hit(RESET) || pressed(R) {
            if self.failed {
                g.look = self.draft;
                return true;
            }
            self.draft = Look::default();
        }
        if hit(ZOOM) || pressed(Space) {
            self.close = !self.close;
        }
        if hit(MOTION) || pressed(M) {
            self.walking = !self.walking;
            self.close = false;
        }
        if hit(TURN_L) {
            self.angle -= PI / 4.;
        } else if hit(TURN_R) {
            self.angle += PI / 4.;
        } else if hit(STAGE) {
            self.dragging = Some(pos.x);
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.dragging = None;
        }
        if let Some(x) = &mut self.dragging {
            self.angle += (pos.x - *x) * 0.014;
            *x = pos.x;
        }
        self.angle +=
            (i32::from(is_key_down(E)) - i32::from(is_key_down(Q))) as f32 * get_frame_time() * 2.9;
        self.angle = self.angle.rem_euclid(TAU);

        if pressed(Tab) || hit(TABS[1 - self.tab]) {
            self.tab = 1 - self.tab;
            self.focus = 0;
            self.close = self.tab == 0;
        }
        if pressed(Up) || pressed(W) {
            self.focus = (self.focus + ROWS - 1) % ROWS;
        }
        if pressed(Down) || pressed(S) {
            self.focus = (self.focus + 1) % ROWS;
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
                } else {
                    self.draft.cycle(part, pos.x >= r.center().x);
                }
            } else if i == self.focus && (left || right) {
                self.draft.cycle(part, right);
            } else {
                continue;
            }
            self.close = self.tab == 0 || part == appearance::Part::Eyewear;
        }
        false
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
        l.text(font, "拖动旋转", 366., 62., 19., c(0xadd1d9));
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
        let mid = l.point(247., 321.);
        for (r, col) in [(211., 0x154052), (186., 0x1b4a5c), (164., 0x235468)] {
            draw_circle(mid.x, mid.y, r * l.scale, c(col));
        }
        l.ring(pt(247., 321.), 199., 1., overlay::tint(0xb1ece4, 0.28));
        if !self.close {
            let p = l.point(247., STAGE.y + STAGE.h * 0.918);
            for i in 0..6 {
                let r = 119. - i as f32 * 13.;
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
        self.studio.borrow_mut().draw(&l, self, g.calm);
        for (r, d) in [(TURN_L, -1.), (TURN_R, 1.)] {
            let p = r.center();
            let ink = if r.contains(mouse) { c(SUN) } else { WHITE };
            l.ring(p, 22., 1.6, overlay::tint(0x9adee2, 0.62));
            l.chevron(p.x, p.y, d, ink);
        }
        button(
            ZOOM,
            if self.close {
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
            let selected = self.draft.get(part);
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
        button(LEAVE, "取消", false);
        button(
            APPLY,
            if self.failed {
                "重新保存"
            } else {
                "保存形象"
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
                "外观保存在本机，下次进入自动使用",
                522.,
                690.,
                17.,
                c(0xaccdd5),
            );
        }
        #[cfg(target_arch = "wasm32")]
        if controls::nanhu_touch(-3) != 0 {
            return;
        }
        l.text(
            font,
            "Q E 旋转    空格 特写    M 走动    Tab 换页",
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
    previous: Option<(Look, f32, bool, bool, u32)>,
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
    fn draw(&mut self, l: &Layout, page: &Fitting, calm: bool) {
        let clock = if calm && !page.walking {
            0
        } else {
            (get_time() * 30.) as u32
        };
        let key = (page.draft, page.angle, page.close, page.walking, clock);
        if self.previous != Some(key) {
            self.previous = Some(key);
            self.scene.reset_render(clock as f32 / 30.);
            models::fitting(&mut self.scene, page.draft, page.angle, page.walking);
            let target = Vec3::Y * if page.close { 1.654 } else { 0.996 };
            let camera = Camera3D {
                position: target + vec3(0., if page.close { 0.015 } else { 0.22 }, -3.5),
                target,
                up: Vec3::Y,
                projection: Projection::Orthographics,
                fovy: if page.close { 0.724 } else { 2.13 },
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
    fn controls_and_swatch_contacts_stay_separate() {
        let mut targets = vec![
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
        assert!((0..Title.count()).all(|i| !Title.row(i).overlaps(&DRESS)));
    }
}
