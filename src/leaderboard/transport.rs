use super::*;

pub(super) struct Pending {
    pub action: Action,
    #[cfg(target_os = "windows")]
    rx: Receiver<Result<HttpResp, String>>,
    #[cfg(target_arch = "wasm32")]
    id: u32,
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_lb_local() -> i32;
    fn nanhu_lb_start(ptr: *const u8, len: usize) -> u32;
    fn nanhu_lb_status(id: u32) -> i32;
    fn nanhu_lb_read(id: u32, ptr: *mut u8, cap: usize) -> usize;
    fn nanhu_lb_device(ptr: *mut u8, cap: usize) -> usize;
    fn nanhu_lb_open_name(ptr: *const u8, len: usize);
    fn nanhu_lb_name(ptr: *mut u8, cap: usize) -> i32;
}

#[cfg(target_arch = "wasm32")]
pub(super) fn local_board() -> bool {
    // SAFETY: reads only the bridge's fixed loopback mode flag.
    unsafe { nanhu_lb_local() != 0 }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn open_name(initial: &str) {
    // SAFETY: the bridge copies the UTF-8 slice synchronously.
    unsafe { nanhu_lb_open_name(initial.as_ptr(), initial.len()) };
}

#[cfg(target_arch = "wasm32")]
pub(super) fn poll_name() -> std::task::Poll<Option<String>> {
    use std::task::Poll;
    let mut buf = [0; 128];
    // SAFETY: the bridge writes at most buf.len() bytes. -2 means editing.
    let n = unsafe { nanhu_lb_name(buf.as_mut_ptr(), buf.len()) };
    if n == -2 {
        return Poll::Pending;
    }
    Poll::Ready(
        (0..=buf.len() as i32)
            .contains(&n)
            .then(|| String::from_utf8_lossy(&buf[..n as usize]).into_owned()),
    )
}

impl Pending {
    pub(super) fn start(
        action: Action,
        path: String,
        body: Option<String>,
        headers: Vec<(String, String)>,
    ) -> Self {
        #[cfg(target_os = "windows")]
        {
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let method = if body.is_some() { "POST" } else { "GET" };
                let _ = tx.send(wininet_request(method, &path, body.as_deref(), &headers));
            });
            Self { action, rx }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let headers = headers
                .into_iter()
                .map(|(k, v)| format!("{}:{}", json_escape(&k), json_escape(&v)))
                .collect::<Vec<_>>()
                .join(",");
            let req = format!(
                r#"{{"path":{},"body":{},"headers":{{{headers}}}}}"#,
                json_escape(&path),
                body.as_deref().unwrap_or("null")
            );
            // SAFETY: controls.js copies the request before returning.
            let id = unsafe { nanhu_lb_start(req.as_ptr(), req.len()) };
            Self { action, id }
        }
        #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
        {
            let _ = (path, body, headers);
            Self { action }
        }
    }

    pub(super) fn poll(&self) -> Option<Result<HttpResp, String>> {
        #[cfg(target_os = "windows")]
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(_) => Some(Err("排行榜连接中断".into())),
        }
        #[cfg(target_arch = "wasm32")]
        {
            // SAFETY: the bridge retains finished responses by request ID until read.
            let status = unsafe { nanhu_lb_status(self.id) };
            if status == 0 {
                return None;
            }
            let mut buf = vec![0; 256 * 1024];
            let n = unsafe { nanhu_lb_read(self.id, buf.as_mut_ptr(), buf.len()) };
            if status < 0 {
                return Some(Err("排行榜连接失败，请检查网络".into()));
            }
            Some(Ok(HttpResp {
                status: status as u32,
                body: String::from_utf8_lossy(&buf[..n]).into_owned(),
            }))
        }
        #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
        Some(Err("本平台暂不支持云端排行榜".into()))
    }
}

pub(super) fn device() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let dir = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("Nanhu")
            .join(if local_board() {
                "leaderboard-test"
            } else {
                "leaderboard"
            });
        windows_device(&dir)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = [0; 64];
        // SAFETY: the bridge returns a persisted 32-byte random key as hex, or zero on error.
        let n = unsafe { nanhu_lb_device(buf.as_mut_ptr(), buf.len()) };
        (n == 64 && buf.iter().all(u8::is_ascii_hexdigit))
            .then(|| String::from_utf8_lossy(&buf).into_owned())
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    None
}

#[cfg(target_os = "windows")]
fn windows_device(dir: &std::path::Path) -> Option<String> {
    use std::fs;
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            handle: *mut std::ffi::c_void,
            buf: *mut u8,
            len: u32,
            flags: u32,
        ) -> i32;
    }
    let path = dir.join("device.v1");
    let read = || {
        fs::read_to_string(&path)
            .ok()
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    if path.exists() {
        return read();
    }
    fs::create_dir_all(dir).ok()?;
    let mut bytes = [0; 32];
    // SAFETY: system-preferred RNG, no handle, exact output length.
    if unsafe { BCryptGenRandom(std::ptr::null_mut(), bytes.as_mut_ptr(), 32, 2) } != 0 {
        return None;
    }
    let key: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let tmp = dir.join(format!("{}.tmp", &key[..12]));
    fs::write(&tmp, key).ok()?;
    // A concurrent launch may have won. Publish only a complete key, never overwrite one.
    let _ = fs::hard_link(&tmp, &path);
    let _ = fs::remove_file(&tmp);
    read()
}

#[cfg(all(test, target_os = "windows"))]
#[test]
fn device_is_shared_across_restarts_and_fails_closed_on_corruption() {
    let dir = std::env::temp_dir().join(format!("nanhu-lb-test-{}", std::process::id()));
    let a = windows_device(&dir).unwrap();
    assert_eq!(Some(a), windows_device(&dir));
    let p = dir.join("device.v1");
    std::fs::write(&p, "broken").unwrap();
    assert!(windows_device(&dir).is_none());
    std::fs::remove_file(p).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
