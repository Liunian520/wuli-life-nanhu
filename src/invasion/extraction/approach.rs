//! Two routes from the Boxue arch to the library's north lobby. The ordinary
//! pursuit grid treats the whole podium as a wall, including both flights.
use super::{Vec2, boxue, library, pt};
use library::{
    APRON, CENTER, DECK, DOOR, NORTH_LANDING_Z, NORTH_STAIR_HALF, NORTH_STAIR_X, STAIR_END,
};

pub(super) const GOAL: Vec2 = Vec2::new(CENTER.x, CENTER.y - 15.);
const OFFSETS: [f32; 6] = [-1., -0.18, 0.38, -0.49, 0.07, 0.88];

pub(super) fn hub() -> Vec2 {
    CENTER + pt(0., -23.)
}

pub(super) fn stair_height(p: Vec2) -> Option<f32> {
    let q = p - CENTER;
    if (q.x.abs() - NORTH_STAIR_X).abs() > NORTH_STAIR_HALF || !(-STAIR_END..=-APRON).contains(&q.y)
    {
        return None;
    }
    // Match the actual nosings in library/houde/north.rs::side_flight.
    const STEPS: f32 = 36.;
    let tread = (q.y + STAIR_END) * STEPS / (STAIR_END - APRON);
    Some(tread.ceil().clamp(1., STEPS) * DECK / STEPS)
}

fn side(lane: usize) -> f32 {
    if lane == 0 { -1. } else { 1. }
}

pub(super) fn spawn(lane: usize, slot: usize) -> Vec2 {
    pt(
        side(lane) * (2.8 + 1.45 * OFFSETS[slot]),
        boxue::SCREEN_Z - 5.,
    )
}

pub(super) fn front(lane: usize) -> Vec2 {
    pt(side(lane) * 23., -130.)
}

