//! Extraction uses the campus HUD scale and the shared firearm optics.
use super::*;
use crate::overlay::{CORAL, Hud, MINT, MUTED, Mark, NIGHT, PAPER, SKY, SUN, tint};
mod defense;

const VIOLET: u32 = 0xd5aaff;

#[derive(Clone, Copy)]
struct Target {
    pos: Vec2,
    name: &'static str,
    color: u32,
    icon: Mark,
}

impl Target {
    fn exit(pos: Vec2) -> Self {
        Self {
            pos,
            name: "撤离区",
            color: MINT,
            icon: Mark::Pin,
        }
    }
    fn item(pos: Vec2, kind: Kind) -> Self {
        let (name, color, icon) = match kind {
            Kind::Supply => ("补给箱", SKY, Mark::Plus),
            Kind::Pack => ("掉落包", SUN, Mark::Star),
            Kind::Rare => ("稀有包", VIOLET, Mark::Star),
        };
        Self {
            pos,
            name,
            color,
            icon,
        }
    }
    fn frog(pos: Vec2) -> Self {
        Self {
            pos,
            name: "奶蛙",
            color: CORAL,
            icon: Mark::Target,
        }
    }
}

fn arrow(ui: &Hud<'_>, center: Vec2, direction: Vec2, color: u32) {
    let k = ui.layout.k;
    let p = center * k;
    let a = direction * (11. * k);
    let b = a.perp() * 0.74;
    draw_circle(p.x, p.y, 16. * k, tint(color, 0.15));
    for wing in [b, -b] {
        draw_triangle(p + a, p - a * 0.73 + wing, p - a * 0.26, c(color));
    }
}

// Stay outside the shared diagonal hitmarker and leave the scope centre
// and range readout clear. Only the most recent sniper hit gets a badge.
fn impact_badge(l: overlay::Layout) -> Rect {
    Rect::new(l.w * 0.5 + 53., l.h * 0.5 - 79., 160., 30.)
}

fn sniper_feedback(ui: &Hud<'_>, hit: &Impact) {
    let l = ui.layout;
    let accent = if hit.killed { CORAL } else { SUN };
    let age = hit.age.max(0.);
    // A pair of short, inward-moving ticks is still legible against pale
    // stone and through the dark scope mask. Nothing covers the target.
    let flash = (1. - age / 0.32).clamp(0., 1.);
    if flash > 0. {
        let mid = pt(l.w, l.h) * (0.5 * l.k);
        for side in [-1., 1.] {
            let tip = mid + pt(side * (21. + 9. * flash * flash), 0.) * l.k;
            for up in [-1., 1.] {
                let tail = tip + pt(side * 8., up * 9.) * l.k;
                for (col, width) in [(NIGHT, 5.), (accent, 2.8)] {
                    draw_line(
                        tip.x,
                        tip.y,
                        tail.x,
                        tail.y,
                        width * l.k,
                        tint(col, flash.sqrt()),
                    );
                }
            }
        }
    }
    if !hit.killed || age >= 1. {
        return;
    }
    let mut r = impact_badge(l);
    let mut line = format!("击败  {:.0}m", hit.range);
    if hit.streak >= 2 {
        line.push_str(&format!("  ·  {} 连击", hit.streak));
    } else {
        r.w = 106.;
    }
    let opacity = ((1. - age) / 0.24).clamp(0., 1.);
    ui.tile(r.x, r.y, r.w, r.h, 7., tint(NIGHT, 0.91 * opacity));
    ui.tile(r.x, r.y + 4., 3., r.h - 8., 1., tint(accent, opacity));
    let px = (16. * l.k).round().max(10.) as u16;
    let width = text_width(ui.font, &line, px);
    let scale = ((r.w - 14.) * l.k / width.max(1.)).min(1.);
    draw_text_ex(
        &line,
        (r.center().x * l.k - width * scale * 0.5).round(),
        ((r.y + 21.) * l.k).round(),
        TextParams {
            font: Some(ui.font),
            font_size: px,
            font_scale: scale,
            color: tint(if hit.streak >= 2 { SUN } else { PAPER }, opacity),
            ..Default::default()
        },
    );
}

