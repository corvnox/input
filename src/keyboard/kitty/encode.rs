// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty keyboard escape sequence writer.

use alloc::vec::Vec;

use crate::keyboard::key::{KeyCode, KeyEvent};
use crate::keyboard::num::push_u32;
use crate::modes::{
    InputModes, KITTY_ALTERNATE_KEYS, KITTY_ASSOCIATED_TEXT, KITTY_REPORT_EVENT_TYPES,
};

use super::codes::key_number;
use super::modifiers::modifier_param;
use super::resolve::{event_type, resolve_key};

pub(crate) fn encode(modes: &InputModes, event: &KeyEvent, out: &mut Vec<u8>) {
    let flags = modes.kitty_flags();
    let report_events = flags & KITTY_REPORT_EVENT_TYPES != 0;
    let Some(event_type) = event_type(event.kind, report_events) else {
        return;
    };
    let Some((key_code, escape)) = resolve_key(event, flags, report_events) else {
        return;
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
