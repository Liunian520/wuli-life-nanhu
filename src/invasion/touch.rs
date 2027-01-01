use super::FirearmKind;

// Ammo in the magazine is part of the game's existing total, not extra ammo.
// Only actual shots advance the counter, so a rejected tap costs nothing.
#[derive(Default)]
pub(super) struct Magazine {
    used: [u16; FirearmKind::COUNT],
    limits: [u16; FirearmKind::COUNT],
    pending: Option<(FirearmKind, f32)>,
}

impl Magazine {
    pub(super) fn set_capacity(&mut self, kind: FirearmKind, size: u16) {
        self.limits[kind.index()] = size;
        self.used[kind.index()] = 0;
    }
    fn capacity(&self, kind: FirearmKind) -> u16 {
        let override_size = self.limits[kind.index()];
        if override_size > 0 {
            return override_size;
        }
        [30, 40, 8, 5, 60, 4, 1, 40][kind.index()]
    }

    pub(super) fn counts(&self, kind: FirearmKind, total: u16) -> (u16, u16) {
        let loaded = (self.capacity(kind) - self.used[kind.index()]).min(total);
        (loaded, total - loaded)
    }

    // A new reserve must not fill a partially loaded or empty magazine.
    pub(super) fn preserve_loaded(&mut self, kind: FirearmKind, total: u16) {
        let (loaded, _) = self.counts(kind, total);
        self.used[kind.index()] = self.capacity(kind) - loaded;
    }

    pub(super) fn reloading(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn reload_remaining(&self) -> Option<f32> {
        self.pending.map(|(_, remaining)| remaining)
    }
    pub(super) fn spent(&mut self, kind: FirearmKind) {
        let limit = self.capacity(kind);
        let used = &mut self.used[kind.index()];
        *used = (*used + 1).min(limit);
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
        if reserve > 0 && (loaded == 0 || reload && loaded < self.capacity(kind)) {
            self.pending = Some((kind, 0.9));
            return false;
        }
        loaded > 0
    }
}

#[cfg(target_arch = "wasm32")]
impl super::Raid {
    pub(crate) fn touch_flags(&self) -> i32 {
        // The weapon, vehicle and ammo fields occupy the entire flag word.
        crate::controls::nanhu_touch(if self.scavenging() { -12 } else { -13 });
        // A finished round only needs the result controls. Bit 9 now gates retry.
        // For solo runs bits 4/5 identify defense and inventory mode, including results.
        let solo = (i32::from(self.defending()) << 4) | (i32::from(self.extracting()) << 5);
        if self.finished() {
            return 64 | solo | 256 | (i32::from(!self.restart_ready()) << 9);
        }
        let mut flags = 64
            | solo
            | (i32::from(self.ads_toggled) << 7)
            | (i32::from(self.magazine.pending.is_some()) << 9)
            | (i32::from(if self.extracting() {
                self.dropping()
            } else {
                self.time < super::INTRO
            }) << 30);
        #[link(wasm_import_module = "env")]
        unsafe extern "C" {
            safe fn nanhu_solo_item(ptr: *const u8, len: usize, reserve: f64);
        }
        if let Some(kind) = self.equipped_firearm {
            let (loaded, reserve) = self.round_counts(kind);
            if let Some(id) = self.gun_id(kind) {
                let name = crate::armory::GUNS[id].name;
                nanhu_solo_item(name.as_ptr(), name.len(), reserve as f64);
            }
            flags |= ((kind.index() as i32 + 1) << 10)
                | (i32::from(loaded) << 14)
                | ((reserve.min(255) as i32) << 22);
        }
        if let Some(blade) = self.blade_pose() {
            let name = crate::armory::KNIVES[usize::from(blade.kind)];
            nanhu_solo_item(name.as_ptr(), name.len(), 0.);
            flags |= (9 << 10) | (i32::from(blade.kind) << 14);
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
