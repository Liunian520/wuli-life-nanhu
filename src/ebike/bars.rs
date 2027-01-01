//! Geometry in the handlebar frame. +X points to the rider's right, +Z
//! points back towards the rider and the origin is between the two grips.
use super::*;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) enum Bars {
    #[default]
    Personal,
    Tower,
    Pedal,
    Board,
}

impl Bars {
    pub fn for_game(g: &Game) -> Self {
        if g.view_vehicle() == Some(VehicleKind::Scooter) {
            Self::Board
        } else {
            match g.borrowed {
                Some(bike) if bike.pedal() => Self::Pedal,
                Some(_) => Self::Tower,
                None => Self::Personal,
            }
        }
    }

    pub fn center(self) -> Vec3 {
        if self == Self::Board {
            vec3(0., 1.24, -0.56)
        } else {
            vec3(0., GRIP_HEIGHT, -REACH)
        }
    }

    pub fn angle(self, wheel: &street::Suspension) -> f32 {
        if self == Self::Board {
            wheel.steer
        } else {
            wheel.bars()
        }
    }

    // Never inherit the last mesh's transform. In particular, parked
    // and borrowed cycles restore the scene origin after drawing.
    pub fn attach(self, s: &mut Scene, g: &Game, y: f32) {
        let center = self.center();
        s.origin = xyz(g.p - dir(g.face) * center.z, y + center.y);
        s.yaw = g.face + self.angle(&g.suspension);
    }

    pub fn grip(self, side: f32) -> Vec3 {
        let span = match self {
            Self::Personal => 0.293,
            Self::Tower => 0.278,
            Self::Pedal => 0.270,
            Self::Board => 0.277,
        };
        Vec3::X * (side * span)
    }

    pub fn twist(self, side: f32, wheel: &street::Suspension) -> f32 {
        if matches!(self, Self::Personal | Self::Tower) && side > 0. {
            wheel.throttle.clamp(0., 1.) * 0.20 * (1. - wheel.lever)
        } else {
            0.
        }
    }

    // Hinge, shoulder and rounded tip of each blade. Both the metal
    // blade and the index/middle fingertips sample this same path.
    pub fn lever(self, side: f32, squeeze: f32) -> [Vec3; 3] {
        let k = squeeze.clamp(0., 1.);
        let points = match self {
            Self::Personal => [
                vec3(0.205, 0., -0.058),
                vec3(0.256, 0.005, -0.089 + k * 0.025),
                vec3(0.365, 0., -0.063 + k * 0.036),
            ],
            Self::Board => {
                let a = vec3(0.184, -0.010, -0.038);
                let b = vec3(0.302, -0.018, -0.074 + k * 0.032);
                [a, a.lerp(b, 0.45), b]
            }
            Self::Tower | Self::Pedal => {
                let pivot = vec3(0.206, -0.007, -0.047);
                // Take up the free travel as the two fingers open, before
                // rotating the blade about its fixed hinge.
                let pull = traversal::ease((k - 0.35) / 0.65);
                let rot = Quat::from_rotation_y(-0.235 * pull);
                [
                    pivot,
                    pivot + rot * vec3(0.037, -0.003, -0.025),
                    pivot + rot * vec3(0.122, -0.014, -0.030),
                ]
            }
        };
        points.map(|p| p * vec3(side, 1., 1.))
    }

    pub fn finger_stop(self, side: f32, x: f32, squeeze: f32) -> Vec3 {
        let [a, b, c] = self.lever(side, squeeze);
        let (lo, hi) = if x.abs() < b.x.abs() { (a, b) } else { (b, c) };
        lo.lerp(hi, ((x - lo.x) / (hi.x - lo.x)).clamp(0., 1.))
    }
}
