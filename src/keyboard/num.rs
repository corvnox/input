// SPDX-License-Identifier: GPL-3.0-or-later

//! Small allocation-free integer formatting into byte buffers.

use alloc::vec::Vec;

pub(crate) fn push_u32(out: &mut Vec<u8>, mut value: u32) {
    let mut digits = [0_u8; 10];
    let mut index = digits.len();
    if value == 0 {
        out.push(b'0');
        return;
    }
    while value > 0 {
        let digit = u8::try_from(value % 10).unwrap_or(0);
        index = index.saturating_sub(1);
        if let Some(slot) = digits.get_mut(index) {
            *slot = b'0' + digit;
        }
        value /= 10;
    }
    if let Some(slice) = digits.get(index..) {
        out.extend_from_slice(slice);
    }
}
