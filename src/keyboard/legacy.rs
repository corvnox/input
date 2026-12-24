// SPDX-License-Identifier: GPL-3.0-or-later

//! Legacy xterm/VT key encoding.

use alloc::vec::Vec;

use corvnox_types::Modifiers;

use crate::keyboard::{has_alt, has_ctrl, legacy_modifier_param};
use crate::modes::InputModes;

use super::key::{KeyCode, KeyEvent, KeyEventKind};
use super::keypad::encode_keypad;
use super::num::push_u32;

pub(super) fn encode(modes: &InputModes, event: &KeyEvent, out: &mut Vec<u8>) {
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

fn encode_char(modifiers: Modifiers, ch: char, text: Option<&str>, out: &mut Vec<u8>) {
    let alt = has_alt(modifiers);
    if has_ctrl(modifiers) {
        if alt {
            out.push(0x1B);
        }
        if let Some(byte) = control_byte(ch) {
            out.push(byte);
        } else if let Some(text) = text {
            out.extend_from_slice(text.as_bytes());
        } else {
            push_char(out, ch);
        }
        return;
    }
    if alt {
        out.push(0x1B);
    }
    if let Some(text) = text {
        out.extend_from_slice(text.as_bytes());
    } else {
        push_char(out, ch);
    }
}

fn control_byte(ch: char) -> Option<u8> {
    match ch {
        'a'..='z' => Some(
            u8::try_from(ch as u32)
                .ok()?
                .wrapping_sub(b'a')
                .wrapping_add(1),
        ),
        'A'..='Z' => Some(
            u8::try_from(ch as u32)
                .ok()?
                .wrapping_sub(b'A')
                .wrapping_add(1),
        ),
        '@' | ' ' => Some(0),
        '[' => Some(0x1B),
        '\\' => Some(0x1C),
        ']' => Some(0x1D),
        '^' => Some(0x1E),
        '_' => Some(0x1F),
        '?' => Some(0x7F),
        _ => None,
    }
}

fn push_char(out: &mut Vec<u8>, ch: char) {
    let mut buffer = [0_u8; 4];
    out.extend_from_slice(ch.encode_utf8(&mut buffer).as_bytes());
}

fn encode_function_key(number: u8, mod_param: u32, out: &mut Vec<u8>) {
    match number {
        1..=4 => {
            let final_byte = match number {
                1 => b'P',
                2 => b'Q',
                3 => b'R',
                _ => b'S',
            };
            if mod_param > 1 {
                out.extend_from_slice(b"\x1b[1;");
                push_u32(out, mod_param);
                out.push(final_byte);
            } else {
                out.extend_from_slice(b"\x1bO");
                out.push(final_byte);
            }
        }
        5..=12 => {
            let code = match number {
                5 => 15,
                6 => 17,
                7 => 18,
                8 => 19,
                9 => 20,
                10 => 21,
                11 => 23,
                _ => 24,
            };
            out.extend_from_slice(b"\x1b[");
            push_u32(out, code);
            if mod_param > 1 {
                out.push(b';');
                push_u32(out, mod_param);
            }
            out.push(b'~');
        }
        _ => {}
    }
}
