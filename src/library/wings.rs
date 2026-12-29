//! The central bay reaches the doors. The reading wings stop short of
//! the columned exterior walkways and sit below the original upper storeys.
use super::*;

const END: f32 = 32.14;
const INNER: f32 = 15.5;
pub(crate) fn inside(q: Vec2) -> bool {
    let q = q.abs();
    (q.x < INNER && q.y < DOOR + 0.05) || (q.x < WING_EDGE && q.y < END)
}
