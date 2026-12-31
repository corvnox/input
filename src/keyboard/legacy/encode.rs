// SPDX-License-Identifier: GPL-3.0-or-later

//! Legacy key dispatch for editing, cursor and function keys.

use alloc::vec::Vec;

use corvnox_types::Modifiers;

use crate::keyboard::key::{KeyCode, KeyEvent, KeyEventKind};
use crate::keyboard::keypad::encode_keypad;
use crate::keyboard::legacy_modifier_param;
use crate::keyboard::num::push_u32;
use crate::modes::InputModes;

use super::chars::encode_char;
use super::functions::encode_function_key;

pub(crate) fn encode(modes: &InputModes, event: &KeyEvent, out: &mut Vec<u8>) {
    if event.kind == KeyEventKind::Release {
        return;
    }
    let modifiers = event.modifiers;
    let mod_param = legacy_modifier_param(modifiers);
    match event.code {
        KeyCode::Char(ch) => encode_char(modifiers, ch, event.text.as_deref(), out),
        KeyCode::Escape => out.push(0x1B),
        KeyCode::Enter => out.push(b'\r'),
        KeyCode::Tab => {
            if modifiers.contains(Modifiers::SHIFT) {
                out.extend_from_slice(b"\x1b[Z");
            } else {
                out.push(b'\t');
            }
        }
        KeyCode::Backspace => out.push(0x7F),
        KeyCode::BackTab => out.extend_from_slice(b"\x1b[Z"),
        KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right => {
            let final_byte = match event.code {
                KeyCode::Up => b'A',
                KeyCode::Down => b'B',
                KeyCode::Right => b'C',
                _ => b'D',
            };
            if mod_param > 1 {
                out.extend_from_slice(b"\x1b[1;");
                push_u32(out, mod_param);
                out.push(final_byte);
            } else if modes.application_cursor_keys {
                out.extend_from_slice(b"\x1bO");
                out.push(final_byte);
            } else {
                out.extend_from_slice(b"\x1b[");
                out.push(final_byte);
            }
        }
        KeyCode::Home | KeyCode::End => {
            let final_byte = if matches!(event.code, KeyCode::Home) {
                b'H'
            } else {
                b'F'
            };
            if mod_param > 1 {
                out.extend_from_slice(b"\x1b[1;");
                push_u32(out, mod_param);
                out.push(final_byte);
            } else if modes.application_cursor_keys {
                out.extend_from_slice(b"\x1bO");
                out.push(final_byte);
            } else {
                out.extend_from_slice(b"\x1b[");
                out.push(final_byte);
            }
        }
        KeyCode::Insert | KeyCode::Delete | KeyCode::PageUp | KeyCode::PageDown => {
            let number = match event.code {
                KeyCode::Insert => 2,
                KeyCode::Delete => 3,
                KeyCode::PageUp => 5,
                _ => 6,
            };
            out.extend_from_slice(b"\x1b[");
            push_u32(out, number);
            if mod_param > 1 {
                out.push(b';');
                push_u32(out, mod_param);
            }
            out.push(b'~');
        }
        KeyCode::F(number) => encode_function_key(number, mod_param, out),
        KeyCode::Keypad(key) => encode_keypad(modes, key, out),
    }
}
