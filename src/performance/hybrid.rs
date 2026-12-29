//! Windows desktop GPU selection for the WGL backend.

use std::{env, os::windows::ffi::OsStrExt, path::PathBuf, process::Command, ptr};

// d3dkmthk.h: D3DKMT_ENUMADAPTERS contains up to 16 D3DKMT_ADAPTERINFO
// records. Unlike EnumDisplayDevices this includes render-only adapters.
#[repr(C)]
#[derive(Default)]
struct Adapter {
    handle: u32,
    luid: [u32; 2],
    sources: u32,
    precise_regions: i32,
}

#[repr(C)]
#[derive(Default)]
struct Adapters {
    count: u32,
    entries: [Adapter; 16],
}

#[repr(C)]
struct Query {
    handle: u32,
    kind: u32,
    data: *mut u8,
    size: u32,
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn D3DKMTEnumAdapters(adapters: *mut Adapters) -> i32;
    fn D3DKMTQueryAdapterInfo(query: *const Query) -> i32;
    fn D3DKMTCloseAdapter(handle: *const u32) -> i32;
}

fn hybrid_pair() -> Option<(String, String)> {
    let mut adapters = Adapters::default();
    // SAFETY: fixed-size output per the SDK. Close every returned handle,
    // including virtual adapters and those with failed queries.
    if unsafe { D3DKMTEnumAdapters(&mut adapters) } != 0 {
        return None;
    }
    let mut integrated = None;
    let mut discrete = None;
    for adapter in adapters.entries.iter().take(adapters.count as usize) {
        let query = |kind, data: *mut u8, size| {
            let q = Query {
                handle: adapter.handle,
                kind,
                data,
                size,
            };
            // SAFETY: synchronous queries below use the SDK's exact output
            // layouts for ADAPTERTYPE (15) and ADAPTERREGISTRYINFO (8).
            unsafe { D3DKMTQueryAdapterInfo(&q) == 0 }
        };
        let mut flags = 0u32;
        let mut info = [[0u16; 260]; 4];
        const RENDER: u32 = 1;
        const SOFTWARE: u32 = 1 << 2;
        const DISCRETE: u32 = 1 << 4;
        const INTEGRATED: u32 = 1 << 5;
        if query(15, (&raw mut flags).cast(), 4)
            && flags & (RENDER | SOFTWARE) == RENDER
            && matches!(flags & (DISCRETE | INTEGRATED), DISCRETE | INTEGRATED)
            && [8, 54].into_iter().any(|kind| {
                // ADAPTERREGISTRYINFO_RENDER (54) also covers render-only GPUs.
                query(kind, info.as_mut_ptr().cast(), size_of_val(&info) as u32)
            })
        {
            let end = info[0].iter().position(|&c| c == 0).unwrap_or(260);
            let name = String::from_utf16_lossy(&info[0][..end]);
            if flags & DISCRETE != 0 {
                discrete = Some(name);
            } else {
                integrated = Some(name);
            }
        }
        // SAFETY: D3DKMT_CLOSEADAPTER contains just this handle.
        unsafe { D3DKMTCloseAdapter(&adapter.handle) };
    }
    Some((integrated?, discrete?))
}

fn on_integrated(renderer: &str, integrated: &str, discrete: &str) -> bool {
    let normalize = |s: &str| {
        s.trim()
            .to_ascii_lowercase()
            .replace("(tm)", "")
            .replace("(r)", "")
    };
    let gl = normalize(renderer);
    let igpu = normalize(integrated);
    let dgpu = normalize(discrete);
    if igpu.is_empty() || dgpu.is_empty() || gl.is_empty() || gl.starts_with(&dgpu) {
        return false;
    }
    // Intel's GL name can differ entirely from Windows' adapter name.
    // A vendor alone is insufficient on AMD+AMD and Intel+Intel systems.
    let vendor = |name: &str| {
        if name.contains("intel") {
            Some("intel")
        } else if name.contains("amd") || name.contains("radeon") {
            Some("amd")
        } else if name.contains("nvidia") {
            Some("nvidia")
        } else {
            None
        }
    };
    gl == igpu
        || matches!((vendor(&igpu), vendor(&dgpu)), (Some(i), Some(d))
        if i != d && vendor(&gl) == Some(i))
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        key: isize,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut std::ffi::c_void,
        size: *mut u32,
    ) -> i32;
    fn RegSetKeyValueW(
        key: isize,
        sub: *const u16,
        name: *const u16,
        kind: u32,
        data: *const std::ffi::c_void,
        bytes: u32,
    ) -> i32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(owner: isize, text: *const u16, title: *const u16, kind: u32) -> i32;
    fn GetActiveWindow() -> isize;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn message(text: &str, style: u32) -> i32 {
    // SAFETY: thread-local window and terminated strings live through the call.
    unsafe {
        MessageBoxW(
            GetActiveWindow(),
            wide(text).as_ptr(),
            wide("武理人生-南湖 · 显卡设置").as_ptr(),
            style,
        )
    }
}

