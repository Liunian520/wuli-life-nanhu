//! The local inset shares the physical road traces and bands with the scene.
use super::*;

// Clip the centreline before drawing. Wide strokes stay inside the outer rim.
fn clip(a: Vec2, b: Vec2, radius: f32) -> Option<(Vec2, Vec2)> {
    let delta = b - a;
    let length = delta.length();
    if length < 0.001 {
        return None;
    }
    let unit = delta / length;
    let along = -a.dot(unit);
    let square = radius * radius - a.perp_dot(unit).powi(2);
    if square <= 0. {
        return None;
    }
    let span = square.sqrt();
    let enter = (along - span).max(0.);
    let exit = (along + span).min(length);
    (enter < exit).then(|| (a + unit * enter, a + unit * exit))
}

pub(crate) fn inset(g: &Game, scene: &Scene, font: &Font) {
    let radius = ((screen_height() - 265.) * 0.44).clamp(48., 91.);
    let center = pt(radius + 31., screen_height() - radius - 30.);
    let scale = radius / 68.;
    let rot = Vec2::from_angle(-g.face);
    let screen = |p| rot.rotate(p - g.p) * scale;
    draw_circle(center.x, center.y, radius + 5., c(0x112638));
    draw_circle(center.x, center.y, radius, c(0x294d48));

    let stroke = |a, b, width: f32, color| {
        if let Some((a, b)) = clip(screen(a), screen(b), radius - width * 0.45) {
            let (a, b) = (center + a, center + b);
            draw_line(a.x, a.y, b.x, b.y, width, c(color));
        }
    };
    for block in &scene.walls {
        if block.r.min_element() < 1.
            || block.r.max_element() < 4.
            || ((block.p - g.p).abs() - block.r).max_element() > 69.
        {
            continue;
        }
        let corners =
            [pt(-1., -1.), pt(1., -1.), pt(1., 1.), pt(-1., 1.)].map(|d| block.p + d * block.r);
        for i in 0..4 {
            stroke(corners[i], corners[(i + 1) % 4], 1.8, 0x65857b);
        }
    }
    for road in &scene.roads {
        if (road.a.min(road.b) - g.p).max_element() > 70.
            || (g.p - road.a.max(road.b)).max_element() > 70.
        {
            continue;
        }
        let main = road.width >= 7.;
        stroke(
            road.a,
            road.b,
            (road.width * scale).clamp(1., 18.),
            if main { 0x657e85 } else { 0x41645e },
        );
    }
    campus::dividers::runs(|a, b| stroke(a, b, 1.35, 0xece9d9));
    let [a, b] = campus::dividers::BED;
    for i in 0..16 {
        let p = a.lerp(b, i as f32 / 16.);
        let q = a.lerp(b, (i + 1) as f32 / 16.);
        stroke(
            p,
            q,
            (2. * campus::dividers::spread(p.x) * scale).max(1.),
            0x789546,
        );
    }
    for (p, d) in campus::crosswalks() {
        if p.distance_squared(g.p) < 70. * 70. {
            for i in -3..=3 {
                let at = p + d * (i as f32 * 0.27);
                let stripe = d.perp().normalize() * 2.1;
                stroke(at - stripe, at + stripe, 1., 0xcbd8d7);
            }
        }
    }
    let mut a = g.p;
    for &b in g.path.iter().skip(1) {
        stroke(a, b, 7., 0x15324b);
        stroke(a, b, 4., 0x54eed8);
        a = b;
    }
    let end = screen(a);
    if end.length() < radius - 6. {
        draw_circle_lines(center.x + end.x, center.y + end.y, 5., 2., c(GOLD));
    }
    for h in street::HUMPS {
        if h.p.distance_squared(g.p) > 75. * 75. {
            continue;
        }
        let d = dir(h.angle).perp() * (h.span * 0.5);
        stroke(h.p - d, h.p + d, 5., 0x1d2635);
        stroke(h.p - d, h.p + d, 2.7, 0xffc342);
    }
    draw_circle_lines(center.x, center.y, radius + 1., 2., c(0x87aea7));
    let north = center + rot.rotate(-Vec2::Y) * (radius - 11.);
    draw_circle(north.x, north.y, 10., c(INK));
    label(font, "北", north.x, north.y + 4., 12, WHITE, true);
    for (r, tint) in [(12., INK), (9., 0xffffff)] {
        draw_triangle(
            center - Vec2::Y * r * 1.25,
            center + pt(-0.84, 0.81) * r,
            center + pt(0.84, 0.81) * r,
            c(tint),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_map_clips_long_roads_and_rejects_distant_segments() {
        assert_eq!(
            clip(pt(-100., 0.), pt(100., 0.), 50.),
            Some((pt(-50., 0.), pt(50., 0.)))
        );
        assert!(clip(pt(55., 0.), pt(100., 0.), 50.).is_none());
        assert!(clip(pt(0., 51.), pt(100., 51.), 50.).is_none());
        assert!(clip(Vec2::ZERO, Vec2::ZERO, 50.).is_none());
    }
}
