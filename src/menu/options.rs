use super::*;

// One versioned settings word, independent of the medal and lap records.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Options {
    volume: u8,
    track: u8,
    muted: bool,
    sensitivity: u8,
    first: bool,
    free: bool,
    calm: bool,
    lite: bool,
    fps_index: u8,
}

impl Options {
    fn read(g: &Game, controls: &controls::Controls, music: &music::Music) -> Self {
        let (volume, muted) = music.level();
        Self {
            volume,
            track: music.track(),
            muted,
            sensitivity: (10. * controls.sensitivity).round() as u8,
            first: if g.race.active {
                g.race.previous_view
            } else {
                g.first_person
            },
            free: g.chase.free,
            calm: g.calm,
            lite: g.lite,
            fps_index: g.fps_index,
        }
    }
    fn apply(self, g: &mut Game, controls: &mut controls::Controls, music: &mut music::Music) {
        controls.sensitivity = self.sensitivity as f32 / 10.;
        music.set_level(self.volume, self.muted);
        music.set_track(self.track);
        if g.race.active {
            g.race.previous_view = self.first;
        } else if self.first != g.first_person {
            g.first_person = self.first;
            g.bird = false;
            g.head_pitch = 0.;
            g.suspension.center_steering();
            if self.first && (g.bike || g.driving) {
                g.yaw = g.face;
            }
        }
        g.calm = self.calm;
        g.lite = self.lite;
        g.fps_index = self.fps_index;
        #[cfg(target_arch = "wasm32")]
        frame_pacing::set_cap(self.fps_index);
        g.chase.free = self.free;
        g.chase.reset();
    }
    fn pack(self) -> u32 {
        u32::from(self.volume)
            | (u32::from(self.sensitivity) << 5)
            | (u32::from(self.muted) << 10)
            | (u32::from(self.first) << 11)
            | (u32::from(self.free) << 12)
            | (u32::from(self.calm) << 13)
            | (u32::from(self.lite) << 14)
            | (u32::from(self.track & 1) << 15)
            | (u32::from(self.fps_index) << 16)
    }
    fn unpack(n: u32) -> Option<Self> {
        let volume = (n & 31) as u8;
        let sensitivity = ((n >> 5) & 31) as u8;
        let flag = |mask| n & mask != 0;
        if n >= 1 << 18 || !(1..=30).contains(&volume) || !(3..=20).contains(&sensitivity) {
            return None;
        }
        Some(Self {
            volume,
            sensitivity,
            track: u8::from(flag(32768)),
            muted: flag(1024),
            first: flag(2048),
            free: flag(4096),
            calm: flag(8192),
            lite: flag(16384),
            fps_index: (n >> 16) as u8,
        })
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_preferences(value: i32) -> i32;
    safe fn nanhu_storage_changes(ready: u32) -> u32;
}
#[cfg(not(target_arch = "wasm32"))]
fn path() -> Option<std::path::PathBuf> {
    crate::persistence::data_path("settings-v1.txt")
}
fn load() -> Option<Options> {
    #[cfg(target_arch = "wasm32")]
    let raw = unsafe { nanhu_preferences(-1) as u32 };
    #[cfg(not(target_arch = "wasm32"))]
    let raw = std::fs::read_to_string(path()?).ok()?.trim().parse().ok()?;
    Options::unpack(raw)
}
fn save(options: Options) -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        nanhu_preferences(options.pack() as i32) > 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(p) = path() else {
            return false;
        };
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::create_dir_all(p.parent().unwrap())
            .and_then(|_| std::fs::write(&tmp, options.pack().to_string()))
            .and_then(|_| std::fs::rename(tmp, p))
            .is_ok()
    }
}

