//! The defense variant shares the gun, optics, inventory and reticle HUD.
use super::super::defense::{Defense, LOOT_WINDOW};
use super::*;
use library::{CENTER, NORTH_LANDING_Z, NORTH_STAIR_X, STAIR_END};

const COLORS: [u32; 3] = [0x46d5ff, 0xffa844, 0xca96ff];

fn guide(pos: Vec2, name: &'static str) -> Target {
    Target {
        pos,
        name,
        color: MINT,
        icon: Mark::Pin,
    }
}

fn stairs(p: Vec2, drop: usize) -> Target {
    let q = p - CENTER;
    // Respect the selected drop side, but don't turn the player around if
    // they walk to the opposite stair or are already partway up it.
    let west = if drop == 0 || q.x.abs() > NORTH_STAIR_X * 0.65 {
        q.x < 0.
    } else {
        drop == 1
    };
    let x = if west { -NORTH_STAIR_X } else { NORTH_STAIR_X };
    let aligned = (q.x - x).abs() < library::NORTH_STAIR_HALF;
    if q.y < -library::APRON || q.x.abs() > 52.5 {
        let z = if aligned && q.y > -STAIR_END - 3. {
            NORTH_LANDING_Z
        } else {
            -STAIR_END - 1.8
        };
        return guide(
            CENTER + pt(x, z),
            if west { "西侧楼梯" } else { "东侧楼梯" },
        );
    }
    if q.x.abs() > 2.8 {
        return guide(CENTER + pt(0., NORTH_LANDING_Z), "北门平台");
    }
    guide(approach::hub(), "图书馆大厅")
}

