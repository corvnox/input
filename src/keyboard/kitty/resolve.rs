// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty event type and key code resolution.

use corvnox_types::Modifiers;

use crate::keyboard::key::{KeyCode, KeyEvent, KeyEventKind};
use crate::modes::KITTY_ALL_KEYS_AS_ESCAPES;

use super::codes::{functional_code, keypad_code};

pub(super) fn event_type(kind: KeyEventKind, report_events: bool) -> Option<u32> {
    match kind {
        KeyEventKind::Press => Some(1),
        KeyEventKind::Repeat => Some(if report_events { 2 } else { 1 }),
        KeyEventKind::Release => {
            if report_events {
                Some(3)
            } else {
                None
            }
        }
    }
}

pub(super) fn resolve_key(
    event: &KeyEvent,
    flags: u16,
    report_events: bool,
) -> Option<(u32, bool)> {
    match event.code {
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
            Some((u32::from(ch), escape))
        }
        KeyCode::Keypad(key) => Some((keypad_code(key)?, true)),
        other => Some((functional_code(other)?, true)),
    }
}
