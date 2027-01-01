//! One local checkpoint, independent of the single-player armory.
//! Only completed waves survive a restart. No score token goes into a save.
use crate::{Game, armory::Armory, leaderboard::BoardKey};
use serde::{Deserialize, Serialize};

const MAX_BYTES: usize = 2 * 1024 * 1024;
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub waves: u32,
    pub kills: u32,
    pub resumed: bool,
    // Early local saves only recorded waves and total kills.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
}

impl Record {
    pub fn score(self) -> i64 {
        self.points.unwrap_or(i64::from(self.waves) * 10_000)
    }
}

#[derive(Serialize, Deserialize)]
struct Archive {
    version: u8,
    revision: u64,
    history: Vec<Record>,
    #[serde(default)]
    relaxed_history: Vec<Record>,
    checkpoint: Option<String>,
}

#[derive(Clone, Copy)]
struct Wallet<'a> {
    store: &'a Armory,
    before: u32,
    after: u32,
}

#[derive(Default)]
pub(crate) struct Guard {
    pub history: Vec<Record>,
    pub relaxed_history: Vec<Record>,
    pub relaxed: bool,
    pub wave: Option<u32>,
    checkpoint: Option<String>,
    revision: u64,
    // Compare against the bytes we loaded before replacing a slot. A stale
    // tab cannot restore a checkpoint that another tab already settled.
    saved: Option<String>,
    enabled: bool,
    resumed: bool,
    active: bool,
    // A failed save can be retried after leaving the match. Apply only the
    // difference so retrying never overwrites a subsequent shop purchase.
    pending_cash: i64,
    // The main inventory writer must acknowledge this change rather than
    // rewriting it outside the transaction (possibly over a newer balance).
    pub(crate) committed: Option<(u32, Armory)>,
    pub unavailable: bool,
    dirty: bool,
    retry_at: f64,
    write_due: bool,
}

impl Guard {
    #[cfg(test)]
    pub(crate) fn pending_purchase(cost: u32) -> Self {
        Self {
            enabled: true,
            dirty: true,
            pending_cash: -i64::from(cost),
            ..Default::default()
        }
    }

    pub fn wallet_pending(&self) -> bool {
        self.enabled && self.dirty && self.pending_cash != 0
    }

    pub fn warning(&self) -> bool {
        self.unavailable || self.dirty
    }

    fn read(raw: Option<String>) -> Option<Self> {
        let mut slot = Self {
            enabled: true,
            ..Default::default()
        };
        if let Some(text) = raw {
            if text.len() > MAX_BYTES {
                return None;
            }
            let a: Archive = serde_json::from_str(&text).ok()?;
            if a.version != 1
                || [&a.history, &a.relaxed_history].into_iter().any(|list| {
                    list.len() > 10
                        || list
                            .iter()
                            .any(|r| r.waves == 0 || r.score() / 10_000 != i64::from(r.waves))
                })
            {
                return None;
            }
            if let Some(ref data) = a.checkpoint {
                let (wave, relaxed) = Game::checkpoint_info(data)?;
                slot.wave = Some(wave);
                slot.relaxed = relaxed;
            }
            slot.checkpoint = a.checkpoint;
            slot.history = a.history;
            slot.relaxed_history = a.relaxed_history;
            slot.revision = a.revision;
            slot.saved = Some(text);
        }
        Some(slot)
    }

    fn encode(&self) -> Option<String> {
        let text = serde_json::to_string(&Archive {
            version: 1,
            revision: self.revision.wrapping_add(1),
            history: self.history.clone(),
            relaxed_history: self.relaxed_history.clone(),
            checkpoint: self.checkpoint.clone(),
        })
        .ok()?;
        (text.len() <= MAX_BYTES).then_some(text)
    }

    fn replace(&mut self, wave: Option<u32>, data: Option<String>) {
        if self.checkpoint != data {
            self.checkpoint = data;
            self.wave = wave;
            self.dirty = true;
            self.retry_at = 0.;
        }
    }

    fn finish(&mut self, score: crate::leaderboard::DefenseScore, kills: u32) {
        let waves = score.cleared;
        self.replace(None, None);
        if waves > 0 {
            let history = if self.relaxed {
                &mut self.relaxed_history
            } else {
                &mut self.history
            };
            history.push(Record {
                waves,
                kills,
                resumed: self.resumed,
                points: Some(score.points()),
            });
            history.sort_by_key(|r| std::cmp::Reverse((r.score(), r.kills)));
            history.truncate(10);
            self.dirty = true;
        }
        self.resumed = false;
    }

