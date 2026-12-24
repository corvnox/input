// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty keyboard protocol encoding.

use alloc::vec::Vec;

use corvnox_types::Modifiers;

use crate::keyboard::num::push_u32;
use crate::modes::{
    InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_ALTERNATE_KEYS, KITTY_ASSOCIATED_TEXT,
    KITTY_REPORT_EVENT_TYPES,
};

use super::key::{KeyCode, KeyEvent, KeyEventKind, KeypadKey};

pub(super) fn encode(modes: &InputModes, event: &KeyEvent, out: &mut Vec<u8>) {
    let flags = modes.kitty_flags();
    let report_events = flags & KITTY_REPORT_EVENT_TYPES != 0;
    if event.kind == KeyEventKind::Release && !report_events {
        return;
    }
    let event_type = match event.kind {
        KeyEventKind::Press => 1,
        KeyEventKind::Repeat => {
            if report_events {
                2
            } else {
                1
            }
        }
        KeyEventKind::Release => 3,
    };

    let (key_code, escape) = match event.code {
        KeyCode::Char(ch) => {
            let modifiers = event.modifiers;
            let non_text_mods = modifiers.bits()
                & !(Modifiers::SHIFT.bits()
                    | Modifiers::CAPS_LOCK.bits()
                    | Modifiers::NUM_LOCK.bits())
                != 0;
            let escape = flags & KITTY_ALL_KEYS_AS_ESCAPES != 0
                || non_text_mods
                || (report_events && event.kind != KeyEventKind::Press);
            (u32::from(ch), escape)
        }
        KeyCode::Keypad(key) => {
            let Some(code) = keypad_code(key) else {
                return;
            };
            (code, true)
        }
        other => match functional_code(other) {
            Some(code) => (code, true),
            None => return,
        },
    };

    if !escape {
        if let Some(text) = event.text.as_deref() {
            out.extend_from_slice(text.as_bytes());
        } else if let KeyCode::Char(ch) = event.code {
            let mut buffer = [0_u8; 4];
            out.extend_from_slice(ch.encode_utf8(&mut buffer).as_bytes());
        }
        return;
    }

    out.extend_from_slice(b"\x1b[");
    push_u32(out, key_code);
    if flags & KITTY_ALTERNATE_KEYS != 0 && (event.shifted.is_some() || event.base.is_some()) {
        out.push(b':');
        if let Some(shifted) = event.shifted.and_then(key_number) {
            push_u32(out, shifted);
        }
        out.push(b':');
        if let Some(base) = event.base.and_then(key_number) {
            push_u32(out, base);
        }
    }
    out.push(b';');
    push_u32(out, modifier_param(event.modifiers));
    if report_events {
        out.push(b':');
        push_u32(out, event_type);
    }
    if flags & KITTY_ASSOCIATED_TEXT != 0
        && let Some(text) = event.text.as_deref()
    {
        out.push(b';');
        let mut first = true;
        for ch in text.chars() {
            if !first {
                out.push(b':');
            }
            first = false;
            push_u32(out, u32::from(ch));
        }
    }
    out.push(b'u');
}

fn modifier_param(modifiers: Modifiers) -> u32 {
    let mut value = 1_u32;
    for (flag, bit) in [
        (Modifiers::SHIFT, 1_u32),
        (Modifiers::ALT, 2),
        (Modifiers::CTRL, 4),
        (Modifiers::SUPER, 8),
        (Modifiers::HYPER, 16),
        (Modifiers::META, 32),
        (Modifiers::CAPS_LOCK, 64),
        (Modifiers::NUM_LOCK, 128),
    ] {
        if modifiers.contains(flag) {
            value = value.saturating_add(bit);
        }
    }
    value
}

fn key_number(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Char(ch) => Some(u32::from(ch)),
        other => functional_code(other),
    }
}

fn functional_code(code: KeyCode) -> Option<u32> {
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

fn keypad_code(key: KeypadKey) -> Option<u32> {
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
