// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, KeyCode, KeyEvent, KeypadKey};
use corvnox_types::Modifiers;

fn encode(modes: &InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}

fn keypad(modes: &InputModes, key: KeypadKey) -> Vec<u8> {
    encode(
        modes,
        &KeyEvent::new(KeyCode::Keypad(key), Modifiers::empty()),
    )
}

#[test]
fn legacy_editing_control_and_function_edges() {
    let empty = Modifiers::empty();
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::Tab, Modifiers::SHIFT)
        ),
        b"\x1b[Z"
    );
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::new(KeyCode::Insert, empty)),
        b"\x1b[2~"
    );
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::new(KeyCode::PageUp, empty)),
        b"\x1b[5~"
    );
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::new(KeyCode::PageDown, empty)),
        b"\x1b[6~"
    );
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::Insert, Modifiers::SHIFT)
        ),
        b"\x1b[2;2~"
    );
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::F(2), Modifiers::ALT)
        ),
        b"\x1b[1;3Q"
    );
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::F(4), Modifiers::SHIFT)
        ),
        b"\x1b[1;2S"
    );
    assert!(encode(&InputModes::new(), &KeyEvent::new(KeyCode::F(0), empty)).is_empty());
    assert!(encode(&InputModes::new(), &KeyEvent::new(KeyCode::F(13), empty)).is_empty());

    for (ch, expected) in [
        ('@', 0_u8),
        (' ', 0),
        ('\\', 0x1c),
        (']', 0x1d),
        ('^', 0x1e),
        ('_', 0x1f),
        ('?', 0x7f),
        ('Z', 26),
    ] {
        assert_eq!(
            encode(&InputModes::new(), &KeyEvent::char(ch, Modifiers::CTRL)),
            &[expected]
        );
    }
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::char('-', Modifiers::CTRL)),
        b"-"
    );
    let mut ctrl_text = KeyEvent::char('-', Modifiers::CTRL);
    ctrl_text.text = Some("–".into());
    assert_eq!(encode(&InputModes::new(), &ctrl_text), "–".as_bytes());
}

#[test]
fn legacy_keypad_all_keys_and_invalid_digit() {
    let normal: &[(KeypadKey, &[u8])] = &[
        (KeypadKey::Digit(0), b"0"),
        (KeypadKey::Digit(9), b"9"),
        (KeypadKey::Decimal, b"."),
        (KeypadKey::Divide, b"/"),
        (KeypadKey::Multiply, b"*"),
        (KeypadKey::Subtract, b"-"),
        (KeypadKey::Add, b"+"),
        (KeypadKey::Enter, b"\r"),
        (KeypadKey::Equals, b"="),
        (KeypadKey::Digit(10), b""),
    ];
    let modes = InputModes::new();
    for &(key, expected) in normal {
        assert_eq!(keypad(&modes, key), expected);
    }

    let mut app = InputModes::new();
    app.application_keypad = true;
    let application: &[(KeypadKey, &[u8])] = &[
        (KeypadKey::Digit(0), b"\x1bOp"),
        (KeypadKey::Digit(9), b"\x1bOy"),
        (KeypadKey::Decimal, b"\x1bOn"),
        (KeypadKey::Divide, b"\x1bOo"),
        (KeypadKey::Multiply, b"\x1bOj"),
        (KeypadKey::Subtract, b"\x1bOm"),
        (KeypadKey::Add, b"\x1bOk"),
        (KeypadKey::Enter, b"\x1bOM"),
        (KeypadKey::Equals, b"\x1bOX"),
        (KeypadKey::Digit(10), b""),
    ];
    for &(key, expected) in application {
        assert_eq!(keypad(&app, key), expected);
    }
}