impl Raid {
    // Guide the player to the next missing requirement. Prefer the first
    // dropped bag over another fight, then point to the closer green zone.
    fn sortie_target(&self) -> Option<Target> {
        let run = self.sortie.as_ref()?;
        if let Some(d) = &run.defense {
            return Some(defense::target(self, d));
        }
        let nearest = |a: &Target, b: &Target| {
            a.pos
                .distance_squared(self.player)
                .total_cmp(&b.pos.distance_squared(self.player))
        };
        if self.exit_ready() {
            return EXITS.into_iter().map(Target::exit).min_by(nearest);
        }
        let local = |p| hall::inside(p) == hall::inside(self.player);
        let loot = |supply| {
            run.loot
                .iter()
                .filter(|item| local(item.pos))
                .filter(|item| matches!(item.kind, Kind::Supply) == supply)
                .map(|item| Target::item(item.pos, item.kind))
                .min_by(nearest)
        };
        if run.packs == 0
            && let Some(item) = loot(false)
        {
            return Some(item);
        }
        let enemy = self
            .mini_frogs
            .iter()
            .filter(|frog| frog.hp > 0. && local(frog.pos))
            .map(|frog| Target::frog(frog.pos))
            .min_by(nearest);
        let empty = WEAPONS.iter().all(|kind| self.ammo[kind.index()] == 0);
        if empty {
            loot(true).or(enemy)
        } else {
            enemy.or_else(|| loot(true))
        }
    }

    fn sortie_markers(&self, ui: &Hud<'_>, cam: &Camera3D, target: Option<Target>) {
        let l = ui.layout;
        let run = self.sortie.as_ref().unwrap();
        // Use logical pixels throughout. Reserve the reticle and clip against
        // the HUD bands before admitting a label to the small fixed budget.
        let mut used = [Rect::new(0., 0., 0., 0.); 8];
        used[0] = Rect::new(l.w * 0.5 - 72., l.h * 0.5 - 54., 144., 108.);
        let mut count = 1;
        if run.notice_time > 0. {
            used[1] = Rect::new(l.w * 0.5 - 270., l.h - 156., 540., 52.);
            count += 1;
        }
        if run.impact.as_ref().is_some_and(|hit| hit.killed) {
            used[count] = impact_badge(l);
            count += 1;
        }
        let mut mark = |t: Target, world: Vec3, primary: bool| {
            if count == used.len() || (!primary && target.is_some_and(|main| main.pos == t.pos)) {
                return;
            }
            let Some((x, mut y, depth)) = hud::project_screen(cam, world, l.w, l.h) else {
                return;
            };
            // Lift only the objective over the sight when looking directly
            // at it. Secondary labels yield to the reticle altogether.
            if primary && (x - l.w * 0.5).abs() < 132. && y < l.h * 0.5 + 32. {
                y = y.min(l.h * 0.5 - 61.);
            }
            let scale = if primary {
                1.
            } else {
                (1.1 - depth * 0.003).clamp(0.78, 1.)
            };
            let w = if primary { 114. } else { 74. * scale };
            let h = 26. * scale;
            let r = Rect::new(x - w * 0.5 - 3., y - h - 3., w + 6., h + 7.);
            if r.x < 8.
                || r.x + r.w > l.w - 8.
                || r.y < 118.
                || r.y + r.h > l.h - 111.
                || used[..count].iter().any(|p| p.overlaps(&r))
            {
                return;
            }
            used[count] = r;
            count += 1;
            let left = x - w * 0.5;
            ui.tile(left, y - h, w, h, h * 0.5, tint(NIGHT, 0.86));
            ui.icon(
                t.icon,
                left + 5. * scale,
                y - 22. * scale,
                18. * scale,
                t.color,
            );
            let dist = self.player.distance(t.pos).round() as i32;
            let text = if primary {
                format!("{}  {dist}m", t.name)
            } else {
                format!("{dist}m")
            };
            ui.center(
                &text,
                x + 9. * scale,
                y - 8. * scale,
                14. * scale,
                t.color,
                w - 30. * scale,
            );
        };
        if let Some(t) = target
            && run.hold <= 0.
            && (!matches!(t.icon, Mark::Target)
                || self
                    .cover_hit(cam.position, xyz(t.pos, floor(t.pos) + 0.7))
                    .is_none())
        {
            mark(t, xyz(t.pos, floor(t.pos) + 2.4), true);
        }
        if run
            .defense
            .as_ref()
            .is_some_and(|d| d.wave == 1 && !d.visited)
            && let Some(t) = defense::nearby_enemy(self)
        {
            mark(t, xyz(t.pos, floor(t.pos) + 1.85), true);
        }
        for item in &run.loot {
            if item.pos.distance_squared(self.player) < 65. * 65.
                && hall::inside(item.pos) == hall::inside(self.player)
            {
                mark(
                    Target::item(item.pos, item.kind),
                    xyz(item.pos, floor(item.pos) + 1.35),
                    false,
                );
            }
        }
        if run.defense.is_none() && self.exit_ready() {
            for pos in EXITS {
                mark(Target::exit(pos), xyz(pos, ground(pos) + 2.4), false);
            }
        }
    }

