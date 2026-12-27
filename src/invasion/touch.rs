use super::FirearmKind;

// Ammo in the magazine is part of the game's existing total, not extra ammo.
// Only actual shots advance the counter, so a rejected tap costs nothing.
#[derive(Default)]
pub(super) struct Magazine {
    used: [u16; FirearmKind::COUNT],
    pending: Option<(FirearmKind, f32)>,
}

impl Magazine {
    fn capacity(kind: FirearmKind) -> u16 {
        [30, 40, 8, 5, 60, 4, 1, 40][kind.index()]
    }

    fn counts(&self, kind: FirearmKind, total: u16) -> (u16, u16) {
        let loaded = (Self::capacity(kind) - self.used[kind.index()]).min(total);
        (loaded, total - loaded)
    }

    pub(super) fn spent(&mut self, kind: FirearmKind) {
        let used = &mut self.used[kind.index()];
        *used = (*used + 1).min(Self::capacity(kind));
    }

    pub(super) fn advance(
        &mut self,
        equipped: Option<FirearmKind>,
        total: u16,
        dt: f32,
        reload: bool,
    ) -> bool {
        if let Some((kind, remaining)) = self.pending.take()
            && equipped == Some(kind)
        {
            if remaining > dt {
                self.pending = Some((kind, remaining - dt));
                return false;
            }
            self.used[kind.index()] = 0;
        }
        let Some(kind) = equipped else { return true };
        let (loaded, reserve) = self.counts(kind, total);
        if reserve > 0 && (loaded == 0 || reload && loaded < Self::capacity(kind)) {
            self.pending = Some((kind, 0.9));
            return false;
        }
        loaded > 0
    }
}

#[cfg(target_arch = "wasm32")]
impl super::Raid {
    pub(crate) fn touch_flags(&self) -> i32 {
        let mut flags = 64
            | (i32::from(self.ads_toggled) << 7)
            | (i32::from(self.finished()) << 8)
            | (i32::from(self.magazine.pending.is_some()) << 9)
            | (i32::from(self.time < super::INTRO) << 30);
        if let Some(kind) = self.equipped_firearm {
            let (loaded, reserve) = self.magazine.counts(kind, self.ammo[kind.index()]);
            flags |= ((kind.index() as i32 + 1) << 10)
                | (i32::from(loaded) << 14)
                | (i32::from(reserve.min(255)) << 22);
        }
        flags
    }
}

#[cfg(test)]
mod tests {
    use super::{FirearmKind::*, Magazine};

    #[test]
    fn reload_preserves_total_and_cancels_on_switch() {
        let mut m = Magazine::default();
        let rifle = Some(AssaultRifle);
        assert!(m.advance(rifle, 90, 0., true));
        m.spent(AssaultRifle);
        assert_eq!(m.counts(AssaultRifle, 89), (29, 60));
        assert!(!m.advance(rifle, 89, 0., true));
        assert!(!m.advance(rifle, 89, 0.4, false));
        assert!(m.advance(None, 0, 0., false));
        assert_eq!(m.counts(AssaultRifle, 89), (29, 60));
        assert!(!m.advance(rifle, 89, 0., true));
        assert!(m.advance(rifle, 89, 1., false));
        assert_eq!(m.counts(AssaultRifle, 89), (30, 59));
    }

    #[test]
    fn automatic_reload_uses_only_remaining_rounds() {
        let mut m = Magazine::default();
        for _ in 0..5 {
            m.spent(SniperRifle);
        }
        assert!(!m.advance(Some(SniperRifle), 3, 0., false));
        assert!(m.advance(Some(SniperRifle), 3, 1., false));
        assert_eq!(m.counts(SniperRifle, 3), (3, 0));
        assert!(m.advance(Some(SniperRifle), 3, 0., true));
        assert!(!m.advance(Some(SniperRifle), 0, 0., true));
    }
}
