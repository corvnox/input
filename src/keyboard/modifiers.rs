// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared modifier helpers for key encoding.

use corvnox_types::Modifiers;

pub(crate) fn has_alt(modifiers: Modifiers) -> bool {
    modifiers.contains(Modifiers::ALT) || modifiers.contains(Modifiers::META)
}

pub(crate) fn has_ctrl(modifiers: Modifiers) -> bool {
    modifiers.contains(Modifiers::CTRL)
}

pub(crate) fn legacy_modifier_param(modifiers: Modifiers) -> u32 {
    let mut value = 1_u32;
    if modifiers.contains(Modifiers::SHIFT) {
        value = value.saturating_add(1);
    }
    if modifiers.contains(Modifiers::ALT) || modifiers.contains(Modifiers::META) {
        value = value.saturating_add(2);
    }
    if modifiers.contains(Modifiers::CTRL) {
        value = value.saturating_add(4);
    }
    if modifiers.contains(Modifiers::SUPER) || modifiers.contains(Modifiers::HYPER) {
        value = value.saturating_add(8);
    }
    value
}