    fn flush(&mut self, now: f64, wallet: Wallet<'_>) {
        if !self.enabled || !self.dirty || self.unavailable || now < self.retry_at {
            return;
        }
        self.retry_at = now + 2.;
        let Some(text) = self.encode() else {
            return;
        };
        match storage::save(self.saved.as_deref(), &text, wallet) {
            Ok(()) => {
                if wallet.before != wallet.after {
                    self.committed = Some((wallet.after, *wallet.store));
                }
                self.saved = Some(text);
                self.revision = self.revision.wrapping_add(1);
                self.dirty = false;
            }
            Err(WriteError::Stale) => self.unavailable = true,
            Err(WriteError::Retry) => {}
        }
    }
}

impl Game {
    pub(crate) fn load_guard(&mut self) {
        self.guard = storage::load()
            .and_then(Guard::read)
            .unwrap_or_else(|| Guard {
                unavailable: true,
                ..Default::default()
            });
        if self.stash_warning {
            // A corrupt/missing wallet must never fund a persistent structure
            // with the temporary starter balance.
            self.guard.enabled = false;
            self.guard.unavailable = true;
        }
        self.lb.relaxed_best = self
            .guard
            .relaxed_history
            .iter()
            .map(|r| r.waves)
            .max()
            .unwrap_or(0);
        self.lb.defense_best = self
            .guard
            .history
            .iter()
            .map(|r| r.waves)
            .max()
            .unwrap_or(0);
    }

    pub(crate) fn start_guard(&mut self, index: usize, relaxed: bool) {
        self.guard.relaxed = relaxed;
        self.guard.replace(None, None);
        self.guard.resumed = false;
        self.deploy_defense(index);
        self.guard.active = true;
        self.lb.begin_run(BoardKey::library(self.guard.relaxed));
    }

    pub(crate) fn continue_guard(&mut self) -> bool {
        if self.guard.unavailable || (self.guard.enabled && self.guard.dirty) {
            return false;
        }
        let Some(data) = self.guard.checkpoint.clone() else {
            return false;
        };
        if self.guard.enabled && storage::load().as_ref() != Some(&self.guard.saved) {
            self.guard.unavailable = true;
            return false;
        }
        if !self.resume_defense(&data) {
            return false;
        }
        // A resumed checkpoint predates any new server timing receipt.
        // Keep it in the device history without starting a ranked run.
        self.guard.resumed = true;
        self.guard.active = true;
        true
    }

    pub(crate) fn guard_changed(&mut self) {
        self.guard.write_due = true;
    }

    pub(crate) fn sync_guard(&mut self, now: f64) {
        if self.raid.planning() {
            let wave = self.raid.cleared_waves();
            if self.guard.wave != Some(wave) || self.guard.write_due {
                let Some(data) = self.defense_snapshot() else {
                    // The return animation has no edits; keep the last good slot.
                    self.guard.write_due = false;
                    self.flush_guard(now);
                    return;
                };
                self.guard.replace(Some(wave), Some(data));
                if let Some(cash) = self.raid.defense_wallet() {
                    self.guard.pending_cash = i64::from(cash) - i64::from(self.extraction_bank);
                }
            }
        }
        self.guard.write_due = false;
        self.flush_guard(now);
    }

    fn flush_guard(&mut self, now: f64) {
        if !self.guard.dirty && self.guard.pending_cash == 0 {
            return;
        }
        let balance = i64::from(self.extraction_bank) + self.guard.pending_cash;
        if balance < 0 {
            // Never commit a purchase at a discount if the wallet changed.
            self.guard.unavailable = true;
            return;
        }
        let after = balance.min(u32::MAX as i64) as u32;
        self.guard.flush(
            now,
            Wallet {
                store: &self.store,
                before: self.extraction_bank,
                after,
            },
        );
        // A stale tab must never pay out the old run. If local storage was
        // disabled on startup the player can still play a session in memory.
        if !self.guard.enabled || !self.guard.dirty {
            self.guard.pending_cash = 0;
            self.extraction_bank = after;
        }
    }

