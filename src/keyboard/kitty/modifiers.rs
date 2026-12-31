// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty modifier parameter computation.

use corvnox_types::Modifiers;

pub(super) fn modifier_param(modifiers: Modifiers) -> u32 {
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
