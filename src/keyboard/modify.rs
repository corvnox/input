// SPDX-License-Identifier: GPL-3.0-or-later

//! xterm modifyOtherKeys fallback encoding.

use alloc::vec::Vec;

use corvnox_types::Modifiers;

use crate::keyboard::key::{KeyCode, KeyEvent, KeyEventKind};
use crate::keyboard::num::push_u32;

pub(super) fn encode(event: &KeyEvent, out: &mut Vec<u8>) -> bool {
    if event.kind == KeyEventKind::Release {
        return false;
    }
    let KeyCode::Char(ch) = event.code else {
        return false;
    };
    let active =
        event.modifiers.bits() & !(Modifiers::CAPS_LOCK.bits() | Modifiers::NUM_LOCK.bits());
    if active == 0 {
        return false;
    }
    let mut modifier = 1_u32;
    for (flag, bit) in [
        (Modifiers::SHIFT, 1_u32),
        (Modifiers::ALT, 2),
        (Modifiers::CTRL, 4),
        (Modifiers::SUPER, 8),
        (Modifiers::HYPER, 8),
        (Modifiers::META, 8),
    ] {
        if event.modifiers.contains(flag) {
            modifier = modifier.saturating_add(bit);
        }
    }
    out.extend_from_slice(b"\x1b[27;");
    push_u32(out, modifier);
    out.push(b';');
    push_u32(out, u32::from(ch));
    out.push(b'~');
    true
}
