//! Keep unsaved changes in memory across transient file or browser storage errors.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn data_path(name: &str) -> Option<std::path::PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|p| std::path::PathBuf::from(p).join(".local/share"))
        })?;
    Some(root.join("Nanhu").join(name))
}

#[derive(Default)]
pub(crate) struct SaveState<T> {
    committed: T,
    retry: Option<(T, f64)>,
}

impl<T: Copy + Eq> SaveState<T> {
    pub fn new(committed: T) -> Self {
        Self {
            committed,
            retry: None,
        }
    }

    pub fn pending(&self) -> bool {
        self.retry.is_some()
    }

    pub fn sync(&mut self, current: T, now: f64, write: impl FnOnce(T) -> bool) {
        if current == self.committed {
            self.retry = None;
            return;
        }
        // Don't write on every render frame if storage is disabled. A new
        // value still gets its first attempt immediately, including in menus.
        if self
            .retry
            .is_some_and(|(failed, due)| failed == current && now < due)
        {
            return;
        }
        if write(current) {
            self.committed = current;
            self.retry = None;
        } else {
            self.retry = Some((current, now + 2.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medal_retries_after_failure_then_stops_writing() {
        let mut state = SaveState::new([0, 6123, 9750]);
        let row = [8, 6123, 9750];
        state.sync(row, 0., |_| false);
        assert!(state.pending());
        state.sync(row, 1.99, |_| panic!("retried too soon"));
        let mut disk = None;
        state.sync(row, 2., |data| {
            disk = Some(data);
            true
        });
        assert_eq!(disk, Some(row));
        assert!(!state.pending());
        state.sync(row, 5., |_| panic!("already saved"));
    }

    #[test]
    fn new_settings_supersede_a_failed_attempt_and_reverting_cancels_it() {
        let mut state = SaveState::new(328);
        state.sync(65864, 0., |_| false);
        state.sync(328, 0.1, |_| panic!("original value already saved"));
        assert!(!state.pending());
        state.sync(65864, 0.2, |_| false);
        state.sync(82280, 0.3, |v| v == 82280);
        assert!(!state.pending());
        state.sync(82280, 4., |_| panic!("stale retry"));
    }
}
