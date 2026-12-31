// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeypadKey};

use super::encode::keypad;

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
