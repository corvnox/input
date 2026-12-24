// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{
    InputEncoder, InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_DISAMBIGUATE, KeyCode, KeyEvent,
    KeypadKey,
};
use corvnox_types::Modifiers;

fn encode(modes: &InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}

#[test]
fn kitty_functional_keypad_and_unknown_codes() {
    let mut modes = InputModes::new();
    modes.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    let keys = [
        (KeyCode::Escape, 27),
        (KeyCode::Enter, 13),
        (KeyCode::Tab, 9),
        (KeyCode::BackTab, 9),
        (KeyCode::Backspace, 127),
        (KeyCode::Insert, 57348),
        (KeyCode::Delete, 57349),
        (KeyCode::PageUp, 57350),
        (KeyCode::PageDown, 57351),
        (KeyCode::Up, 57352),
        (KeyCode::Down, 57353),
        (KeyCode::Left, 57354),
        (KeyCode::Right, 57355),
        (KeyCode::Home, 57356),
        (KeyCode::End, 57357),
        (KeyCode::F(1), 57364),
        (KeyCode::F(12), 57375),
    ];
    for (code, number) in keys {
        let expected = format!("\x1b[{number};1u");
        let event = KeyEvent::new(code, Modifiers::empty());
        assert_eq!(encode(&modes, &event), expected.as_bytes());
    }

    let keypad = [
        (KeypadKey::Digit(0), 57399),
        (KeypadKey::Digit(9), 57408),
        (KeypadKey::Decimal, 57409),
        (KeypadKey::Divide, 57410),
        (KeypadKey::Multiply, 57411),
        (KeypadKey::Subtract, 57412),
        (KeypadKey::Add, 57413),
        (KeypadKey::Enter, 57414),
        (KeypadKey::Equals, 57415),
    ];
    for (key, number) in keypad {
        let expected = format!("\x1b[{number};1u");
        let event = KeyEvent::new(KeyCode::Keypad(key), Modifiers::empty());
        assert_eq!(encode(&modes, &event), expected.as_bytes());
    }

    for code in [
        KeyCode::F(0),
        KeyCode::F(13),
        KeyCode::F(u8::MAX),
        KeyCode::Keypad(KeypadKey::Digit(10)),
        KeyCode::Keypad(KeypadKey::Digit(u8::MAX)),
    ] {
        let event = KeyEvent::new(code, Modifiers::empty());
        assert!(encode(&modes, &event).is_empty());
    }
}

#[test]
fn kitty_fallback_when_disabled_or_zero_flags() {
    let mut modes = InputModes::new();
    modes.set_modify_other_keys(2);
    let ctrl_a = KeyEvent::char('a', Modifiers::CTRL);
    assert_eq!(encode(&modes, &ctrl_a), b"\x1b[27;5;97~");

    modes.kitty_push(KITTY_DISAMBIGUATE);
    assert_eq!(encode(&modes, &ctrl_a), b"\x1b[97;5u");
    modes.kitty_set(0, 1);
    assert!(modes.kitty_enabled());
    assert_eq!(modes.kitty_flags(), 0);
    assert_eq!(encode(&modes, &ctrl_a), b"\x1b[27;5;97~");

    let mut zero = InputModes::new();
    zero.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    zero.kitty_set(0, 1);
    assert_eq!(encode(&zero, &ctrl_a), &[1]);

    let mut popped = InputModes::new();
    popped.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    popped.kitty_pop(1);
    assert!(!popped.kitty_enabled());
    assert_eq!(popped.kitty_flags(), 0);
    assert_eq!(encode(&popped, &ctrl_a), &[1]);
}
