//! One logical hit grid for the overhead controls and their labels.
use self::Action::*;
use super::{
    plan::{Action, Plan},
    works::*,
    *,
};
use crate::overlay::{CORAL, Hud, Layout, MINT, MUTED, Mark, NIGHT, PAPER, SKY, SUN, tint};
const PLUM: u32 = 0xc5aeff;
const PAL: [u32; 11] = [
    SUN, SKY, MINT, PLUM, 0xff9c9f, SUN, CORAL, MINT, SKY, PLUM, SKY,
];
const ICON: [Mark; 11] = [
    Mark::Twin,
    Mark::Book,
    Mark::Wave,
    Mark::Talk,
    Mark::Star,
    Mark::Bike,
    Mark::Hand,
    Mark::Plus,
    Mark::Campus,
    Mark::Car,
    Mark::Shield,
];

impl Defense {
    pub(super) fn hud_area(&self, l: Layout, m: Vec2) -> bool {
        (m.x < 286.
            && m.y
                < if self.plan.selected.is_some() {
                    602.
                } else {
                    560.
                })
            || (m.x > l.w - 265. && m.y < 225.)
            || m.y > l.h - 84.
    }
    pub(super) fn buttons(&self, l: Layout, touch: bool) -> Vec<(Rect, Action)> {
        let mut v = vec![(Rect::new(l.w - 166., l.h - 62., 146., 42.), Cash)];
        if self.plan.choices.is_some() {
            for i in 0..3 {
                v.push((
                    Rect::new(
                        l.w * 0.5 - 415. + i as f32 * 282.,
                        l.h * 0.5 - 75.,
                        266.,
                        172.,
                    ),
                    Card(i),
                ));
            }
            return v;
        }
        for i in 0..10 {
            v.push((
                Rect::new(
                    30. + (i % 2) as f32 * 122.,
                    120. + (i / 2) as f32 * 62.,
                    116.,
                    56.,
                ),
                Kind(i),
            ));
        }
        for i in 0..3 {
            v.push((
                Rect::new(l.w * 0.5 - 168. + i as f32 * 114., 20., 108., 38.),
                Focus(i),
            ));
        }
        v.extend([
            (Rect::new(l.w - 238., 139., 205., 50.), Start),
            (Rect::new(l.w - 66., l.h * 0.5 - 45., 44., 42.), Zoom(true)),
            (Rect::new(l.w - 66., l.h * 0.5 + 4., 44., 42.), Zoom(false)),
            (Rect::new(30., 504., 109., 42.), Rotate),
        ]);
        if self.plan.selected.is_some() {
            v.extend([
                (Rect::new(145., 504., 123., 42.), Upgrade),
                (Rect::new(30., 552., 70., 38.), Move),
                (Rect::new(106., 552., 98., 38.), Sell),
                (Rect::new(210., 552., 58., 38.), Deselect),
            ]);
        } else {
            v.push((Rect::new(152., 498., 116., 56.), Kind(10)));
        }
        if touch {
            let width = (l.w - 224.) / 3.;
            for i in 0..3 {
                let left = 18. + i as f32 * (width + 12.);
                v.push((Rect::new(left, l.h - 62., width, 42.), Quick(i)));
            }
        }
        v
    }
    pub(in crate::invasion::extraction) fn plan_hud(
        &self,
        base: &Hud<'_>,
        player: Vec2,
        value: u32,
    ) {
        let l = Plan::layout();
        let ui = Hud {
            font: base.font,
            layout: l,
        };
        let p = &self.plan;
        let (x, y) = (l.w * 0.5, l.h * 0.5);
        if p.lift < 1. || p.returning {
            ui.tile(
                0.,
                0.,
                l.w,
                l.h,
                0.,
                tint(NIGHT, (p.lift * PI).sin().max(0.) * 0.76),
            );
            ui.center(
                if p.returning {
                    "返回防线"
                } else {
                    "本波守住  /  正在展开部署视野"
                },
                x,
                y,
                26.,
                PAPER,
                580.,
            );
            return;
        }
        let mouse = Vec2::from(mouse_position()) / l.k;
        let wave = self.wave.saturating_add(1);
        let draft = p.choices.is_some();
        let touch = crate::controls::touch_screen();
        ui.tile(
            0.,
            0.,
            l.w,
            l.h,
            0.,
            tint(NIGHT, if draft { 0.70 } else { 0.18 }),
        );
        if draft {
            ui.center(
                &format!(
                    "{}    守住 {} 波    {} 分    过波 +{}",
                    if self.relaxed {
                        "轻松守馆"
                    } else {
                        "标准守馆"
                    },
                    self.cleared,
                    self.score(self.kills_at_clear).points(),
                    self.wave_reward(),
                ),
                x,
                y - 205.,
                19.,
                MINT,
                620.,
            );
            ui.center(
                &format!(
                    "本局收益 +{}    净额 {:+}    仓库余额 {}",
                    value,
                    self.net(value),
                    self.cash,
                ),
                x,
                y - 174.,
                17.,
                SUN,
                680.,
            );
            ui.center("选择本局强化", x, y - 123., 37., PAPER, 560.);
            ui.center(
                "从第二波起，整波控制权未减少计为完美防守",
                x,
                y + 136.,
                18.,
                PAPER,
                600.,
            );
            ui.center(
                "本波奖励已入仓。建造和搜打撤共用余额，回收全额退款",
                x,
                y + 166.,
                16.,
                MUTED,
                600.,
            );
        } else {
            self.overlay(&ui, player);
            let selected = p.selected.map(|i| &self.towers[i]);
            let kind = p.kind;
            ui.surface(16., 16., 266., if selected.is_some() { 586. } else { 544. });
            ui.icon(Mark::Campus, 32., 35., 25., MINT);
            ui.text("防线部署", 68., 57., 23., PAPER);
            ui.line(
                &format!("余额  {}", self.cash),
                pt(170., 55.),
                18.,
                SUN,
                99.,
                false,
            );
            ui.meter(32., 78., 231., 5., self.hp * 0.01, MINT);
            ui.text(
                &format!("控制权 {:.0}%    工事 {} 座", self.hp, self.towers.len()),
                32.,
                105.,
                15.,
                MUTED,
            );
            ui.tile(30., 434., 238., 1., 0., tint(PAPER, 0.18));
            ui.text(NAMES[kind], 32., 460., 19., PAL[kind]);
            if let Some(i) = p.selected {
                ui.line(
                    &format!(
                        "Lv.{}  {}",
                        self.towers[i].level,
                        if self.bonuses[3] > 0 && self.linked(i) {
                            "联动"
                        } else {
                            ""
                        }
                    ),
                    pt(166., 460.),
                    16.,
                    MINT,
                    98.,
                    false,
                );
            }
            ui.line(HELP[kind], pt(32., 487.), 15., PAPER, 233., false);
            if selected.is_none() {
                ui.center(
                    if p.armed {
                        "可重叠部署"
                    } else {
                        "点地图部署"
                    },
                    212.,
                    460.,
                    14.,
                    if p.armed { MINT } else { MUTED },
                    106.,
                );
            }
            let a = l.w - 252.;
            ui.surface(a, 16., 234., 188.);
            ui.line(
                &if self.relaxed {
                    let side = ["西路", "东路"][Self::first_lane(wave)];
                    format!("第 {wave} 波  /  {side}先来")
                } else {
                    format!("下一波   /   {wave}")
                },
                pt(a + 18., 45.),
                18.,
                MUTED,
                196.,
                false,
            );
            ui.line(
                Self::theme(wave),
                pt(a + 18., 76.),
                26.,
                if wave.is_multiple_of(5) { CORAL } else { PAPER },
                195.,
                false,
            );
            ui.line(
                &format!(
                    "预计 {} 只    {} 分",
                    Self::count_for(wave),
                    self.score(self.kills_at_clear).points(),
                ),
                pt(a + 18., 100.),
                16.,
                MINT,
                199.,
                false,
            );
            ui.line(
                &format!("收益 +{}    净额 {:+}", value, self.net(value)),
                pt(a + 18., 123.),
                16.,
                SUN,
                199.,
                false,
            );
            if !touch {
                ui.surface(18., l.h - 62., l.w - 200., 42.);
                ui.center("WASD 移动   滚轮缩放   右键转向   拖工事换位   连点切换重叠工事   4 / 5 / 6 快建门禁、还书机、音响",(l.w-164.)*0.5,l.h-35.,16.,PAPER,l.w-238.);
            }
            let hint = if p.timer > 0. {
                Some(p.notice)
            } else if p.moving {
                Some("点地图换位 · 移动免费")
            } else if p.armed {
                Some("点地图部署 · 可叠放在已有工事上")
            } else if touch && p.selected.is_some() && p.ghost.is_none() {
                Some("拖动换位 · 再点同处切换工事")
            } else {
                None
            };
            if let Some(text) = hint {
                ui.tile(x - 148., l.h - 126., 296., 42., 10., tint(NIGHT, 0.94));
                ui.center(text, x, l.h - 98., 18., SUN, 275.);
            }
        }
        for (rect, action) in self.buttons(l, touch) {
            let Rect { x, y, w, h } = rect;
            let hover = rect.contains(mouse);
            match action {
                Card(i) => {
                    let n = p.choices.unwrap()[i];
                    let color = [MINT, SUN, PLUM][i];
                    ui.surface(x, y, w, h);
                    ui.tile(
                        x + 1.,
                        y + 1.,
                        w - 2.,
                        h - 2.,
                        13.,
                        tint(color, if hover { 0.21 } else { 0.04 }),
                    );
                    ui.tile(x + 20., y + 1., w - 40., 4., 2., c(color));
                    ui.icon(
                        [Mark::Bolt, Mark::Star, Mark::Shield][i],
                        x + 20.,
                        y + 23.,
                        29.,
                        color,
                    );
                    ui.text(&format!("0{}", i + 1), x + w - 46., y + 43., 18., color);
                    ui.line(PERKS[n].0, pt(x + 19., y + 91.), 25., PAPER, w - 32., false);
                    ui.line(
                        PERKS[n].1,
                        pt(x + 19., y + 128.),
                        16.,
                        color,
                        w - 32.,
                        false,
                    );
                    ui.line(
                        if n == 6 || n == 7 {
                            "即时生效"
                        } else if n >= 9 {
                            "仅限下一波"
                        } else {
                            "本局持续"
                        },
                        pt(x + 19., y + 153.),
                        13.,
                        MUTED,
                        w - 32.,
                        false,
                    );
                }
                Quick(slot) => {
                    let (kind, count) = plan::PRESETS[slot];
                    let price = count as u32 * COST[kind];
                    let label = ["双路门禁", "双路还书机", "大厅音响"][slot];
                    ui.surface(x, y, w, h);
                    ui.icon(ICON[kind], x + 16., y + 11., 20., PAL[kind]);
                    ui.center(
                        &format!("快建  {label}    {price} 元"),
                        x + w * 0.5 + 10.,
                        y + 27.,
                        18.,
                        if self.cash >= price { PAPER } else { CORAL },
                        w - 72.,
                    );
                }
                Kind(k) => {
                    let active = p.kind == k && p.selected.is_none();
                    let col = PAL[k];
                    ui.tile(
                        x,
                        y,
                        w,
                        h,
                        7.,
                        tint(
                            if active { col } else { PAPER },
                            if active {
                                0.22
                            } else if hover {
                                0.16
                            } else {
                                0.06
                            },
                        ),
                    );
                    if active {
                        ui.tile(x, y + 6., 3., h - 12., 1., c(col));
                    }
                    ui.icon(ICON[k], x + 10., y + 10., 16., col);
                    ui.text(
                        &format!("{} 元", COST[k]),
                        x + 35.,
                        y + 24.,
                        14.,
                        if COST[k] <= self.cash { col } else { CORAL },
                    );
                    ui.line(NAMES[k], pt(x + 11., y + 46.), 16., PAPER, w - 17., false);
                }
                _ => {
                    let label = match action {
                        Cash => {
                            if p.confirm {
                                "确认结算离场"
                            } else {
                                "结算离场"
                            }
                        }
                        Start if touch => "下一波",
                        Start => "下一波   Enter",
                        Rotate if touch => "旋转",
                        Rotate => "旋转   R",
                        Upgrade => "升级",
                        Sell => "回收",
                        Move if p.moving => "移动中",
                        Move => "移动",
                        Deselect => "取消",
                        Focus(i) => ["博学广场", "北门平台", "馆内中庭"][i],
                        Zoom(q) => {
                            if q {
                                "+"
                            } else {
                                "-"
                            }
                        }
                        _ => unreachable!(),
                    };
                    let main = matches!(action, Start | Upgrade) || (action == Move && p.moving);
                    let bg = if main {
                        MINT
                    } else if action == Cash && p.confirm {
                        CORAL
                    } else {
                        NIGHT
                    };
                    ui.tile(x, y, w, h, 9., tint(bg, 0.96));
                    if hover {
                        ui.tile(x, y, w, h, 9., tint(PAPER, 0.18));
                    }
                    let price;
                    let label = if action == Upgrade {
                        price = format!("升级   {} 元", COST[p.kind]);
                        &price
                    } else if action == Sell {
                        let b = &self.towers[p.selected.unwrap()];
                        price = format!("回收 +{}", COST[b.kind] * u32::from(b.level));
                        &price
                    } else {
                        label
                    };
                    ui.center(
                        label,
                        x + w * 0.5,
                        y + h * 0.5 + 6.,
                        if main { 19. } else { 16. },
                        if main { NIGHT } else { PAPER },
                        w - 10.,
                    );
                }
            }
        }
    }