impl Menu {
    pub(crate) fn load_preferences(
        &mut self,
        g: &mut Game,
        controls: &mut controls::Controls,
        music: &mut music::Music,
    ) {
        g.look = appearance::Look::load().unwrap_or_default();
        self.defaults = Options::read(g, controls, music);
        let options = load().unwrap_or(self.defaults);
        self.saved = SaveState::new(options);
        options.apply(g, controls, music);
    }
    // Consume cross-tab notifications at a frame boundary. Never replace a
    // pending local edit, or feed a remote change back into the writer.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn sync_tabs(
        &mut self,
        g: &mut Game,
        controls: &mut controls::Controls,
        music: &mut music::Music,
        records: &mut SaveState<[u32; 3]>,
    ) {
        let settings_ready = self.slider.is_none() && !self.saved.pending();
        let ready = u32::from(settings_ready) | (u32::from(!records.pending()) << 1);
        let changes = nanhu_storage_changes(ready);
        if changes & 1 != 0
            && let Some(options) = load()
        {
            if options != Options::read(g, controls, music) {
                options.apply(g, controls, music);
            }
            self.saved = SaveState::new(options);
        }
        if changes & 2 != 0 {
            *records = SaveState::new(g.load_records());
        }
    }
    pub(crate) fn sync(&mut self, g: &Game, controls: &controls::Controls, music: &music::Music) {
        if self.slider.is_none() {
            let mut options = Options::read(g, controls, music);
            options.first = g.roam_view();
            self.saved.sync(options, get_time(), save);
        }
    }
    pub(super) fn adjust(
        &self,
        n: usize,
        delta: i8,
        ratio: Option<f32>,
        g: &mut Game,
        controls: &mut controls::Controls,
        music: &mut music::Music,
    ) {
        let mut o = Options::read(g, controls, music);
        match n {
            0 => {
                let old = if o.muted { 0 } else { o.volume };
                let level = ratio.map_or_else(
                    || old.saturating_add_signed(delta * 2).min(30),
                    |t| (t * 30.).round() as u8,
                );
                o.muted = level == 0;
                if !o.muted {
                    o.volume = level;
                }
            }
            1 => o.track = (o.track + 1) % music::TRACK_COUNT,
            2 => o.first = !o.first,
            3 => o.free = !o.free,
            4 => {
                o.sensitivity = ratio.map_or_else(
                    || o.sensitivity.saturating_add_signed(delta).clamp(3, 20),
                    |t| 3 + (17. * t).round() as u8,
                )
            }
            5 => o.calm = !o.calm,
            6 => o.lite = !o.lite,
            7 => {
                o.fps_index =
                    (o.fps_index as i8 + delta).rem_euclid(frame_pacing::CAPS.len() as i8) as u8
            }
            8 => {
                o = self.defaults;
                g.restore_sky();
            }
            _ => return,
        }
        o.apply(g, controls, music);
    }
}
pub(super) fn current(
    g: &Game,
    controls: &controls::Controls,
    music: &music::Music,
    index: usize,
) -> (String, Option<f32>) {
    let o = Options::read(g, controls, music);
    match index {
        0 => (
            music.status(),
            Some(if o.muted { 0. } else { o.volume as f32 / 30. }),
        ),
        1 => (music.track_name().to_owned(), None),
        2 => (
            (if o.first {
                "第一人称"
            } else {
                "第三人称"
            })
            .into(),
            None,
        ),
        3 => (
            (if o.free {
                "自由环视"
            } else {
                "自动跟随"
            })
            .into(),
            None,
        ),
        4 => (
            format!("{}%", o.sensitivity * 10),
            Some((o.sensitivity as f32 - 3.) / 17.),
        ),
        5 => ((if o.calm { "轻柔" } else { "标准" }).into(), None),
        6 => ((if o.lite { "流畅" } else { "精细" }).into(), None),
        7 => (
            format!("{} FPS", frame_pacing::CAPS[o.fps_index as usize]),
            None,
        ),
        _ => (String::new(), None),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip_and_ignore_invalid_data() {
        for n in [0, 31, 65537, u32::MAX] {
            assert!(Options::unpack(n).is_none());
        }
        let old = 20 | (10 << 5) | (1 << 15);
        assert_eq!(Options::unpack(old).unwrap().fps_index, 0);
        assert!(Options::unpack(old | 1 << 18).is_none());
        for n in 0..(1 << 18) {
            if let Some(v) = Options::unpack(n) {
                assert_eq!(n, v.pack());
            }
        }
    }
}