    fn sortie_result(&self, ui: &Hud<'_>) {
        let run = self.sortie.as_ref().unwrap();
        let l = ui.layout;
        let x = l.w * 0.5;
        let y = l.h * 0.5;
        let win = self.outcome == Result::Won;
        let accent = if win { MINT } else { CORAL };
        let title = if self.fatal_crash {
            "碰撞，生命耗尽"
        } else if self.fatal_fall {
            "高处落地，生命耗尽"
        } else if let Some(d) = &run.defense {
            if win {
                "本次守卫完成"
            } else if d.hp <= 0. {
                "馆藏失守"
            } else {
                "守卫失败"
            }
        } else if win {
            "撤离成功"
        } else if self.life <= 0. {
            "突围失败"
        } else {
            "撤离超时"
        };
        ui.tile(0., 0., l.w, l.h, 0., tint(NIGHT, 0.62));
        ui.surface(x - 224., y - 148., 448., 296.);
        if let Some(d) = &run.defense {
            let score = d.score(self.mini_frogs_defeated);
            let mode = if d.relaxed {
                "轻松守馆"
            } else {
                "标准守馆"
            };
            ui.center(
                &format!("{mode}   /   第 {} 波   /   {title}", d.wave),
                x,
                y - 116.,
                18.,
                MUTED,
                385.,
            );
            ui.center(
                &format!("{} 分", score.points()),
                x,
                y - 73.,
                38.,
                accent,
                390.,
            );
            let detail = if score.cleared == 0 {
                "完成第一波后才能上榜".to_owned()
            } else {
                format!(
                    "守住 {} 波 × 10000    再击败 {} × 100    完美 +{}",
                    score.cleared,
                    score.wave_kills,
                    score.bonus()
                )
            };
            ui.center(&detail, x, y - 44., 16., PAPER, 402.);
            ui.center(
                &format!(
                    "共击败 {} 只     拾取 {} 个包     完美防守 {} 波",
                    self.mini_frogs_defeated, run.packs, score.flawless
                ),
                x,
                y - 20.,
                15.,
                MUTED,
                394.,
            );
        } else {
            ui.center("奶蛙突围   /   本轮结算", x, y - 112., 15., MUTED, 338.);
            ui.center(title, x, y - 62., 36., accent, 380.);
            ui.center(
                &format!(
                    "击败 {} 只奶蛙     拾取 {} 个包",
                    self.mini_frogs_defeated, run.packs
                ),
                x,
                y - 27.,
                17.,
                PAPER,
                380.,
            );
        }
        ui.tile(x - 192., y - 7., 384., 79., 10., tint(accent, 0.09));
        let cargo = if let Some(d) = &run.defense {
            format!(
                "装备已保留    收益 +{}    净额 {:+}",
                run.value,
                d.net(run.value)
            )
        } else if win {
            format!("装备已回收    +{}    物资包 ×{}", run.value, run.packs)
        } else {
            "带入物资与背包已损失".into()
        };
        ui.center(&cargo, x, y + 25., 21., accent, 350.);
        ui.center(
            &format!(
                "余额   {}    {}",
                run.bank,
                if controls::touch_screen() {
                    ""
                } else {
                    "B  仓库 / 商店"
                }
            ),
            x,
            y + 54.,
            16.,
            PAPER,
            350.,
        );
        if controls::touch_screen() {
            return;
        }
        ui.key("R", x - 146., y + 98., 28., true);
        ui.text("再出发", x - 109., y + 115., 16., PAPER);
        ui.key("M / Tab", x + 2., y + 98., 68., false);
        ui.text("选点配装", x + 73., y + 115., 16., PAPER);
    }

