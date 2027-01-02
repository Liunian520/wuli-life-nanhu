//! Procedural jump layer shared by the body, shoes and first-person camera.
//! Playback is tied to the ballistic contact, not to render frames.
use super::*;

#[derive(Default)]
pub(super) struct Jump {
    time: f32,
    lead: f32,
    pushed: bool,
    impact: f32,
    recovery: f32,
    plant: Vec2,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct AirPose {
    pub weight: f32,
    pub tuck: f32,
    pub absorb: f32,
    lead: f32,
    drive: f32,
    reach: f32,
    pub plant_delta: Vec2,
}

impl Jump {
    pub(super) fn launch(&mut self, phase: f32) {
        *self = Self {
            lead: -phase.cos().signum(),
            pushed: true,
            ..Default::default()
        };
    }
    pub(super) fn step(
        &mut self,
        dt: f32,
        phase: f32,
        clearance: f32,
        vy: f32,
        impact: f32,
        p: Vec2,
    ) -> AirPose {
        if clearance > 0. {
            self.impact = 0.;
            if self.time == 0. && !self.pushed {
                self.lead = -phase.cos().signum();
            }
            self.time += dt;
            // Use the positive root for the predicted time to ground. A lower
            // landing or a clipped jump automatically retimes leg extension.
            let contact = (vy + (vy * vy + 2. * GRAVITY * clearance).sqrt()) / GRAVITY;
            let reach = ease((0.28 - contact) / 0.25);
            let drive = if self.pushed {
                1. - ease((self.time - 0.07) / 0.28)
            } else {
                0.
            };
            let tuck = if self.pushed {
                (0.32 + 0.68 * ease(self.time / 0.26)) * (1. - reach)
            } else {
                0.42 * ease(self.time / 0.24) * (1. - reach)
            };
            return AirPose {
                lead: self.lead,
                weight: ease(self.time / 0.105),
                tuck,
                drive,
                reach,
                ..Default::default()
            };
        }
        if impact > 2.6 && self.time > 0. {
            self.plant = p;
            self.impact = (impact / 7.5).clamp(0.25, 1.);
            self.recovery = 0.;
        }
        self.time = 0.;
        self.pushed = false;
        if self.impact == 0. {
            return AirPose::default();
        }
        self.recovery += dt;
        let t = self.recovery;
        let weight = 1. - ease((t - 0.065) / 0.19);
        // The pelvis compresses AFTER contact, then the weight returns to gait.
        let absorb = self.impact * (0.2 + 0.8 * ease(t / 0.072)) * weight;
        if weight == 0. {
            self.impact = 0.;
        }
        AirPose {
            lead: self.lead,
            weight,
            absorb,
            plant_delta: (self.plant - p).clamp_length_max(0.245),
            reach: 1.,
            ..Default::default()
        }
    }
}

impl AirPose {
    pub fn ankle(self, side: f32) -> Vec3 {
        let lead = 0.5 + 0.5 * side * self.lead;
        vec3(
            side * (0.123 + 0.028 * self.tuck),
            0.096 + self.tuck * (0.16 + 0.185 * lead) + 0.07 * self.drive * (1. - lead),
            (1. - 2. * lead) * (0.075 + 0.16 * self.tuck) + 0.075 * self.drive,
        )
    }
    pub fn shoe(self, side: f32) -> f32 {
        -self.tuck * (0.37 - 0.23 * side * self.lead) - 0.18 * self.drive
    }
    pub fn hand(self, side: f32) -> Vec3 {
        let swing = -side * self.lead;
        vec3(
            side * (0.145 + 0.128 * self.reach),
            -0.26 + 0.14 * self.drive + 0.15 * self.tuck * swing - 0.105 * self.absorb,
            -0.18 - 0.34 * swing * (1. - self.reach) - 0.08 * self.reach,
        )
    }
    pub fn lean(self) -> f32 {
        -0.12 * self.tuck - 0.13 * self.drive - 0.32 * self.absorb
    }
    pub fn twist(self) -> f32 {
        -self.lead * (0.14 * self.tuck + 0.06 * self.drive)
    }
}
