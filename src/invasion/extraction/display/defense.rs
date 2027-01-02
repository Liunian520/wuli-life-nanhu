//! The defense variant shares the gun, optics, inventory and reticle HUD.
use super::super::defense::{Defense, LOOT_WINDOW};
use super::*;
use library::{CENTER, NORTH_LANDING_Z, NORTH_STAIR_X, STAIR_END};

mod dots;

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
    // The first wave is a garrison, not a two-lane assault. Its default
    // runner lane must not turn an occupied reading room into a west alarm.
    if d.wave == 1 || d.counter {
        return status;
    }
    for f in actors.iter().filter(|f| f.hp > 0.) {
        // Both routes merge in the lobby. The assigned lane survives a push
        // back through the door and swap_remove after another frog dies.
        if let Some(lane) = d.lane(f.id) {
            status[lane] = status[lane].max(position(f.pos));
        }
    }
    status
}

// Fixed north-up overview. Cover both the Boxue arch and the reading room,
// even when the driver takes a shuttle outside the arena.
const EXTENT: Vec2 = vec2(160., 338.);
fn radar_point(p: Vec2) -> Vec2 {
    ((p + vec2(80., 301.)) / EXTENT).clamp(Vec2::ZERO, Vec2::ONE)
}

fn radar_size(height: f32, touch: bool) -> Vec2 {
    let mut h = ((height - 320.) * 0.66).clamp(112., 213.);
    if touch {
        // The defense toolbar starts at 39% in touch.css. Reserve the
        // top margin, footer (wave + control), shadow and a gap.
        h = h.min(height * 0.39 - 84.);
    }
    pt((h * 0.82).max(148.), h)
}

fn radar_heading(forward: Vec2, span: Vec2) -> Vec2 {
    // Apply the map's non-uniform scale before normalizing. Clamping a
    // second point near the edge would incorrectly rotate the arrow.
    (forward * span / EXTENT).normalize_or(Vec2::NEG_Y)
}
fn radar(ui: &Hud<'_>, r: &Raid, d: &Defense, forward: Vec2, alive: usize) -> (f32, f32) {
    let l = ui.layout;
    let k = l.k;
    let size = radar_size(l.h, controls::touch_screen());
    let (w, h) = (size.x, size.y);
    let span = size - Vec2::splat(20.);
    let pos = |p: Vec2| pt(28., 28.) + radar_point(p) * span;
    panel(ui, 18., 18., w, h + 53.);
    ui.tile(23., 23., w - 10., h - 10., 4., c(0x152d40));
    let area = |a: Vec2, b: Vec2, color: u32| {
        let p = pos(a);
        let span = pos(b) - p;
        ui.tile(p.x, p.y, span.x, span.y, 0., c(color));
    };
    area(pt(-64., -287.), pt(64., -215.), 0x30495c);
    area(pt(-46., -277.), pt(46., -205.), 0x14293c);
    area(pt(-50., -209.), pt(50., -66.), 0x203e50);
    for side in [-1., 1.] {
        let x = side * 60.;
        area(pt(x - 7., -194.), pt(x + 7., -80.), 0x255053);
    }
    area(
        CENTER + pt(-56., -library::APRON),
        CENTER + pt(56., 26.),
        0x345369,
    );
    let status = flank_status(d, &r.mini_frogs);
    for (lane, state) in status.into_iter().enumerate() {
        let x = CENTER.x
            + if lane == 0 {
                -NORTH_STAIR_X
            } else {
                NORTH_STAIR_X
            };
        let stair = pos(pt(x, CENTER.y - STAIR_END));
        for i in 0..3 {
            ui.tile(
                stair.x - 6.,
                stair.y + i as f32 * 2.6,
                12.,
                1.5,
                0.,
                c(if state >= Flank::Stairs { SUN } else { SKY }),
            );
        }
    }
    let gate = pos(CENTER + pt(0., -library::DOOR));
    ui.tile(gate.x - 13., gate.y - 1., 26., 3., 0., c(MINT));
    for wall in d.field.footprints() {
        let p = pos(wall.p);
        ui.tile(p.x - 2., p.y - 1., 4., 2., 0., tint(PAPER, 0.26));
    }
    if let Some((lane, seconds)) = d.next_flank(alive) {
        let p = pos(pt(if lane == 0 { -54. } else { 54. }, -253.));
        ui.center(&format!("{seconds}s"), p.x, p.y + 4., 13., SUN, 36.);
    }
    let p = pos(r.player) * k;
    dots::markers(r, d, pos, p, k);
    let v = radar_heading(forward, span) * k;
    let wing = v.perp() * 5.;
    draw_triangle(p + v * 9., p - v * 5. + wing, p - v * 5. - wing, c(MINT));
    (w, h)
}

