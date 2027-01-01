//! Reverse grip only. The rising cut finishes at the left chest, so the
//! follow-up can drive straight out without replaying a ready pose.
use super::*;

const CUT: f32 = 0.50;
const STAB: f32 = 0.75;
const LINK: f32 = 0.18;
const RETURN: f32 = 0.16;

impl Pose {
    // Normalised time on the stab track. Contact spans the end of the
    // drive and the short stop on target, never the draw towards the chest.
    pub(in crate::invasion) const STAB_CONTACT: (f32, f32) = (0.42, 0.53);
    pub(in crate::invasion) const STAB_EXTENSION: f32 = 0.44;
}

#[derive(Default)]
pub(super) struct Combo {
    held: bool,
    queued: bool,
    rest: f32,
    victims: [Option<u32>; 2],
}

impl Combo {
    pub(super) fn chest(&self) -> f32 {
        let t = (self.rest / RETURN).min(1.);
        t * t * (3. - 2. * t)
    }

    pub(super) fn mark(&mut self, id: u32) {
        if let Some(slot) = self.victims.iter_mut().find(|v| v.is_none()) {
            *slot = Some(id);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sweep {
    stab: bool,
    victims: [Option<u32>; 2],
    lo: f32,
    hi: f32,
}

impl Sweep {
    pub(super) fn crosses_center(self, id: u32) -> bool {
        self.remaining() > 0
            && !self.victims.contains(&Some(id))
            && (self.stab || self.lo <= 0. && self.hi >= 0.)
    }

    pub(super) fn remaining(self) -> usize {
        let limit: usize = if self.stab { 1 } else { 2 };
        limit.saturating_sub(self.victims.iter().flatten().count())
    }

    // The visible body has a 0.65-radius belly in the hopping rig's local
    // coordinates. Test its near edge and apparent width, not its centre.
    pub(super) fn priority(self, f: &MiniFrog, delta: Vec2, face: Vec2, dist: f32) -> Option<f32> {
        let radius = f.scale() * 0.65 / f.stretch().sqrt();
        let forward = delta.dot(face);
        let lateral = face.perp_dot(delta);
        let reach = if self.stab { 2.62 } else { 2.38 };
        if forward < 0. || dist > reach + radius || self.victims.contains(&Some(f.id)) {
            return None;
        }
        if self.stab {
            // Prefer a target under the sight to an off-centre bystander.
            let off_axis = lateral.abs();
            let assist = off_axis > radius;
            return (off_axis <= radius + 0.15 + 0.10 * forward).then_some(if assist {
                reach + radius + dist
            } else {
                dist - radius
            });
        }
        let angle = lateral.atan2(forward);
        let margin = ((radius + 0.14) / dist.max(0.001)).min(1.).asin();
        (angle + margin >= self.lo && angle - margin <= self.hi).then_some(dist)
    }
}

impl Blade {
    pub(super) fn step_dagger(&mut self, dt: f32, input: Input, cd: &mut f32) -> Option<Sweep> {
        let combo = &mut self.combo;
        let pressed = input.fire && !combo.held;
        combo.held = input.fire;
        // Remember a tap during equip as well as during a cut. Switching
        // weapon discards the whole combo, including this one pending input.
        combo.queued |= pressed;
        if self.duration <= 0. && *cd <= 0. && (input.fire || combo.queued) {
            self.reverse = combo.rest > RETURN;
            self.duration = if self.reverse { STAB } else { CUT };
            self.phase = 0.;
            self.inspect = 0.;
            self.flip = 0.;
            self.heavy = false;
            combo.queued = false;
            combo.victims = [None; 2];
        } else if self.duration <= 0. {
            combo.rest = if self.inspect > 0. {
                0.
            } else {
                (combo.rest - dt).max(0.)
            };
            return None;
        }

        let old = self.phase;
        let new = (old + dt / self.duration).min(1.);
        let stab = self.reverse;
        let (start, end) = if stab {
            Pose::STAB_CONTACT
        } else {
            (0.37, 0.67)
        };
        // Keep the original pitch. Offset the sample starts so their peaks
        // coincide with the rising sweep and the point reaching the sight.
        let cue = if stab {
            Pose::STAB_EXTENSION - 0.132 / STAB
        } else {
            0.48 - 0.072 / CUT
        };
        if old < cue && new >= cue {
            self.sound = if stab { 5 } else { 4 };
        }
        self.phase = new;
        *cd = self.duration * (1. - new);
        if new >= 1. - 1e-6 {
            self.duration = 0.;
            self.phase = 0.;
            *cd = 0.;
            combo.rest = if stab { 0. } else { LINK + RETURN };
        }
        if new < start || old >= end {
            return None;
        }
        // Project right-to-left progression onto the ground. Include the
        // entire interval crossed this tick, even at low render rates.
        let angle = |t: f32| 1.10 - 2.20 * ((t - start) / (end - start)).clamp(0., 1.);
        let sweep = Sweep {
            stab,
            victims: combo.victims,
            lo: angle(new),
            hi: angle(old),
        };
        (sweep.remaining() > 0).then_some(sweep)
    }
}
