// SPDX-License-Identifier: GPL-3.0-or-later

//! Focus event encoding.

use alloc::vec::Vec;

use crate::modes::InputModes;

pub(crate) fn encode(modes: &InputModes, focused: bool, out: &mut Vec<u8>) -> bool {
    if !modes.focus_events {
        return false;
    }
    out.extend_from_slice(if focused { b"\x1b[I" } else { b"\x1b[O" });
    true
}