    fn sortie_header(&self, ui: &Hud<'_>, run: &Sortie) {
        let l = ui.layout;
        let sec = run.remaining.max(0.).ceil() as u32;
        let time_color = if sec <= 60 { CORAL } else { SUN };
        ui.surface(18., 18., 235., 86.);
        ui.icon(Mark::Clock, 32., 32., 22., time_color);
        ui.center(
            &format!("{:02}:{:02}", sec / 60, sec % 60),
            100.,
            53.,
            27.,
            time_color,
            81.,
        );
        ui.center("奶蛙突围", 193., 49., 17., PAPER, 91.);
        for (x, name, count, goal) in [
            (32., "击败", self.mini_frogs_defeated, 3),
            (107., "拾取", run.packs, 1),
        ] {
            let progress = if count < goal {
                format!("{name} {count}/{goal}")
            } else {
                format!("{name} {count}")
            };
            ui.line(
                &progress,
                pt(x, 86.),
                15.,
                if count >= goal { MINT } else { PAPER },
                69.,
                false,
            );
        }
        ui.line(
            &format!("场上 {}", self.mini_frogs.len()),
            pt(182., 86.),
            15.,
            MUTED,
            60.,
            false,
        );
        let right = l.w - 198.;
        ui.surface(right, 18., 180., 75.);
        ui.icon(Mark::Star, right + 14., 30., 20., SUN);
        ui.line(
            &format!("背包  {}", run.value),
            pt(right + 42., 47.),
            18.,
            SUN,
            128.,
            false,
        );
        ui.line(
            &format!("余额  {}", run.bank),
            pt(right + 42., 76.),
            15.,
            MUTED,
            128.,
            false,
        );
    }