pub(super) fn target(r: &Raid, d: &Defense) -> Target {
    if d.counter
        && let Some(f) = r.mini_frogs.iter().find(|f| d.troop(f.id) == Troop::Boss)
    {
        return guide(f.pos, "奶蛙之母");
    }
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
        mark.name = if hall::inside(f.pos) {
            "馆内奶蛙"
        } else {
            "广场奶蛙"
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

pub(super) fn hud(
    r: &Raid,
    ui: &Hud<'_>,
    run: &Sortie,
    d: &Defense,
    cart_prompt: bool,
    forward: Vec2,
) {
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
    let (w, h) = radar(ui, r, d, forward, alive);
    let label = if d.counter {
        "反攻主楼"
    } else if d.loot_time > 0. {
        "本波已守住"
    } else if wave == 1 {
        "空降夺馆"
    } else {
        "守卫图书馆"
    };
    ui.line(label, pt(29., h + 36.), 15., PAPER, w - 81., false);
    ui.center(&format!("第 {wave} 波"), w - 21., h + 36., 14., color, 62.);
    quarters(ui, 29., h + 48., w - 68., hp / 100., color);
    ui.center(
        &format!("{:.0}%", hp.ceil()),
        w - 13.,
        h + 57.,
        14.,
        color,
        42.,
    );
    let right = l.w - 198.;
    panel(ui, right, 18., 180., panel_height(wave));
    ui.tile(right + 13., 55., 154., 1., 0., tint(SKY, 0.22));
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
        let mut text = format!("移动拾包 10 米   {:.0} 秒", d.loot_time.ceil());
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
    if let Some((cue, seconds, meter)) = d.roof_panel() {
        let y = if capture > 0. || sniper || d.leader_panel(&r.mini_frogs, r.player).is_some() {
            164.
        } else {
            113.
        };
        let left = mid - width * 0.5;
        let line = if seconds > 0. {
            format!("{cue}   {seconds:.1}s")
        } else {
            cue.to_owned()
        };
        ui.tile(left, y, width, 35., 9., tint(NIGHT, 0.94));
        ui.center(&line, mid, y + 20., 15., SUN, width - 16.);
        ui.meter(left + 10., y + 25., width - 20., 4., meter, SUN);
    }
    if capture > 0. || sniper {
        let text = if sniper {
            "狙击蓄力   /   横移躲避".to_owned()
        } else {
            format!("正在夺馆    {:.0}%", capture * 100.)
        };
        ui.tile(mid - 129., 116., 258., 32., 9., tint(0x771f25, 0.94));
        ui.center(&text, mid, 138., 17., PAPER, 234.);
    } else if let Some((name, effect, health, guard, broken)) =
        d.leader_panel(&r.mini_frogs, r.player)
    {
        let left = mid - width * 0.5;
        ui.tile(left, 113., width, 46., 9., tint(NIGHT, 0.94));
        ui.center(
            &format!("{name}   /   {effect}"),
            mid,
            132.,
            15.,
            if broken { SUN } else { PAPER },
            width - 16.,
        );
        ui.meter(left + 10., 138., width - 20., 6., health, CORAL);
        ui.meter(
            left + 10.,
            148.,
            width - 20.,
            4.,
            guard,
            if broken { SUN } else { MINT },
        );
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
    }
    if d.wave > 1 && d.speaker() > 0 && !cart_prompt {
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
        panel(ui, mid - 83., y, 166., 47.);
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
fn route(mid: Vec2, k: f32, lane: usize, defense: &Defense) {
    let path = defense.flow_preview(lane, 0);
    let mut advance = 0.;
    for segment in path.windows(2) {
        let [a, b] = [segment[0], segment[1]].map(|pos| mid + pos * k);
        draw_line(a.x, a.y, b.x, b.y, 5., tint(NIGHT, 0.72));
        draw_line(a.x, a.y, b.x, b.y, 2.7, c(CORAL));
        advance += segment[0].distance(segment[1]);
        if advance >= 26. {
            advance = 0.;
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
    }
}

pub(super) fn map(r: &Raid, mid: Vec2, k: f32, d: &Defense, loot: &[Loot]) {
    for lane in 0..2 {
        route(mid, k, lane, d);
    }
    for wall in d.field.footprints() {
        let p = mid + wall.p * k;
        let r = (wall.radius * k).max(Vec2::splat(0.9));
        draw_rectangle(
            p.x - r.x,
            p.y - r.y,
            2. * r.x,
            2. * r.y,
            tint(if wall.top > 3.5 { 0x67c9ee } else { 0xf29e41 }, 0.85),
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
    fn garrison_markers_never_trigger_stair_alerts_across_all_six_starts() {
        let scene = crate::campus::world();
        for relaxed in [false, true] {
            for drop in 0..crate::invasion::DROP_NAMES.len() {
                let mut game = Game::default();
                game.start_guard(drop, relaxed);
                game.step_insertion(0., &scene, true);
                let r = &game.raid;
                let d = r.sortie.as_ref().unwrap().defense.as_ref().unwrap();
                assert_eq!(d.wave, 1);
                assert!(
                    r.mini_frogs
                        .iter()
                        .any(|f| f.hp > 0. && hall::inside(f.pos))
                );
                assert_eq!(flank_status(d, &r.mini_frogs), [Flank::Clear; 2]);
            }
        }
    }

    #[test]
    fn heading_tracks_projected_targets_and_touch_toolbar_clears_footer() {
        for height in [400., 492., 600., 670., 860., 1200.] {
            for touch in [true, false] {
                let size = radar_size(height, touch);
                if touch {
                    assert!(18. + size.y + 53. + 2. < 0.39 * height);
                }
                let span = size - Vec2::splat(20.);
                let origin = pt(0., -120.);
                for deg in 0..360 {
                    let f = Vec2::from_angle((deg as f32).to_radians());
                    let target = (radar_point(origin + f * 40.) - radar_point(origin)) * span;
                    assert!((radar_heading(f, span) - target.normalize()).length() < 0.00001);
                }
            }
        }
    }

    #[test]
    fn radar_keeps_arch_stairs_and_library_in_order() {
        let spawn = radar_point(approach::spawn(0, 0));
        let west = radar_point(CENTER + pt(-NORTH_STAIR_X, -STAIR_END));
        let east = radar_point(CENTER + pt(NORTH_STAIR_X, -STAIR_END));
        assert!(spawn.y > 0. && spawn.y < west.y && west.x < east.x);
        assert!(east.y < radar_point(approach::GOAL).y);
        assert_eq!(radar_point(pt(-900., 800.)), Vec2::Y);
    }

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
