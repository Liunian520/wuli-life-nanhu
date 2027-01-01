//! Keep medals and personal bests separate from the single-player inventory. Value 0 means no time yet.
use super::*;
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_bank_load(out: *mut u8, capacity: usize) -> i32;
    fn nanhu_bank_save(ptr: *const u8, len: usize);
    safe fn nanhu_bank_invalid();
    fn nanhu_record(i: u32) -> u32;
    fn nanhu_store(badges: u32, lap: u32, trial: u32) -> i32;
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn path() -> Option<std::path::PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|s| std::path::PathBuf::from(s).join(".local/share"))
        })?;
    Some(root.join("Nanhu").join("records-v1.txt"))
}
#[cfg(not(target_arch = "wasm32"))]
fn write(row: [u32; 3]) -> std::io::Result<()> {
    let file = path().ok_or_else(|| std::io::Error::other("无法定位校园记录目录"))?;
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temp = file.with_extension(format!("{}.tmp", std::process::id()));
    let [b, l, t] = row;
    std::fs::write(&temp, format!("{b} {l} {t}\n"))?;
    std::fs::rename(temp, file)?;
    Ok(())
}
type StockRow = (u32, crate::armory::Armory);
impl Game {
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn load_web_bank(&mut self) -> Option<StockRow> {
        // Even 54 maximum-width u32s plus the version fit in 1 KiB.
        let mut buf = [0u8; 1024];
        // SAFETY: The synchronous host copies at most buf.len() bytes.
        let n = unsafe { nanhu_bank_load(buf.as_mut_ptr(), buf.len()) };
        if n != 0 {
            let row = buf
                .get(..n as usize)
                .and_then(|v| std::str::from_utf8(v).ok())
                .and_then(crate::armory::Armory::decode);
            let Some(row) = row else {
                nanhu_bank_invalid();
                self.stash_warning = true;
                return None;
            };
            (self.extraction_bank, self.store) = row;
        }
        self.stash_warning = false;
        Some((self.extraction_bank, self.store))
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn sync_web_bank(&self, last: &mut Option<StockRow>) {
        let row = (self.extraction_bank, self.store);
        if last.is_some_and(|previous| previous != row) {
            let text = self.store.encode(self.extraction_bank);
            // SAFETY: JS copies the string before returning. It owns retries.
            unsafe { nanhu_bank_save(text.as_ptr(), text.len()) };
            *last = Some(row);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn load_bank(&mut self) -> Option<(std::path::PathBuf, SaveState<StockRow>)> {
        self.read_store(path()?.with_file_name("extraction-v3.txt"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn read_store(
        &mut self,
        file: std::path::PathBuf,
    ) -> Option<(std::path::PathBuf, SaveState<StockRow>)> {
        let row = Self::stored_bank(&file)?;
        (self.extraction_bank, self.store) = row;
        Some((file, SaveState::new(row)))
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn stored_bank(file: &std::path::Path) -> Option<StockRow> {
        use std::io::ErrorKind::NotFound;
        // Only missing files permit fallback. A broken newer record must
        // never be overwritten with an older balance or a starter kit.
        let mut row = (3000, crate::armory::Armory::default());
        for (source, tag) in [
            (file.to_path_buf(), Some("NANHU3")),
            (file.with_file_name("extraction-v2.txt"), Some("NANHU2")),
            (file.with_file_name("extraction-v1.txt"), None),
        ] {
            let text = match std::fs::read_to_string(source) {
                Ok(text) => text,
                Err(e) if e.kind() == NotFound => continue,
                Err(_) => return None,
            };
            if let Some(tag) = tag {
                if text.split_whitespace().next()? != tag {
                    return None;
                }
                row = crate::armory::Armory::decode(&text)?;
            } else {
                row.0 = text.trim().parse().ok()?;
            }
            break;
        }
        // The first change goes to the new path. Never edit legacy files
        // or write anything merely because the user opened the game.
        Some(row)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn write_bank(file: &std::path::Path, (bank, store): StockRow) -> bool {
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        file.parent()
            .is_some_and(|p| std::fs::create_dir_all(p).is_ok())
            && std::fs::write(&temp, store.encode(bank)).is_ok()
            && std::fs::rename(temp, file).is_ok()
    }
    fn records_row(&self) -> [u32; 3] {
        let ticks = |t: Option<f32>| t.map_or(0, |t| (t * 100.).round() as u32);
        [
            self.journal.records.badges as u32,
            ticks(self.journal.records.lap),
            ticks(self.best_trial),
        ]
    }
    fn restore_records(&mut self, [badges, lap, trial]: [u32; 3]) {
        let seconds = |ticks: u32| {
            (1..=8_640_000)
                .contains(&ticks)
                .then_some(ticks as f32 / 100.)
        };
        self.best_trial = seconds(trial);
        self.journal.records = Records {
            badges: if badges <= 63 { badges as u8 } else { 0 },
            lap: seconds(lap),
        };
    }
    pub fn load_records(&mut self) -> [u32; 3] {
        #[cfg(target_arch = "wasm32")]
        let row = unsafe { [nanhu_record(0), nanhu_record(1), nanhu_record(2)] };
        #[cfg(not(target_arch = "wasm32"))]
        let row = path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|data| {
                data.split_whitespace()
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()
            })
            .and_then(|values| values.try_into().ok())
            .unwrap_or_default();
        self.restore_records(row);
        self.records_row()
    }
    pub fn save_records(&self, saved: &mut SaveState<[u32; 3]>) {
        #[cfg(not(target_arch = "wasm32"))]
        let first_failure = !saved.pending();
        saved.sync(self.records_row(), get_time(), |row| {
            #[cfg(target_arch = "wasm32")]
            // SAFETY: the JS adapter accepts three integers and returns a success flag.
            unsafe {
                nanhu_store(row[0], row[1], row[2]) > 0
            }
            #[cfg(not(target_arch = "wasm32"))]
            match write(row) {
                Ok(()) => true,
                Err(e) => {
                    if first_failure {
                        eprintln!("无法保存校园记录 {e}");
                    }
                    false
                }
            }
        });
    }
}
#[test]
fn only_medals_and_valid_personal_bests_survive_resets() {
    let mut g = Game::default();
    g.restore_records([3, 6123, 9750]);
    g.reset_round(true);
    g.reset_round(false);
    assert_eq!(g.records_row(), [3, 6123, 9750]);
    assert_eq!(g.progress(Run), (0, 16));
    assert_eq!(g.progress(Photos), (0, 3));
    g.restore_records([255, u32::MAX, 0]);
    assert_eq!(g.records_row(), [0; 3]);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn new_wallet_imports_once_and_ignores_damaged_data() {
    let dir = std::env::temp_dir().join(format!(
        "nanhu-wallet-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let old = dir.join("extraction-v1.txt");
    let v2 = dir.join("extraction-v2.txt");
    let new = dir.join("extraction-v3.txt");
    std::fs::create_dir(&dir).unwrap();
    let mut g = Game::default();
    g.read_store(new.clone()).unwrap();
    assert_eq!(g.extraction_bank, 3000);
    std::fs::write(&old, "bad balance").unwrap();
    assert!(g.read_store(new.clone()).is_none());
    std::fs::write(&old, "5800\n").unwrap();
    g.read_store(new.clone()).unwrap();
    assert_eq!(g.extraction_bank, 5800);
    // Independent fixture from the wallet + guns + knives format. The
    // selected AK and claw, remaining ammunition and both bags must survive.
    let legacy = concat!(
        "NANHU2 1840 135 7 23 31 1 1 120 20 2 233 40 3 2 1 ",
        "0 0 0 0 0 0 0 0 0 0 0 0 2 0 0 0 0 0 0 0 ",
        "0 0 0 1 0 0 0 0 0 0 0 2 0 0 0\n"
    );
    std::fs::write(&v2, "NANHU2 123").unwrap();
    assert!(g.read_store(new.clone()).is_none());
    assert_eq!(std::fs::read_to_string(&v2).unwrap(), "NANHU2 123");
    std::fs::write(&v2, legacy).unwrap();
    let mut g = Game::default();
    let (dest, mut sync) = g.read_store(new.clone()).unwrap();
    assert_eq!(dest, new);
    assert_eq!(g.extraction_bank, 1840);
    assert_eq!((g.store.blade, g.store.knives), (7, 135));
    assert_eq!(
        (g.store.glove, g.store.skin, g.store.gloves, g.store.skins),
        (0, 0, 1, 1)
    );
    assert_eq!(g.store.bag().guns, [Some(23), Some(31)]);
    assert_eq!(g.store.stock, [233, 40, 3]);
    assert_eq!(g.store.packs, [2, 1]);
    assert!(!new.exists());
    g.store.wear(7, 1, 1, &mut g.extraction_bank);
    assert_eq!((g.store.glove, g.store.skin), (1, 1));
    let saved = (g.extraction_bank, g.store);
    sync.sync(saved, 0., |row| Game::write_bank(&dest, row));
    assert!(!sync.pending());
    assert!(
        std::fs::read_to_string(&new)
            .unwrap()
            .starts_with("NANHU3 ")
    );
    g.reset_round(false);
    let mut next = Game::default();
    next.read_store(new.clone()).unwrap();
    assert_eq!((next.extraction_bank, next.store), saved);
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "5800\n");
    assert_eq!(std::fs::read_to_string(&v2).unwrap(), legacy);
    std::fs::write(&new, legacy).unwrap();
    assert!(next.read_store(new.clone()).is_none());
    std::fs::write(&new, "incomplete").unwrap();
    assert!(next.read_store(new.clone()).is_none());
    assert_eq!(std::fs::read_to_string(&new).unwrap(), "incomplete");
    assert_eq!((next.extraction_bank, next.store), saved);
    std::fs::remove_file(new).unwrap();
    std::fs::remove_file(v2).unwrap();
    std::fs::remove_file(old).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
