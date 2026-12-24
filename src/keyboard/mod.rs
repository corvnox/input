// SPDX-License-Identifier: GPL-3.0-or-later

//! Key event encoding: Kitty keyboard protocol, modifyOtherKeys and legacy.

use alloc::vec::Vec;

use crate::modes::InputModes;

pub(crate) mod key;
mod keypad;
mod kitty;
mod legacy;
mod modify;
pub(crate) mod num;
pub(crate) use num::push_u32;

pub use key::{KeyCode, KeyEvent, KeyEventKind, KeypadKey};

/// Encodes one key event according to the current input modes.
pub(crate) fn encode(modes: &InputModes, event: &KeyEvent, out: &mut Vec<u8>) {
    if modes.kitty_enabled() && modes.kitty_flags() != 0 {
        kitty::encode(modes, event, out);
        return;
    }
    if modes.modify_other_keys() > 0 && modify::encode(event, out) {
        return;
    }
    legacy::encode(modes, event, out);
}

pub(crate) fn has_alt(modifiers: corvnox_types::Modifiers) -> bool {
    modifiers.contains(corvnox_types::Modifiers::ALT)
        || modifiers.contains(corvnox_types::Modifiers::META)
}

pub(crate) fn has_ctrl(modifiers: corvnox_types::Modifiers) -> bool {
    modifiers.contains(corvnox_types::Modifiers::CTRL)
}

pub(crate) fn legacy_modifier_param(modifiers: corvnox_types::Modifiers) -> u32 {
    let mut value = 1_u32;
    if modifiers.contains(corvnox_types::Modifiers::SHIFT) {
        value = value.saturating_add(1);
    }
    if modifiers.contains(corvnox_types::Modifiers::ALT)
        || modifiers.contains(corvnox_types::Modifiers::META)
    {
        value = value.saturating_add(2);
    }
    if modifiers.contains(corvnox_types::Modifiers::CTRL) {
        value = value.saturating_add(4);
    }
    if modifiers.contains(corvnox_types::Modifiers::SUPER)
        || modifiers.contains(corvnox_types::Modifiers::HYPER)
    {
        value = value.saturating_add(8);
    }
    value
}
