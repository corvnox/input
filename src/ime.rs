// SPDX-License-Identifier: GPL-3.0-or-later

//! IME commit encoding (preedit stays in the frontend).

use alloc::vec::Vec;

pub(crate) fn encode(text: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(text.as_bytes());
}