    // Called only once, when settle_bag takes the issued kit.
    pub(crate) fn finish_guard(&mut self, cash: u32) {
        let score = self.raid.defense_score();
        let waves = score.cleared;
        let kills = self.raid.mini_frogs_defeated().min(u32::MAX as usize) as u32;
        let resumed = self.guard.resumed;
        self.guard.finish(score, kills);
        self.guard.pending_cash = i64::from(cash) - i64::from(self.extraction_bank);
        self.flush_guard(0.);
        // A continuous run has its own server receipt. Local storage errors
        // must not discard that score, or allow a second submission.
        if std::mem::take(&mut self.guard.active) {
            let best = if self.guard.relaxed {
                &mut self.lb.relaxed_best
            } else {
                &mut self.lb.defense_best
            };
            *best = (*best).max(waves);
            if !resumed {
                self.lb
                    .submit_defense(score, self.raid.fight_duration_ms(), self.guard.relaxed);
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum WriteError {
    Stale,
    Retry,
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use super::*;
    use std::{
        fs,
        io::ErrorKind,
        path::{Path, PathBuf},
    };
    fn file() -> Option<PathBuf> {
        Some(crate::journal::records_path()?.with_file_name("defense-v1.json"))
    }
    fn read(path: &Path) -> Option<Option<String>> {
        match fs::metadata(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => Some(None),
            Ok(m) if m.len() <= MAX_BYTES as u64 => Some(Some(fs::read_to_string(path).ok()?)),
            _ => None,
        }
    }
    pub(super) fn load() -> Option<Option<String>> {
        read(&file()?)
    }
    pub(super) fn save(
        previous: Option<&str>,
        data: &str,
        wallet: Wallet<'_>,
    ) -> Result<(), WriteError> {
        write(&file().ok_or(WriteError::Retry)?, previous, data, wallet)
    }
    pub(super) fn write(
        path: &Path,
        previous: Option<&str>,
        data: &str,
        wallet: Wallet<'_>,
    ) -> Result<(), WriteError> {
        let retry = |_| WriteError::Retry;
        fs::create_dir_all(path.parent().ok_or(WriteError::Retry)?).map_err(retry)?;
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))
            .map_err(retry)?;
        lock.try_lock().map_err(|_| WriteError::Retry)?;
        let bank = path.with_file_name("extraction-v3.txt");
        if read(path).ok_or(WriteError::Retry)?.as_deref() != previous
            || Game::stored_bank(&bank) != Some((wallet.before, *wallet.store))
        {
            return Err(WriteError::Stale);
        }
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, data).map_err(retry)?;
        fs::rename(&temp, path).map_err(retry)?;
        if wallet.before != wallet.after && !Game::write_bank(&bank, (wallet.after, *wallet.store))
        {
            // A rejected wallet write must not leave a paid card or a new
            // tower in the slot. Keep the lock until the old slot is restored.
            if let Some(old) = previous {
                fs::write(&temp, old)
                    .and_then(|_| fs::rename(temp, path))
                    .map_err(|_| WriteError::Stale)?;
            } else {
                fs::remove_file(path).map_err(|_| WriteError::Stale)?;
            }
            return Err(WriteError::Retry);
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    use super::*;
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn nanhu_guard_load(ptr: *mut u8, capacity: usize) -> i32;
        fn nanhu_guard_save(
            prev: *const u8,
            n: usize,
            ptr: *const u8,
            len: usize,
            bank: *const u8,
            bank_len: usize,
        ) -> i32;
    }
    pub(super) fn load() -> Option<Option<String>> {
        // Request the size first so a normal save never needs a 2 MiB allocation.
        let n = unsafe { nanhu_guard_load(std::ptr::null_mut(), 0) };
        if n == 0 {
            return Some(None);
        }
        if n < 0 || n as usize > MAX_BYTES {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        // SAFETY: the host checks capacity before the synchronous copy.
        if unsafe { nanhu_guard_load(buf.as_mut_ptr(), buf.len()) } != n {
            return None;
        }
        Some(Some(String::from_utf8(buf).ok()?))
    }
    pub(super) fn save(
        previous: Option<&str>,
        data: &str,
        wallet: Wallet<'_>,
    ) -> Result<(), WriteError> {
        let old = previous.unwrap_or("");
        let bank = if wallet.before != wallet.after {
            wallet.store.encode(wallet.after)
        } else {
            String::new()
        };
        // SAFETY: strings live until JS has copied them synchronously.
        match unsafe {
            nanhu_guard_save(
                old.as_ptr(),
                old.len(),
                data.as_ptr(),
                data.len(),
                bank.as_ptr(),
                bank.len(),
            )
        } {
            1 => Ok(()),
            -1 => Err(WriteError::Stale),
            _ => Err(WriteError::Retry),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_history_is_local_and_new_results_keep_partial_scores() {
        let data =
            r#"{"version":1,"revision":1,"history":[{"waves":3,"kills":30,"resumed":true}]}"#;
        let mut guard = Guard::read(Some(data.to_owned())).unwrap();
        assert_eq!(guard.history[0].score(), 30000);
        guard.finish(
            crate::leaderboard::DefenseScore {
                cleared: 3,
                wave_kills: 1,
                flawless: 1,
            },
            25,
        );
        assert_eq!(guard.history[0].score(), 30149);
        assert_eq!(guard.history[1].points, None);
    }

    #[test]
    fn local_records_keep_ten_results_and_reject_unreadable_slots() {
        let mut guard = Guard::default();
        let score = |cleared| crate::leaderboard::DefenseScore {
            cleared,
            ..Default::default()
        };
        guard.finish(score(0), 82);
        assert!(guard.history.is_empty());
        for n in 1..13 {
            guard.finish(score(n), n * 9);
        }
        guard.resumed = true;
        guard.finish(
            crate::leaderboard::DefenseScore {
                wave_kills: 3,
                flawless: 11,
                ..score(12)
            },
            140,
        );
        guard.relaxed = true;
        guard.finish(score(100), 5000);
        let text = guard.encode().unwrap();
        let next = Guard::read(Some(text.clone())).unwrap();
        assert_eq!(next.history.len(), 10);
        assert_eq!(next.relaxed_history.len(), 1);
        assert_eq!(next.relaxed_history[0].waves, 100);
        assert_eq!(
            next.history[0],
            Record {
                waves: 12,
                kills: 140,
                resumed: true,
                points: Some(120399),
            }
        );
        assert_eq!(next.history[9].waves, 4);
        assert_eq!(next.revision, 1);
        assert!(Guard::read(Some(text.replace("\"version\":1", "\"version\":2"))).is_none());
        assert!(Guard::read(Some("bad json".into())).is_none());
        assert!(Guard::read(Some(" ".repeat(MAX_BYTES + 1))).is_none());
        guard.replace(Some(7), Some("{}".into()));
        assert!(Guard::read(guard.encode()).is_none());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_older_window_cannot_reopen_a_settled_checkpoint() {
        let dir = std::env::temp_dir().join(format!(
            "nanhu-defense-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("slot.json");
        let store = Armory::default();
        let initial = Wallet {
            store: &store,
            before: 3000,
            after: 3500,
        };
        storage::write(&path, None, "open", initial).unwrap();
        let bank = dir.join("extraction-v3.txt");
        assert_eq!(Game::stored_bank(&bank), Some((3500, store)));
        assert_eq!(
            storage::write(&path, Some("open"), "free tower", initial),
            Err(WriteError::Stale)
        );
        let same = Wallet {
            before: 3500,
            ..initial
        };
        storage::write(&path, Some("open"), "retired", same).unwrap();
        assert_eq!(
            storage::write(&path, Some("open"), "replayed", same),
            Err(WriteError::Stale)
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "retired");
        std::fs::remove_file(path.with_extension("lock")).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(bank).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn a_pending_build_cannot_settle_at_a_reduced_cost() {
        let mut game = Game {
            extraction_bank: 200,
            guard: Guard::pending_purchase(1000),
            ..Default::default()
        };
        game.flush_guard(1.);
        assert!(game.guard.unavailable && game.guard.wallet_pending());
        assert_eq!(game.extraction_bank, 200);
    }

    #[test]
    fn unconfirmed_or_stale_saves_do_not_pay_the_wallet() {
        let mut game = Game {
            extraction_bank: 3000,
            ..Default::default()
        };
        game.guard.enabled = true;
        game.guard.dirty = true;
        game.guard.retry_at = 10.;
        game.guard.pending_cash = 500;
        game.flush_guard(1.);
        assert_eq!(game.extraction_bank, 3000);
        game.guard.unavailable = true;
        game.flush_guard(11.);
        assert_eq!(game.extraction_bank, 3000);
        game.guard.unavailable = false;
        game.guard.dirty = false;
        game.extraction_bank -= 250;
        game.flush_guard(13.);
        game.flush_guard(14.);
        assert_eq!(game.extraction_bank, 3250);
    }
}
