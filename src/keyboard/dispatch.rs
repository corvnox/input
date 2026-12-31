// SPDX-License-Identifier: GPL-3.0-or-later

//! Key event dispatch across encoding protocols.

use alloc::vec::Vec;

use crate::modes::InputModes;

use super::key::KeyEvent;
use super::{kitty, legacy, modify};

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