    pub(in crate::invasion) fn sortie_hud(
        &self,
        font: &Font,
        first_person: bool,
        cam: Option<&Camera3D>,
    ) {
        if let Some(time) = self.insertion_time() {
            self.insertion_hud(font, time);
            return;
        }
        let run = self.sortie.as_ref().unwrap();
        let ui = Hud::new(font);
        let l = ui.layout;
        if self.finished() {
            self.sortie_result(&ui);
            return;
        }
        if let Some(d) = &run.defense
            && self.planning()
        {
            d.plan_hud(&ui, self.player, run.value);
            return;
        }
        let target = self.sortie_target();
        if self.ads < 0.35
            && let Some(cam) = cam
        {
            self.sortie_markers(&ui, cam, target);
        }
        self.reticle(font, first_person);
        if let Some(hit) = &run.impact {
            sniper_feedback(&ui, hit);
        }
        if let Some(d) = &run.defense {
            defense::hud(self, &ui, run, d);
        } else {
            self.sortie_header(&ui, run);
        }
        let right = l.w - 198.;
        let mid = l.w * 0.5;
        if run.hold > 0. {
            ui.surface(mid - 97., 18., 194., 66.);
            ui.center(
                &format!("撤离中  {:.1} 秒", (HOLD - run.hold).max(0.)),
                mid,
                47.,
                18.,
                MINT,
                172.,
            );
            ui.meter(mid - 79., 60., 158., 7., run.hold / HOLD, MINT);
        } else if let Some(t) = target
            && !run.defense.as_ref().is_some_and(|d| d.break_time > 0.)
        {
            let delta = t.pos - self.player;
            let forward = cam
                .and_then(|v| (v.target - v.position).xz().try_normalize())
                .unwrap_or_else(|| dir(self.player_yaw));
            let bearing = pt(delta.dot(forward.perp()), -delta.dot(forward)).normalize_or_zero();
            ui.surface(mid - 97., 18., 194., 51.);
            arrow(&ui, pt(mid - 69., 43.), bearing, t.color);
            ui.center(
                &format!("{}   {:.0}m", t.name, delta.length()),
                mid + 20.,
                50.,
                18.,
                t.color,
                133.,
            );
        }
        if run.notice_time > 0. && !run.notice.is_empty() {
            if controls::touch_screen() && run.defense.is_some() {
                ui.toast(run.notice, l.h - 245., PAPER);
            } else if run.defense.is_some() && l.w < 900. {
                let width = (l.w - 316.).min(530.);
                ui.surface(mid - width * 0.5, l.h - 152., width, 42.);
                ui.center(run.notice, mid, l.h - 124., 18., PAPER, width - 24.);
            } else {
                ui.toast(run.notice, l.h - 152., PAPER);
            }
        }
        // The touch controls own both bottom corners and show the magazine.
        if controls::touch_screen() {
            // Leave room for the score row from the second wave onwards.
            let top = 23. + defense::panel_height(run.defense.as_ref().map_or(1, |d| d.wave));
            ui.surface(right, top, 180., 38.);
            for (x, icon, value, color) in [
                (
                    right + 12.,
                    Mark::Plus,
                    self.life,
                    if self.life <= 30. { CORAL } else { MINT },
                ),
                (right + 99., Mark::Shield, self.armor, SKY),
            ] {
                ui.icon(icon, x, top + 9., 20., color);
                ui.center(
                    &format!("{:.0}", value.ceil()),
                    x + 46.,
                    top + 25.,
                    17.,
                    color,
                    46.,
                );
            }
            ui.surface(right, top + 42., 180., 32.);
            ui.center(
                &format!("急救包 ×{}", run.kit.meds),
                right + 90.,
                top + 64.,
                16.,
                MINT,
                152.,
            );
            return;
        }
        let bottom = l.h - 101.;
        ui.surface(18., bottom, 214., 83.);
        for (i, (icon, value, max, col)) in [
            (
                Mark::Plus,
                self.life,
                100.,
                if self.life <= 30. { CORAL } else { MINT },
            ),
            (Mark::Shield, self.armor, MAX_ARMOR, SKY),
        ]
        .into_iter()
        .enumerate()
        {
            let y = bottom + 25. + i as f32 * 32.;
            ui.icon(icon, 31., y - 11., 22., col);
            ui.meter(61., y - 4., 107., 8., value / max, col);
            ui.center(
                &format!("{:.0}", value.max(0.).ceil()),
                198.,
                y + 6.,
                17.,
                col,
                43.,
            );
        }
        ui.surface(18., bottom - 44., 128., 37.);
        ui.center(
            &format!("H 急救 ×{}", run.kit.meds),
            82.,
            bottom - 20.,
            16.,
            if run.kit.meds > 0 { MINT } else { MUTED },
            106.,
        );
        if let Some(kind) = self.equipped_firearm {
            let (loaded, reserve) = self.round_counts(kind);
            let x = l.w - 250.;
            ui.surface(x, bottom, 232., 83.);
            ui.line(
                self.gun_id(kind)
                    .map_or(kind.label(), |id| crate::armory::GUNS[id].name),
                pt(x + 15., bottom + 29.),
                17.,
                PAPER,
                131.,
                false,
            );
            let action = if self.magazine.reloading() {
                "换弹中"
            } else if loaded == 0 && reserve == 0 {
                "找补给"
            } else {
                "R 换弹"
            };
            ui.center(
                action,
                x + 186.,
                bottom + 29.,
                15.,
                if loaded == 0 { CORAL } else { MUTED },
                72.,
            );
            ui.line(
                &format!("{loaded:02}"),
                pt(x + 14., bottom + 67.),
                30.,
                if loaded == 0 { CORAL } else { SUN },
                53.,
                false,
            );
            ui.line(
                &format!("/ {reserve}"),
                pt(x + 65., bottom + 65.),
                18.,
                MUTED,
                77.,
                false,
            );
            ui.center("F 检视  3 刀", x + 182., bottom + 64., 14., MUTED, 92.);
        } else {
            let x = l.w - 250.;
            ui.surface(x, bottom, 232., 83.);
            let title = crate::armory::KNIVES[run.kit.blade as usize];
            let col = match run.kit.blade {
                1 => MINT,
                2 => SUN,
                _ => SKY,
            };
            ui.text(title, x + 16., bottom + 29., 20., col);
            if matches!(run.kit.blade, 1 | 7 | 14) {
                ui.center("按住 F 连转", x + 174., bottom + 29., 14., MINT, 95.);
            } else {
                ui.center("按住 F 检视", x + 174., bottom + 29., 14., MUTED, 95.);
            }
            ui.center(
                "左键轻击    右键重击",
                x + 116.,
                bottom + 56.,
                16.,
                PAPER,
                202.,
            );
            ui.meter(
                x + 15.,
                bottom + 67.,
                202.,
                4.,
                if run.blade.duration > 0. {
                    run.blade.phase
                } else {
                    1.
                },
                col,
            );
        }
    }

    pub(crate) fn sortie_map(&self, mid: Vec2, k: f32) {
        let Some(run) = &self.sortie else {
            return;
        };
        if let Some(d) = &run.defense {
            defense::map(self, mid, k, d, &run.loot);
            return;
        }
        for item in &run.loot {
            let color = Target::item(item.pos, item.kind).color;
            let p = mid + item.pos * k;
            draw_circle(p.x, p.y, 8., c(NIGHT));
            draw_circle(p.x, p.y, 5., c(color));
        }
        for pos in EXITS {
            let p = mid + pos * k;
            let r = (k * EXIT_RADIUS).max(8.);
            draw_circle(p.x, p.y, r, tint(NIGHT, 0.76));
            draw_circle_lines(p.x, p.y, r, 3., c(MINT));
            draw_triangle(p - Vec2::Y * 4., p + pt(-4., 3.), p + pt(4., 3.), c(MINT));
        }
    }
}