    fn overlay(&self, ui: &Hud<'_>, player: Vec2) {
        let p = &self.plan;
        let l = ui.layout;
        let screen = |pos| p.project(pos, l) * l.k;
        let line = |a: Vec2, b: Vec2, w: f32, color, alpha| {
            draw_line(a.x, a.y, b.x, b.y, w * l.k, tint(color, alpha))
        };
        for lane in 0..2 {
            let mut pos = approach::spawn(lane, 0);
            let mut step = 0;
            for j in 0..160 {
                let start = screen(pos);
                let done = approach::advance(&mut pos, lane, 0, &mut step, 3.);
                let end = screen(pos);
                line(start, end, 5., NIGHT, 0.5);
                line(start, end, 2.6, CORAL, 0.94);
                if j % 4 == 2 {
                    let dir = (end - start).normalize_or_zero() * l.k;
                    let a = end - dir * 10.;
                    draw_triangle(
                        end + dir * 2.,
                        a - dir.perp() * 5.,
                        a + dir.perp() * 5.,
                        c(0xffdec0),
                    );
                }
                if done {
                    break;
                }
            }
        }
        for (pos, label, col) in [(approach::GOAL, "守卫目标", MINT), (player, "你", SKY)] {
            let a = p.project(pos, l);
            ui.tile(a.x - 34., a.y - 14., 68., 27., 8., tint(NIGHT, 0.91));
            ui.center(label, a.x, a.y + 5., 14., col, 60.);
        }
        let preview = |b: &Tower, valid: bool| {
            let color = if valid { MINT } else { CORAL };
            let center = screen(b.p);
            let dir = pt(b.yaw.sin(), b.yaw.cos());
            let r = b.radius();
            let mut prev = center;
            for j in 0..=48 {
                let t = j as f32 / 48.;
                let a = if b.kind == 2 {
                    (t - 0.5) * 1.64
                } else {
                    t * TAU
                };
                let radial = dir * a.cos() + dir.perp() * a.sin();
                let range = if b.kind == 0 {
                    (1.65 / a.cos().abs()).min(5.4 / a.sin().abs())
                } else {
                    r
                };
                let end = screen(b.p + radial * range);
                if j != 0 {
                    draw_triangle(center, prev, end, tint(color, 0.14));
                }
                if j != 0 || b.kind == 2 {
                    line(prev, end, 2., color, 0.92);
                }
                prev = end;
            }
            if b.kind == 2 {
                line(prev, center, 2., color, 0.92);
            }
            let arrow = screen(b.p + dir * 3.);
            let v = (arrow - center).normalize_or_zero() * l.k;
            line(center, arrow, 3., color, 1.);
            draw_triangle(
                arrow + v * 6.,
                arrow - v * 3. + v.perp() * 5.,
                arrow - v * 3. - v.perp() * 5.,
                c(color),
            );
            let half = half_width(b.kind);
            line(
                screen(b.p + dir.perp() * half),
                screen(b.p - dir.perp() * half),
                7.,
                color,
                1.,
            );
        };
        let marker = |b: &Tower, pos: Vec2, color| {
            let a = p.project(pos, l);
            ui.tile(a.x - 17., a.y - 15., 34., 30., 8., c(NIGHT));
            ui.icon(ICON[b.kind], a.x - 13., a.y - 8., 16., color);
            ui.text(&b.level.to_string(), a.x + 4., a.y + 6., 14., color);
        };
        // Draw the active layer last, even when the upper tower hides it.
        for (i, b) in self.towers.iter().enumerate() {
            if p.selected != Some(i) {
                marker(b, b.p, PAL[b.kind]);
            }
        }
        if let Some(i) = p.selected {
            let b = &self.towers[i];
            if let Some((pos, ok)) = p.ghost {
                let mut ghost = Tower::new(b.kind, pos, b.yaw);
                ghost.level = b.level;
                let col = if ok { MINT } else { CORAL };
                line(screen(b.p), screen(pos), 2., col, 0.8);
                preview(&ghost, ok);
                marker(b, pos, col);
            } else {
                preview(b, true);
                marker(b, b.p, MINT);
                let a = p.project(b.p, l);
                let count = self
                    .towers
                    .iter()
                    .filter(|t| p.project(t.p, l).distance_squared(a) < 18. * 18.)
                    .count();
                if count > 1 {
                    ui.tile(a.x - 46., a.y - 43., 92., 23., 6., tint(NIGHT, 0.95));
                    ui.center(
                        &format!("{} 座 · 点切换", count),
                        a.x,
                        a.y - 27.,
                        13.,
                        MINT,
                        86.,
                    );
                }
            }
        } else if let Some((pos, ok)) = p.ghost {
            preview(&Tower::new(p.kind, pos, p.turn), ok);
        }
    }
}
