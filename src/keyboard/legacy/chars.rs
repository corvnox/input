// SPDX-License-Identifier: GPL-3.0-or-later

//! Legacy character and control byte encoding.

use alloc::vec::Vec;

use corvnox_types::Modifiers;

use crate::keyboard::{has_alt, has_ctrl};

pub(super) fn encode_char(modifiers: Modifiers, ch: char, text: Option<&str>, out: &mut Vec<u8>) {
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
