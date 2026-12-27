use macroquad::prelude::next_frame;
use std::sync::OnceLock;

static DATA: OnceLock<Vec<u8>> = OnceLock::new();

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_pack(dst: *mut u8, len: usize) -> usize;
}

pub(crate) fn prefetch() {
    if option_env!("NANHU_WEB_PACK").is_some() && DATA.get().is_none() {
        // SAFETY: length zero starts a request without writing to memory.
        unsafe { nanhu_pack(std::ptr::null_mut(), 0) };
    }
}

pub(crate) async fn ready() {
    if option_env!("NANHU_WEB_PACK").is_none() || DATA.get().is_some() {
        return;
    }
    loop {
        // SAFETY: the JS bridge only writes after checking the entire length.
        let len = unsafe { nanhu_pack(std::ptr::null_mut(), 1) };
        if len != 0 {
            let mut data = vec![0; len];
            if unsafe { nanhu_pack(data.as_mut_ptr(), len) } == len {
                let _ = DATA.set(data);
                return;
            }
        }
        next_frame().await;
    }
}

pub(super) fn asset(index: &str, name: &str) -> &'static [u8] {
    // Offsets come from the compile-time manifest, never from the response.
    let data = DATA.get().expect("invasion resources loaded");
    let entry = index
        .split(',')
        .find_map(|row| {
            let (file, range) = row.split_once(':')?;
            (file == name).then_some(range)
        })
        .expect("packed asset");
    let (start, len) = entry.split_once(':').unwrap();
    let start = start.parse::<usize>().unwrap();
    &data[start..start + len.parse::<usize>().unwrap()]
}
