// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty key code tables.

use crate::keyboard::key::{KeyCode, KeypadKey};

pub(super) fn key_number(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Char(ch) => Some(u32::from(ch)),
        other => functional_code(other),
    }
}

pub(super) fn functional_code(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Escape => Some(27),
        KeyCode::Enter => Some(13),
        KeyCode::Tab | KeyCode::BackTab => Some(9),
        KeyCode::Backspace => Some(127),
        KeyCode::Insert => Some(57348),
        KeyCode::Delete => Some(57349),
        KeyCode::PageUp => Some(57350),
        KeyCode::PageDown => Some(57351),
        KeyCode::Up => Some(57352),
        KeyCode::Down => Some(57353),
        KeyCode::Left => Some(57354),
        KeyCode::Right => Some(57355),
        KeyCode::Home => Some(57356),
        KeyCode::End => Some(57357),
        KeyCode::F(number) if (1..=12).contains(&number) => Some(57363 + u32::from(number)),
        _ => None,
    }
}

pub(super) fn keypad_code(key: KeypadKey) -> Option<u32> {
    match key {
        KeypadKey::Digit(digit) if digit <= 9 => Some(57399 + u32::from(digit)),
        KeypadKey::Decimal => Some(57409),
        KeypadKey::Divide => Some(57410),
        KeypadKey::Multiply => Some(57411),
        KeypadKey::Subtract => Some(57412),
        KeypadKey::Add => Some(57413),
        KeypadKey::Enter => Some(57414),
        KeypadKey::Equals => Some(57415),
        _ => None,
    }
}
