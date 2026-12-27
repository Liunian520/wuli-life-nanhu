//! Pace presentation independently of the fine/lite graphics setting.
pub const CAPS: [u32; 4] = [91, 78, 67, 13];

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct Pacer {
    last: Option<Instant>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Pacer {
    fn deadline(&mut self, index: u8, now: Instant) -> Instant {
        let period = Duration::from_secs_f64(1. / CAPS[index as usize] as f64);
        // Include the previous buffer swap and rendering cost. Never build
        // up a backlog or replay missed frames after a pause or long stall.
        let target = self.last.map_or(now, |last| (last + period).max(now));
        self.last = Some(target);
        target
    }

    pub fn wait(&mut self, index: u8) {
        let target = self.deadline(index, Instant::now());
        if let Some(delay) = target.checked_duration_since(Instant::now()) {
            std::thread::sleep(delay);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn set_cap(index: u8) {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn nanhu_fps(fps: u32);
    }
    // SAFETY: the web bridge only receives a supported integer rate.
    unsafe {
        nanhu_fps(CAPS[index as usize]);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn deadlines_include_render_cost_without_accumulating_lag() {
    for (i, fps) in CAPS.into_iter().enumerate() {
        let mut pacer = Pacer::default();
        let start = Instant::now();
        let mut t = pacer.deadline(i as u8, start);
        for _ in 0..fps {
            t = pacer.deadline(i as u8, t + Duration::from_millis(6));
        }
        assert!(((t - start).as_secs_f64() - 1.).abs() < 0.000001);
        let after_stall = t + Duration::from_secs(2);
        assert_eq!(pacer.deadline(i as u8, after_stall), after_stall);
        assert!(pacer.deadline(i as u8, after_stall) > after_stall);
    }
}