const HKCU: isize = 0x80000001u32 as i32 as isize;
const MISSING: i32 = 2; // ERROR_FILE_NOT_FOUND

fn should_set(status: i32, consent: bool) -> bool {
    status == MISSING && consent
}

/// Run before any game state is loaded. Return true only when the replacement
/// process is running. Never overwrite an existing entry, even an explicit
/// "Let Windows decide", a power-saving choice or unrelated display options.
pub(super) fn relaunch(renderer: &str) -> bool {
    if cfg!(feature = "frame-benchmark")
        || env::args_os().len() != 1
        || env::var_os("NANHU_GPU_RESTART").is_some()
    {
        return false;
    }
    let skip = env::var_os("LOCALAPPDATA").map(|p| {
        PathBuf::from(p)
            .join(crate::update::UPDATES_SUBDIR)
            .join("skip-gpu-prompt")
    });
    if skip.as_ref().is_some_and(|p| p.exists()) {
        return false;
    }
    let Some((integrated, discrete)) = hybrid_pair() else {
        return false;
    };
    if !on_integrated(renderer, &integrated, &discrete) {
        return false;
    }
    let Ok(exe) = env::current_exe() else {
        return false;
    };
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let key = wide(r"Software\Microsoft\DirectX\UserGpuPreferences");
    // SAFETY: query only existence, with no output buffer. Unknown types and
    // access errors count as existing preferences.
    let status = || unsafe {
        RegGetValueW(
            HKCU,
            key.as_ptr(),
            path.as_ptr(),
            0xffff,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    if status() != MISSING {
        return false;
    }
    let choice = message(
        &format!(
            "游戏正在使用集成显卡 {renderer}。\n检测到独立显卡 {discrete}。\n\n\
            是否为当前游戏设置 Windows 高性能模式并重启游戏？\n\
            仅对当前账号和此游戏文件生效，可能增加耗电。重启后按 F7 查看实际显卡。\n\n\
            选「否」不再提醒，选「取消」仅跳过本次。"
        ),
        0x223,
    ); // MB_YESNOCANCEL | MB_ICONQUESTION | MB_DEFBUTTON3 (Cancel)
    if choice == 7
        && let Some(file) = skip
        && let Some(dir) = file.parent()
    {
        let _ = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(file, []));
    }
    // Recheck after the dialog in case settings changed while it was open.
    if !should_set(status(), choice == 6) {
        return false;
    }
    let value = wide("GpuPreference=2;");
    // SAFETY: REG_SZ byte count includes the terminator. Only this user's
    // current executable path is addressed, never global driver settings.
    let result = unsafe {
        RegSetKeyValueW(
            HKCU,
            key.as_ptr(),
            path.as_ptr(),
            1,
            value.as_ptr().cast(),
            size_of_val(value.as_slice()) as u32,
        )
    };
    if result != 0 {
        message(
            "无法保存显卡设置。请在 Windows 设置 → 系统 → 显示 → 图形中为游戏选择高性能。",
            0x30,
        );
        return false;
    }
    if Command::new(exe)
        .env("NANHU_GPU_RESTART", "1")
        .spawn()
        .is_err()
    {
        message(
            "设置已保存，请稍后手动重启游戏。本次继续使用当前显卡。",
            0x30,
        );
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_integrated_gl_on_a_hybrid_laptop() {
        let intel = "Intel(R) RaptorLake-S Mobile Graphics Controller";
        let nvidia = "NVIDIA GeForce RTX 5060 Laptop GPU";
        assert!(on_integrated("Intel(R) UHD Graphics", intel, nvidia));
        assert!(on_integrated(
            "AMD Radeon(TM) 780M Graphics",
            "AMD Radeon 780M Graphics",
            nvidia
        ));
        assert!(!on_integrated(
            "NVIDIA GeForce RTX 5060 Laptop GPU/PCIe/SSE2",
            intel,
            nvidia
        ));
        assert!(!on_integrated("GDI Generic", intel, nvidia));
        assert!(!on_integrated("Intel(R) UHD Graphics", intel, ""));
    }

    #[test]
    fn same_vendor_needs_a_distinct_model_match() {
        let igpu = "AMD Radeon(TM) Graphics";
        let dgpu = "AMD Radeon RX 7600S";
        assert!(on_integrated("AMD Radeon Graphics", igpu, dgpu));
        assert!(!on_integrated(dgpu, igpu, dgpu));
        assert!(!on_integrated("AMD Radeon 890M", igpu, dgpu));
        assert!(!on_integrated(igpu, igpu, igpu));
    }

    #[test]
    fn only_a_missing_setting_can_be_created() {
        assert!(should_set(2, true));
        assert!(!should_set(2, false));
        for status in [0, 5, 234, 1630] {
            assert!(!should_set(status, true));
        }
    }
}
