use super::{FirearmKind, reload::ReloadMotion};
use crate::music::GunCue;

struct Pending {
    kind: FirearmKind,
    // Ordinary mobile Invasion uses a reload delay but no armory model.
    motion: Option<ReloadMotion>,
    elapsed: f64,
    cursor: usize,
}

// Ammo in the magazine is part of the game's existing total, not extra ammo.
// Only actual shots advance the counter, so a rejected tap costs nothing.
#[derive(Default)]
pub(super) struct Magazine {
    used: [u16; FirearmKind::COUNT],
    guns: [Option<usize>; FirearmKind::COUNT],
    pending: Option<Pending>,
    sounds: [Option<(usize, GunCue, f32)>; 11],
}

impl Magazine {
    pub(super) fn set_gun(&mut self, kind: FirearmKind, id: usize) {
        self.guns[kind.index()] = Some(id);
        self.used[kind.index()] = 0;
    }
    fn capacity(&self, kind: FirearmKind) -> u16 {
        if let Some(id) = self.guns[kind.index()] {
            return crate::armory::GUNS[id].mag;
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
    pub(super) fn motion(&self) -> Option<ReloadMotion> {
        self.pending.as_ref()?.motion
    }
    pub(super) fn take_sounds(&mut self) -> impl Iterator<Item = (usize, GunCue, f32)> + use<> {
        std::mem::take(&mut self.sounds).into_iter().flatten()
    }
    pub(super) fn cancel(&mut self) {
        self.pending = None;
        self.sounds.fill(None);
    }

    // Start the empty reload on the shot tick. Late supplies and old saves
    // use advance() instead, so an empty gun never invents a spent casing.
    pub(super) fn after_shot(&mut self, kind: FirearmKind, total: u16) -> bool {
        if total == 0 || self.counts(kind, total).0 != 0 {
            return false;
        }
        self.advance(Some(kind), total, 0., false);
        if let Some(m) = self.pending.as_mut().and_then(|p| p.motion.as_mut()) {
            m.casing = m.id == 31;
        }
        true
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
        let Some(kind) = equipped else {
            self.cancel();
            return true;
        };
        if self.pending.as_ref().is_some_and(|p| p.kind != kind) {
            self.cancel();
        }
        let (loaded, reserve) = self.counts(kind, total);
        let mut step = dt;
        if self.pending.is_none()
            && reserve > 0
            && (loaded == 0 || reload && loaded < self.capacity(kind))
        {
            let motion = self.guns[kind.index()].map(|id| {
                let mut m = ReloadMotion::new(id, loaded == 0);
                m.casing = false;
                m
            });
            self.sounds.fill(None);
            self.pending = Some(Pending {
                kind,
                motion,
                elapsed: 0.,
                cursor: 0,
            });
            // dt elapsed before this input was accepted.
            step = 0.;
        }
        let Some(p) = &mut self.pending else {
            return loaded > 0;
        };
        p.elapsed += f64::from(step);
        let elapsed = p.elapsed as f32;
        let duration = if let Some(m) = &mut p.motion {
            m.elapsed = elapsed.min(m.duration);
            for (at, cue) in m.events().skip(p.cursor) {
                if elapsed + 1e-6 < at {
                    break;
                }
                self.sounds[p.cursor] = Some((m.id, cue, (elapsed - at).max(0.)));
                p.cursor += 1;
            }
            m.duration
        } else {
            0.9
        };
        if elapsed + 1e-6 < duration {
            return false;
        }
        self.pending = None;
        self.used[kind.index()] = 0;
        total > 0
    }
}

#[cfg(target_arch = "wasm32")]
impl super::Raid {
    pub(crate) fn touch_flags(&self) -> i32 {
        // The weapon, vehicle and ammo fields occupy the entire flag word.
        // -12 is notices, -13/-14 swimming, -15 the fitting room.
        crate::controls::nanhu_touch(if self.scavenging() { -16 } else { -17 });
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
            safe fn nanhu_solo_item(ptr: *const u8, len: usize, reserve: f64, capacity: u32);
        }
        if let Some(kind) = self.equipped_firearm {
            let (loaded, reserve) = self.round_counts(kind);
            if let Some(id) = self.gun_id(kind) {
                let name = crate::armory::GUNS[id].name;
                nanhu_solo_item(
                    name.as_ptr(),
                    name.len(),
                    reserve as f64,
                    u32::from(self.magazine.capacity(kind)),
                );
            }
            flags |= ((kind.index() as i32 + 1) << 10)
                | (i32::from(loaded) << 14)
                | ((reserve.min(255) as i32) << 22);
        }
        if let Some(blade) = self.blade_pose() {
            let name = crate::armory::KNIVES[usize::from(blade.kind)];
            nanhu_solo_item(name.as_ptr(), name.len(), 0., 0);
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
