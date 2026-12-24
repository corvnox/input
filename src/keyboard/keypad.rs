// SPDX-License-Identifier: GPL-3.0-or-later

//! Keypad key encoding for numeric and application keypad modes.

use alloc::vec::Vec;

use crate::modes::InputModes;

use super::key::KeypadKey;

pub(super) fn encode_keypad(modes: &InputModes, key: KeypadKey, out: &mut Vec<u8>) {
    if modes.application_keypad {
        let code = match key {
            KeypadKey::Digit(digit) if digit <= 9 => b'p'.saturating_add(digit),
            KeypadKey::Decimal => b'n',
            KeypadKey::Divide => b'o',
            KeypadKey::Multiply => b'j',
            KeypadKey::Subtract => b'm',
            KeypadKey::Add => b'k',
            KeypadKey::Enter => b'M',
            KeypadKey::Equals => b'X',
            _ => return,
        };
        out.extend_from_slice(b"\x1bO");
        out.push(code);
        return;
    }
    match key {
        KeypadKey::Digit(digit) if digit <= 9 => out.push(b'0'.saturating_add(digit)),
        KeypadKey::Decimal => out.push(b'.'),
        KeypadKey::Divide => out.push(b'/'),
        KeypadKey::Multiply => out.push(b'*'),
        KeypadKey::Subtract => out.push(b'-'),
        KeypadKey::Add => out.push(b'+'),
        KeypadKey::Enter => out.push(b'\r'),
        KeypadKey::Equals => out.push(b'='),
        _ => {}
    }
}
