//! Miniquad 0.4.11 identifies Windows keys from the scan code alone. Some
//! accessibility keyboards supply only the virtual key. Complete those messages
//! on our own game window before miniquad processes them, without emitting new input.

use std::cell::Cell;

const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
const WM_IME_ENDCOMPOSITION: u32 = 0x010E;
const WM_IME_COMPOSITION: u32 = 0x010F;
const WM_KILLFOCUS: u32 = 8;
const VK_PROCESSKEY: usize = 0xE5;

thread_local! {
    static COMPOSING: Cell<bool> = const { Cell::new(false) };
    static IME_INPUT: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn edit_name(enabled: bool) {
    COMPOSING.set(false);
    IME_INPUT.set(false);
    macroquad::miniquad::window::set_ime_enabled(enabled);
}

// The same frame can contain both the candidate confirmation and the end
// of composition. Consume that Enter/Esc without discarding committed text.
pub(crate) fn composition_active() -> bool {
    IME_INPUT.replace(false) || COMPOSING.get()
}

fn track_composition(msg: u32, vk: usize) {
    match msg {
        WM_IME_STARTCOMPOSITION => COMPOSING.set(true),
        WM_IME_ENDCOMPOSITION | WM_KILLFOCUS => {
            if COMPOSING.replace(false) {
                IME_INPUT.set(true);
            }
        }
        WM_IME_COMPOSITION => IME_INPUT.set(true),
        WM_KEYDOWN if vk == VK_PROCESSKEY => IME_INPUT.set(true),
        _ => {}
    }
}

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_SYSKEYDOWN: u32 = 0x104;
const WM_SYSKEYUP: u32 = 0x105;
const WM_NCDESTROY: u32 = 0x82;
const MAPVK_VK_TO_VSC_EX: u32 = 4;
const SCAN_BITS: isize = 0xff << 16;
const EXTENDED: isize = 1 << 24;

type WindowProc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;

#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: isize, proc: WindowProc, id: usize, data: usize) -> i32;
    fn RemoveWindowSubclass(hwnd: isize, proc: WindowProc, id: usize) -> i32;
    fn DefSubclassProc(hwnd: isize, msg: u32, vk: usize, flags: isize) -> isize;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MapVirtualKeyW(code: u32, mode: u32) -> u32;
}

pub(crate) fn attach() -> bool {
    // SAFETY: GetActiveWindow is local to the calling UI thread. The callback
    // is static, receives no borrowed data and leaves the original WndProc in place.
    unsafe {
        let hwnd = super::GetActiveWindow();
        hwnd != 0 && SetWindowSubclass(hwnd, game_keys, 1, 0) != 0
    }
}

fn complete_scan(msg: u32, vk: usize, flags: isize) -> isize {
    if flags & SCAN_BITS != 0
        || !matches!(msg, WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP)
        // Exclude composition, VK_PROCESSKEY, VK_PACKET and non-keyboard messages.
        || !matches!(vk, 0x08 | 0x09 | 0x0d | 0x10..=0x12 | 0x1b | 0x20..=0x28
            | 0x2d..=0x2e | 0x30..=0x39 | 0x41..=0x5a | 0x60..=0x87 | 0xa0..=0xa5)
    {
        return flags;
    }
    // SAFETY: Pure value translation using the calling thread's keyboard layout.
    let mapped = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC_EX) };
    let prefix = mapped >> 8;
    if mapped & 0xff == 0 || !matches!(prefix, 0 | 0xe0) {
        return flags;
    }
    // Some layouts return the shared keypad scan without an E0 prefix for
    // navigation VKs. Miniquad needs the extended bit to tell Up from KP_8.
    let extended = if prefix == 0xe0 || matches!(vk, 0x21..=0x28 | 0x2d..=0x2e) {
        EXTENDED
    } else {
        0
    };
    flags | (((mapped & 0xff) as isize) << 16) | extended
}

unsafe extern "system" fn game_keys(
    hwnd: isize,
    msg: u32,
    vk: usize,
    flags: isize,
    id: usize,
    _: usize,
) -> isize {
    track_composition(msg, vk);
    // SAFETY: Called by comctl32 on the game thread. Always forward exactly
    // once, preserving key-up, repeat, text input and system shortcuts.
    unsafe {
        if msg == WM_NCDESTROY {
            RemoveWindowSubclass(hwnd, game_keys, id);
        }
        DefSubclassProc(hwnd, msg, vk, complete_scan(msg, vk, flags))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_commit_and_cancel_do_not_close_the_editor() {
        track_composition(WM_IME_STARTCOMPOSITION, 0);
        assert!(composition_active());
        track_composition(WM_KEYDOWN, VK_PROCESSKEY);
        track_composition(WM_IME_COMPOSITION, 0);
        track_composition(WM_IME_ENDCOMPOSITION, 0);
        assert!(composition_active());
        assert!(!composition_active());
        track_composition(WM_IME_STARTCOMPOSITION, 0);
        track_composition(WM_KILLFOCUS, 0);
        assert!(composition_active());
        assert!(!composition_active());
    }
    #[test]
    fn physical_keys_and_text_messages_are_unchanged() {
        for sc in 1..=255 {
            for state in [1, 0x0100_0001, 0x4000_0002, 0xc100_0001u32 as isize] {
                let flags = state | (sc << 16);
                assert_eq!(complete_scan(WM_KEYDOWN, 0x47, flags), flags);
                assert_eq!(complete_scan(WM_KEYUP, 0x47, flags), flags);
            }
        }
        for (msg, vk) in [(0x102, 0x47), (0x100, 0xe5), (0x100, 0xe7), (0x100, 0)] {
            assert_eq!(complete_scan(msg, vk, 1), 1);
        }
    }
    #[test]
    fn virtual_keys_produce_matching_down_repeat_and_up() {
        for vk in [0x33, 0x47, 9, 0x75, 0x1b, 0x0d] {
            let scan = complete_scan(WM_KEYDOWN, vk, 1) & SCAN_BITS;
            assert_ne!(scan, 0);
            for (msg, state) in [
                (WM_KEYDOWN, 0x4000_0002),
                (WM_KEYUP, 0xc000_0001u32 as isize),
                (WM_SYSKEYDOWN, 0x2000_0001),
                (WM_SYSKEYUP, 0xe000_0001u32 as isize),
            ] {
                assert_eq!(complete_scan(msg, vk, state), scan | state);
            }
        }
        for vk in 0x21..=0x28 {
            assert_eq!(complete_scan(WM_KEYDOWN, vk, 1) & EXTENDED, EXTENDED);
        }
        assert_eq!(complete_scan(WM_KEYDOWN, 0x68, 1) & EXTENDED, 0);
        assert_eq!(
            complete_scan(WM_KEYDOWN, 0x0d, EXTENDED | 1) & EXTENDED,
            EXTENDED
        );
    }
}
