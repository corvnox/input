// SPDX-License-Identifier: GPL-3.0-or-later

#![no_main]

use libfuzzer_sys::fuzz_target;

use corvnox_input::{
    InputEncoder, InputModes, KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind,
    MouseMode,
};
use corvnox_types::{CellPos, Modifiers};

fn pick(data: &[u8], index: usize) -> u8 {
    data.get(index).copied().unwrap_or(0)
}

fuzz_target!(|data: &[u8]| {
    let mut modes = InputModes::new();
    modes.application_cursor_keys = pick(data, 0) & 1 != 0;
    modes.application_keypad = pick(data, 0) & 2 != 0;
    modes.bracketed_paste = pick(data, 0) & 4 != 0;
    modes.focus_events = pick(data, 0) & 8 != 0;
    modes.mouse_mode = match pick(data, 0) & 0x70 {
        0x10 => MouseMode::X10,
        0x20 => MouseMode::Normal,
        0x30 => MouseMode::ButtonEvent,
        0x40 => MouseMode::AnyEvent,
        _ => MouseMode::Off,
    };
    modes.mouse_sgr = pick(data, 1) & 1 != 0;
    modes.mouse_urxvt = pick(data, 1) & 2 != 0;
    modes.mouse_utf8 = pick(data, 1) & 4 != 0;
    modes.mouse_pixel = pick(data, 1) & 8 != 0;
    modes.set_modify_other_keys(pick(data, 1) & 0x03);
    if pick(data, 2) & 1 != 0 {
        modes.kitty_push(u16::from(pick(data, 2)) << 8 | u16::from(pick(data, 3)));
    }
    let encoder = InputEncoder::new(modes);
    let modifiers = Modifiers::from_bits_truncate(pick(data, 4));
    let code = match pick(data, 5) % 12 {
        0 => KeyCode::Char(char::from(32 + (pick(data, 6) % 95))),
        1 => KeyCode::Escape,
        2 => KeyCode::Enter,
        3 => KeyCode::Tab,
        4 => KeyCode::Backspace,
        5 => KeyCode::BackTab,
        6 => KeyCode::Insert,
        7 => KeyCode::Delete,
        8 => KeyCode::PageUp,
        9 => KeyCode::Left,
        10 => KeyCode::F(pick(data, 6)),
        _ => KeyCode::Keypad(corvnox_input::KeypadKey::Enter),
    };
    let mut key = KeyEvent::new(code, modifiers);
    if pick(data, 7) & 1 != 0 {
        key.text = Some(String::from("txt"));
    }
    let mut out = Vec::new();
    encoder.encode_key(&key, &mut out);
    let key_len = out.len();
    out.clear();
    encoder.encode_key(&key, &mut out);
    assert_eq!(out.len(), key_len);
    assert!(out.len() <= 512);

    let mouse = MouseEvent {
        kind: match pick(data, 8) % 3 {
            0 => MouseEventKind::Press,
            1 => MouseEventKind::Release,
            _ => MouseEventKind::Motion,
        },
        button: match pick(data, 9) % 8 {
            0 => MouseButton::Left,
            1 => MouseButton::Middle,
            2 => MouseButton::Right,
            3 => MouseButton::None,
            4 => MouseButton::WheelUp,
            5 => MouseButton::WheelDown,
            6 => MouseButton::WheelLeft,
            _ => MouseButton::WheelRight,
        },
        position: CellPos::new(usize::from(pick(data, 10)), usize::from(pick(data, 11))),
        pixel: Some((u32::from(pick(data, 12)), u32::from(pick(data, 13)))),
        modifiers,
    };
    out.clear();
    let _ = encoder.encode_mouse(&mouse, &mut out);
    assert!(out.len() <= 256);
    out.clear();
    let _ = encoder.encode_focus(pick(data, 14) & 1 != 0, &mut out);
    assert!(out.len() <= 8);
    out.clear();
    let paste = core::str::from_utf8(data.get(16..).unwrap_or(&[])).unwrap_or("fallback");
    let _ = encoder.encode_paste(paste, &mut out);
    assert!(out.len() <= paste.len().saturating_add(16));
});