pub(super) fn nearby_enemy(r: &Raid) -> Option<Target> {
    r.mini_frogs
        .iter()
        .filter(|f| {
            f.hp > 0.
                && !hall::inside(f.pos)
                && f.pos.distance_squared(r.player) < 36. * 36.
                && r.cover_hit(xyz(r.player, r.player_eye_h), f.center())
                    .is_none()
        })
        .min_by(|a, b| {
            a.pos
                .distance_squared(r.player)
                .total_cmp(&b.pos.distance_squared(r.player))
        })
        .map(|f| Target::frog(f.pos))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Flank {
    Clear,
    Incoming,
    Stairs,
    Landing,
    Door,
    Inside,
}

fn position(p: Vec2) -> Flank {
    let q = p - CENTER;
    if hall::inside(p) {
        Flank::Inside
    } else if q.distance_squared(pt(0., -library::DOOR)) < 15. * 15. {
        Flank::Door
    } else if (-library::APRON..=-library::DOOR).contains(&q.y) && q.x.abs() < 52.5 {
        Flank::Landing
    } else if approach::stair_height(p).is_some()
        || pt(q.x.abs(), q.y).distance_squared(pt(NORTH_STAIR_X, -STAIR_END)) < 15. * 15.
    {
        Flank::Stairs
    } else {
        Flank::Incoming
    }
}

fn flank_status(d: &Defense, actors: &[MiniFrog]) -> [Flank; 2] {
    let mut status = [Flank::Clear; 2];
    for f in actors.iter().filter(|f| f.hp > 0.) {
        // Both routes merge in the lobby. The assigned lane survives a push
        // back through the door and swap_remove after another frog dies.
        if let Some(lane) = d.lane(f.id) {
            status[lane] = status[lane].max(position(f.pos));
        }
    }
    status
}

fn flank_hud(ui: &Hud<'_>, d: &Defense, actors: &[MiniFrog], alive: usize, width: f32) {
    let next = d.next_flank(alive);
    let cell = (width - 6.) * 0.5;
    for (lane, state) in flank_status(d, actors).into_iter().enumerate() {
        let side = if lane == 0 { "西路" } else { "东路" };
        let (label, color) = match state {
            Flank::Clear => (
                if d.pending > 0 {
                    "等待来袭"
                } else {
                    "已清除"
                },
                MUTED,
            ),
            Flank::Incoming => ("来袭", PAPER),
            Flank::Stairs => ("楼梯", SUN),
            Flank::Landing => ("北门平台", SUN),
            Flank::Door => ("抵达北门", CORAL),
            Flank::Inside => ("已进馆", CORAL),
        };
        let text = match next {
            Some((side_id, seconds)) if side_id == lane && state == Flank::Clear => {
                format!("{side}  {seconds} 秒后出发")
            }
            _ => format!("{side}  ·  {label}"),
        };
        let x = (ui.layout.w - width) * 0.5 + lane as f32 * (cell + 6.);
        ui.tile(x, 75., cell, 31., 8., tint(NIGHT, 0.9));
        if state >= Flank::Stairs {
            ui.tile(x + 4., 82., 3., 17., 1.5, tint(color, 1.));
        }
        ui.center(&text, x + cell * 0.5, 96., 15., color, cell - 15.);
    }
}

pub(super) fn target(r: &Raid, d: &Defense) -> Target {
    if d.loot_time > 0.
        && let Some(item) = r.sortie.as_ref().and_then(|run| {
            run.loot.iter().min_by(|a, b| {
                r.player
                    .distance_squared(a.pos)
                    .total_cmp(&r.player.distance_squared(b.pos))
            })
        })
    {
        return Target::item(item.pos, item.kind);
    }
    if d.wave == 1 && !d.visited && !hall::inside(r.player) {
        return stairs(r.player, r.drop_index());
    }
    if d.break_time > 0. {
        let lane = usize::from(r.player.x >= CENTER.x);
        return guide(approach::front(lane), "广场防线");
    }
    let priority = |p: Vec2| {
        if d.wave == 1 {
            // Clear the room first, then point back to any stragglers.
            r.player.distance_squared(p) + if hall::inside(p) { 0. } else { 1e6 }
        } else {
            p.distance_squared(approach::GOAL)
        }
    };
    if let Some(f) = r
        .mini_frogs
        .iter()
        .filter(|f| f.hp > 0.)
        .min_by(|a, b| priority(a.pos).total_cmp(&priority(b.pos)))
    {
        let mut mark = Target::frog(f.pos);
        let center = if f.pos.y < -90. { 0. } else { CENTER.x };
        mark.name = if hall::inside(f.pos) {
            "馆内奶蛙"
        } else if d.wave == 1 {
            "广场奶蛙"
        } else if d.lane(f.id).map_or(f.pos.x < center, |lane| lane == 0) {
            match d.troop(f.id) {
                Troop::Regular => "西路来袭",
                Troop::Scout => "西路先锋",
                Troop::Heavy => "西路重装",
                Troop::Medic => "西路医护",
                Troop::Sniper => "西路狙击",
                Troop::Boss => "西路首领",
            }
        } else {
            match d.troop(f.id) {
                Troop::Regular => "东路来袭",
                Troop::Scout => "东路先锋",
                Troop::Heavy => "东路重装",
                Troop::Medic => "东路医护",
                Troop::Sniper => "东路狙击",
                Troop::Boss => "东路首领",
            }
        };
        return mark;
    }
    if let Some(lane) = d.pending_lane() {
        return guide(approach::spawn(lane, 0), "博学主楼");
    }
    guide(approach::hub(), "图书馆大厅")
}

pub(super) fn panel_height(wave: u32) -> f32 {
    if wave > 1 { 101. } else { 75. }
}

pub(super) fn hud(r: &Raid, ui: &Hud<'_>, run: &Sortie, d: &Defense) {
    let l = ui.layout;
    let mid = l.w * 0.5;
    let hp = d.hp.clamp(0., 100.);
    let color = if hp <= 30. {
        CORAL
    } else if hp < 60. {
        SUN
    } else {
        MINT
    };
    let alive = r.mini_frogs.iter().filter(|f| f.hp > 0.).count();
    let preparing = d.break_time > 0.;
    let wave = d.wave;
    ui.surface(18., 18., 222., 84.);
    ui.icon(Mark::Book, 32., 31., 22., color);
    ui.line(
        if d.loot_time > 0. {
            "本波已守住"
        } else if wave == 1 {
            "空降夺馆"
        } else {
            "守卫图书馆"
        },
        pt(61., 49.),
        18.,
        PAPER,
        100.,
        false,
    );
    ui.center(&format!("第 {wave} 波"), 193., 49., 16., color, 72.);
    ui.line("控制", pt(33., 82.), 15., MUTED, 32., false);
    ui.meter(72., 71., 99., 7., hp / 100., color);
    ui.center(&format!("{:.0}%", hp.ceil()), 200., 82., 16., color, 50.);
    let right = l.w - 198.;
    ui.surface(right, 18., 180., panel_height(wave));
    ui.icon(Mark::Star, right + 13., 30., 19., SUN);
    ui.line(
        &format!("余额  {}", d.cash),
        pt(right + 41., 46.),
        18.,
        SUN,
        128.,
        false,
    );
    if wave > 1 {
        let mode = if d.relaxed { "轻松" } else { "标准" };
        ui.line(
            &format!("{mode}守馆  {} 分", d.score(r.mini_frogs_defeated).points()),
            pt(right + 16., 103.),
            16.,
            MINT,
            154.,
            false,
        );
    }
    let count = if d.loot_time > 0. {
        format!("剩余 {} 包", run.loot.len())
    } else if preparing {
        format!("击败 {}", r.mini_frogs_defeated)
    } else {
        format!("剩余 {} 只", d.pending + alive)
    };
    ui.line(&count, pt(right + 16., 75.), 15., PAPER, 80., false);
    if !controls::touch_screen() {
        ui.key("M", right + 97., 58., 23., false);
    }
    ui.line("地图", pt(right + 126., 75.), 15., MUTED, 42., false);
    let width = (l.w - 500.).min(365.);
    if d.loot_time > 0. {
        let accent = if d.loot_time <= 5. { SUN } else { MINT };
        let mut text = format!("拾取物资   {:.0} 秒", d.loot_time.ceil());
        if !controls::touch_screen() {
            text.push_str("      Enter 提前整备");
        }
        let left = mid - width * 0.5;
        ui.tile(left, 75., width, 37., 9., tint(NIGHT, 0.92));
        ui.center(&text, mid, 96., 16., accent, width - 16.);
        ui.meter(
            left + 10.,
            103.,
            width - 20.,
            4.,
            d.loot_time / LOOT_WINDOW,
            accent,
        );
        return;
    }
    let (sniper, capture) = d.threat();
    if capture > 0. || sniper {
        let text = if sniper {
            "狙击蓄力   /   横移躲避".to_owned()
        } else {
            format!("正在夺馆    {:.0}%", capture * 100.)
        };
        ui.tile(mid - 129., 116., 258., 32., 9., tint(0x771f25, 0.94));
        ui.center(&text, mid, 138., 17., PAPER, 234.);
    }
    if d.wave == 1 {
        let tip = if !d.visited {
            "从北门进馆，清除全部奶蛙"
        } else if r
            .mini_frogs
            .iter()
            .any(|f| f.hp > 0. && hall::inside(f.pos))
        {
            "清除馆内奶蛙"
        } else {
            "清除广场剩余奶蛙"
        };
        ui.tile(mid - width * 0.5, 75., width, 31., 8., tint(NIGHT, 0.85));
        ui.center(tip, mid, 96., 15., PAPER, width - 16.);
    } else {
        flank_hud(ui, d, &r.mini_frogs, alive, width);
    }
    if d.wave > 1 && d.speaker() > 0 {
        let in_range = r.mini_frogs.iter().any(|f| f.hp > 0. && f.pos.y > -160.);
        let ready = d.cooldown <= 0. && in_range;
        let text = if ready {
            "广播震退".to_owned()
        } else if d.cooldown > 0. {
            format!("广播  {:.0} 秒", d.cooldown.ceil())
        } else {
            "等待进入广场".to_owned()
        };
        let touch = controls::touch_screen();
        let y = l.h - if touch { 177. } else { 72. };
        ui.surface(mid - 83., y, 166., 47.);
        if !touch {
            ui.key("6", mid - 68., y + 12., 27., ready);
        }
        ui.center(
            &text,
            if touch { mid } else { mid + 18. },
            y + 30.,
            17.,
            if ready { VIOLET } else { MUTED },
            103.,
        );
    }
}

// Trace the same route as a live runner. No separate waypoint list to
// drift away from the playable path when a ramp or obstacle moves.
fn route(mid: Vec2, k: f32, lane: usize) {
    let mut pos = approach::spawn(lane, 0);
    let mut step = 0;
    let mut a = mid + pos * k;
    for i in 0..80 {
        let done = approach::advance(&mut pos, lane, 0, &mut step, 5.);
        let b = mid + pos * k;
        draw_line(a.x, a.y, b.x, b.y, 5., tint(NIGHT, 0.72));
        draw_line(a.x, a.y, b.x, b.y, 2.7, c(CORAL));
        if i % 6 == 3 {
            let d = (b - a).normalize_or_zero();
            let side = d.perp() * 5.;
            draw_triangle(b + d * 4., b - d * 6. + side, b - d * 6. - side, c(NIGHT));
            draw_triangle(
                b + d * 2.,
                b - d * 5. + side * 0.72,
                b - d * 5. - side * 0.72,
                c(CORAL),
            );
        }
        if done {
            break;
        }
        a = b;
    }
}

pub(super) fn map(r: &Raid, mid: Vec2, k: f32, d: &Defense, loot: &[Loot]) {
    for lane in 0..2 {
        route(mid, k, lane);
    }
    for wall in barricades() {
        let p = mid + wall.p * k;
        let dx = (wall.radius.x * k).max(2.);
        draw_line(
            p.x - dx,
            p.y,
            p.x + dx,
            p.y,
            if wall.top > 2. { 3. } else { 1.5 },
            c(0xf29e41),
        );
    }
    for item in loot {
        let p = mid + item.pos * k;
        draw_circle(p.x, p.y, 6., c(NIGHT));
        draw_circle(p.x, p.y, 4., c(Target::item(item.pos, item.kind).color));
    }
    for b in &d.towers {
        let p = mid + b.p * k;
        draw_circle(p.x, p.y, 6., c(NIGHT));
        draw_circle(p.x, p.y, 4., c(COLORS[b.kind % 3]));
    }
    let goal = mid + approach::GOAL * k;
    for (size, color) in [(11., NIGHT), (8., MINT)] {
        let dx = Vec2::X * size;
        let dy = Vec2::Y * size;
        draw_triangle(goal - dx, goal + dy, goal + dx, c(color));
        draw_triangle(goal - dx, goal - dy, goal + dx, c(color));
    }
    for f in r.mini_frogs.iter().filter(|f| f.hp > 0.) {
        let p = mid + f.pos * k;
        draw_circle(p.x, p.y, 5., c(NIGHT));
        draw_circle(p.x, p.y, 3.4, c(CORAL));
    }
    let t = target(r, d);
    let p = mid + t.pos * k;
    draw_circle_lines(p.x, p.y, 12., 4., c(NIGHT));
    draw_circle_lines(p.x, p.y, 11., 2., c(t.color));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_alerts_follow_stairs_platform_entrance_and_hall_in_each_direction() {
        for lane in 0..2 {
            let mut p = approach::spawn(lane, 0);
            let mut step = 0;
            let mut stages = Vec::new();
            loop {
                let stage = position(p);
                if stages.last() != Some(&stage) {
                    stages.push(stage);
                }
                if approach::advance(&mut p, lane, 0, &mut step, 0.5) {
                    break;
                }
            }
            assert_eq!(
                stages,
                [
                    Flank::Incoming,
                    Flank::Stairs,
                    Flank::Landing,
                    Flank::Door,
                    Flank::Inside,
                ]
            );
        }
    }

    #[test]
    fn guidance_follows_the_actual_flight_and_turns_before_the_door() {
        for (drop, side) in [(1, -1.), (2, 1.)] {
            let x = side * NORTH_STAIR_X;
            let start = stairs(CENTER + pt(0., -125.), drop);
            assert_eq!(start.pos.x, CENTER.x + x);
            let on_stair = CENTER + pt(x, -STAIR_END + 4.);
            // If the player chose a different approach, stay on that stair.
            assert_eq!(
                stairs(on_stair, 3 - drop).pos,
                CENTER + pt(x, NORTH_LANDING_Z)
            );
            let landing = CENTER + pt(0., NORTH_LANDING_Z);
            assert_eq!(stairs(landing + pt(x, 0.), drop).pos, landing);
            assert_eq!(stairs(landing, drop).pos, approach::hub());
        }
    }
}
