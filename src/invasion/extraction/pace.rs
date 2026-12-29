//! Movement costs use the actual item in hand, independent of cosmetic finish.
//! Neither the run blend nor the gait is fed into the gameplay aim ray.
use super::*;

use crate::armory::{BLADE_PACE, gun_pace};
impl Raid {
    pub(crate) fn carry_pace(&self) -> f32 {
        if !self.extracting() {
            return 1.;
        }
        if self.blade_active() {
            return BLADE_PACE;
        }
        self.equipped_firearm
            .and_then(|k| self.gun_id(k))
            .map_or(1., gun_pace)
    }
    pub(super) fn step_running(&mut self, dt: f32, input: Input) {
        let block = input.fire
            || input.ads
            || input.inspect
            || input.reload
            || self.ads_held
            || self.muzzle_flash > 0.
            || self.magazine.reloading()
            || self.inspection() > 0.
            || self.cycling_bolt()
            || self.mantle.is_some()
            || self.player_in_vehicle;
        let target = if block || self.player_airborne {
            0.
        } else {
            crate::traversal::ease((self.speed / self.carry_pace() - 6.2) / 1.9)
        };
        let r = &mut self.sortie.as_mut().unwrap().running;
        let rate = if target > *r {
            12.
        } else if block {
            35.
        } else {
            17.
        };
        *r += (target - *r) * (1. - (-dt * rate).exp());
    }
    pub(in crate::invasion) fn run_pose(&self) -> f32 {
        let Some(s) = self.sortie.as_ref() else {
            return 0.;
        };
        if self.mantle.is_some() || self.muzzle_flash > 0. {
            return 0.;
        }
        let blend = if self.blade_active() {
            let b = self.blade_pose().unwrap();
            if b.phase > 0. {
                return 0.;
            }
            1. - crate::traversal::ease(b.flourish.shift.length() / 0.085)
        } else {
            (1. - self.ads).powi(2)
        };
        blend * s.running * crate::traversal::ease((self.equip_anim - 0.4) / 0.6)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_returns_to_ready_without_moving_the_sight() {
        let mut g = Game::default();
        assert_eq!(g.raid.carry_pace(), 1.);
        g.deploy_defense(0);
        let r = &mut g.raid;
        let before = r.aim_ray();
        r.speed = 9.55;
        for _ in 0..32 {
            r.step_running(1. / 60., Input::default());
        }
        assert!(r.run_pose() > 0.97);
        assert_eq!(r.aim_ray(), before);
        r.ads = 1.;
        assert_eq!(r.run_pose(), 0.);
        r.ads = 0.;
        r.select_sortie_weapon(Some(2), false);
        assert!(
            r.carry_pace()
                > (0..crate::armory::GUNS.len())
                    .map(gun_pace)
                    .fold(0., f32::max)
        );
        assert!(
            gun_pace(1) > gun_pace(12)
                && gun_pace(12) > gun_pace(23)
                && gun_pace(23) > gun_pace(31)
        );
    }
}