pub(super) fn advance(
    pos: &mut Vec2,
    lane: usize,
    slot: usize,
    step: &mut usize,
    distance: f32,
) -> bool {
    let square = |x: f32, z| pt(side(lane) * x, z);
    let at = |x: f32, z| CENTER + square(x, z);
    let offset = OFFSETS[slot];
    let stair = NORTH_STAIR_X + 2. * offset;
    let landing = NORTH_LANDING_Z - 1.4 * offset;
    let doorway = 1.02 + 0.24 * offset;
    let path = [
        // The arch, circular lawn and flag court are centred on the square,
        // whereas the library is offset to the west. Stay inside the arch
        // until the curved wings are behind the runners.
        spawn(lane, slot),
        square(3. + 1.45 * offset, boxue::COURT - 33.),
        square(6. + 1.4 * offset, boxue::COURT - 22.),
        square(13.8 + 1.2 * offset, boxue::COURT - 10.),
        square(14.8 + 1.3 * offset, boxue::COURT + 2.),
        square(11. + offset, -226.),
        // Pass between the flag plinth and the two grass plots.
        square(5.15 + 0.7 * offset, -213.),
        square(5.15 + 0.7 * offset, -181.),
        front(lane) + square(1.5 * offset, 0.),
        square(26. + 1.5 * offset, -79.5),
        // Cross below the car park hedges before fanning out on the stairs.
        at(33. + 0.7 * offset, -library::ARRIVAL),
        at(stair, -STAIR_END - 2.8),
        at(stair, -APRON + 1.),
        at(NORTH_STAIR_X - 3., landing),
        at(6., landing),
        // Stay on opposite sides of the open glass doors until fully inside.
        at(doorway, -DOOR - 4.45),
        at(doorway, -DOOR + 2.55),
        at(1.9 + 0.9 * offset, -25.),
        GOAL,
    ];
    // Step is the index at the start of the current segment. A broadcast
    // can push a runner back across several corners, even from the goal.
    let back = distance < 0.;
    let mut left = distance.abs();
    while let Some(&next) = path.get(*step + usize::from(!back)) {
        let delta = next - *pos;
        let len = delta.length();
        if left < len {
            if left > 0. {
                *pos += delta * (left / len);
            }
            return false;
        }
        *pos = next;
        left -= len;
        if back {
            if *step == 0 {
                return false;
            }
            *step -= 1;
        } else {
            *step += 1;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_flights_and_all_ranks_clear_the_live_library() {
        let scene = crate::campus::world();
        let mut doors = library::Library {
            open: true,
            ..Default::default()
        };
        doors.step(1.);
        let mut panes = Vec::new();
        doors.contacts(&mut panes);
        let cover = super::super::barricades();
        const STRIDE: f32 = 0.18;
        // Pad the elite's footprint by half a sample, including at corners.
        let radius = crate::invasion::mini_walls::radius(true) + STRIDE * 0.5;
        let grid = crate::invasion::mini_walls::Grid::from_walls(&scene.walls);
        let check = |p: Vec2| {
            let h = super::super::floor(p);
            let on_square = p.y < CENTER.y - STAIR_END;
            if p.y < CENTER.y - STAIR_END - radius {
                assert!(crate::clear(grid.near(p), p, radius), "wall at {p:?}");
            }
            let mut supported = on_square && (h - boxue::grade(p)).abs() < 0.01;
            // At most two risers overlap the front of a 0.71 m footprint.
            let feet =
                h + if stair_height(p).is_some() || (p.y - CENTER.y + STAIR_END).abs() < radius {
                    0.3
                } else {
                    0.
                };
            for s in scene
                .contact_candidates(p)
                .chain(panes.iter().copied())
                .chain(cover)
            {
                supported |= (s.top - h).abs() < 0.005 && s.gap(p) < 0.002;
                assert!(
                    !s.overlaps(p, radius, feet, h + 2.1),
                    "{p:?} at {h} hits {s:?}"
                );
            }
            assert!(supported, "unsupported at {p:?}, height {h}");
            h
        };
        assert_eq!(check(hub()), DECK);
        assert_eq!(check(GOAL), DECK);
        for lane in 0..2 {
            assert_eq!(check(front(lane) + pt(side(lane) * 3.5, 0.)), 0.);
            for slot in 0..OFFSETS.len() {
                let mut pos = spawn(lane, slot);
                let mut step = 0;
                let mut prev = check(pos);
                let mut rises = 0;
                for _ in 0..2100 {
                    let done = advance(&mut pos, lane, slot, &mut step, STRIDE);
                    let h = check(pos);
                    assert!((h - prev).abs() < 0.16, "discontinuity at {pos:?}");
                    if stair_height(pos).is_some() && (h - prev).abs() > 0.01 {
                        assert!((h - prev - 0.15).abs() < 0.01, "{pos:?}: {prev} -> {h}");
                        rises += 1;
                    }
                    prev = h;
                    if done {
                        break;
                    }
                }
                assert_eq!(rises, 36);
                assert_eq!(pos, GOAL, "blocked lane {lane}, slot {slot}");
            }
        }
    }

    #[test]
    fn corners_preserve_travel_and_a_push_does_not_reset_the_route() {
        let mut a = spawn(0, 1);
        let mut b = a;
        let (mut i, mut j) = (0, 0);
        assert!(!advance(&mut a, 0, 1, &mut i, 79.));
        for _ in 0..316 {
            assert!(!advance(&mut b, 0, 1, &mut j, 0.25));
        }
        assert_eq!(i, j);
        assert!(a.distance(b) < 0.005);
        b.x += 0.2;
        let pushed = b;
        assert!(!advance(&mut b, 0, 1, &mut j, 0.1));
        assert!((pushed.distance(b) - 0.1).abs() < 0.0001);
        assert!(advance(&mut b, 0, 1, &mut j, 400.));
        assert_eq!(b, GOAL);
        assert!(advance(&mut b, 0, 1, &mut j, 0.));
    }

    #[test]
    fn broadcast_retraces_corners_and_stops_at_the_arch() {
        let start = spawn(1, 4);
        let mut pos = start;
        let mut step = 0;
        for distance in [0., 1.5, 135., 264., 300.] {
            assert!(!advance(&mut pos, 1, 4, &mut step, distance));
            let saved = pos;
            assert!(!advance(&mut pos, 1, 4, &mut step, -45.));
            assert!(!advance(&mut pos, 1, 4, &mut step, distance.min(45.)));
            assert!(pos.distance(saved) < 0.001);
            assert!(!advance(&mut pos, 1, 4, &mut step, -500.));
            assert_eq!((pos, step), (start, 0));
        }
        assert!(advance(&mut pos, 1, 4, &mut step, 500.));
        assert!(!advance(&mut pos, 1, 4, &mut step, -8.));
        assert!((pos.distance(GOAL) - 8.).abs() < 0.001);
    }
}
