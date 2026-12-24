// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{
    InputEncoder, InputModes, KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind, MouseMode,
};
use corvnox_types::{CellPos, Modifiers};

fn next(state: &mut u64) -> u8 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 33) as u8
}

#[test]
fn deterministic_input_fuzz_smoke() {
    let mut state = 0x1234_5678_9abc_def0_u64;
    let mut total_bytes = 0_usize;
    for _ in 0..5_000 {
        let b = [
            next(&mut state),
            next(&mut state),
            next(&mut state),
            next(&mut state),
        ];
        let mut modes = InputModes::new();
        modes.application_cursor_keys = b[0] & 1 != 0;
        modes.application_keypad = b[0] & 2 != 0;
        modes.bracketed_paste = b[0] & 4 != 0;
        modes.focus_events = b[0] & 8 != 0;
        modes.mouse_mode = match b[0] & 0x70 {
            0x10 => MouseMode::X10,
            0x20 => MouseMode::Normal,
            0x30 => MouseMode::ButtonEvent,
            0x40 => MouseMode::AnyEvent,
            _ => MouseMode::Off,
        };
        modes.mouse_sgr = b[1] & 1 != 0;
        modes.mouse_urxvt = b[1] & 2 != 0;
        modes.mouse_pixel = b[1] & 4 != 0;
        modes.set_modify_other_keys(b[1] & 3);
        if b[1] & 8 != 0 {
            modes.kitty_push(u16::from(b[2]) << 8 | u16::from(b[3]));
        }
        let encoder = InputEncoder::new(modes);
        let modifiers = Modifiers::from_bits_truncate(b[1]);
        let code = match b[2] % 8 {
            0 => KeyCode::Char(char::from(32 + b[3] % 95)),
            1 => KeyCode::Escape,
            2 => KeyCode::Enter,
            3 => KeyCode::Tab,
            4 => KeyCode::Delete,
            5 => KeyCode::F(b[3]),
            6 => KeyCode::Keypad(corvnox_input::KeypadKey::Enter),
            _ => KeyCode::Left,
        };
        let event = KeyEvent::new(code, modifiers);
        let mut first = Vec::new();
        let mut second = Vec::new();
        encoder.encode_key(&event, &mut first);
        encoder.encode_key(&event, &mut second);
        assert_eq!(first, second);
        assert!(first.len() <= 512);
        total_bytes += first.len();

        let mouse = MouseEvent {
            kind: match b[0] % 3 {
                0 => MouseEventKind::Press,
                1 => MouseEventKind::Release,
                _ => MouseEventKind::Motion,
            },
            button: match b[1] % 4 {
                0 => MouseButton::Left,
                1 => MouseButton::Middle,
                2 => MouseButton::Right,
                _ => MouseButton::WheelUp,
            },
            position: CellPos::new(usize::from(b[2]), usize::from(b[3])),
            pixel: Some((u32::from(b[2]), u32::from(b[3]))),
            modifiers,
        };
        first.clear();
        let _ = encoder.encode_mouse(&mouse, &mut first);
        assert!(first.len() <= 256);
        first.clear();
        let _ = encoder.encode_focus(b[0] & 1 != 0, &mut first);
        first.clear();
        let _ = encoder.encode_paste("fuzz\n", &mut first);
        assert!(first.len() <= 32);
    }
    assert!(total_bytes > 0);
}
