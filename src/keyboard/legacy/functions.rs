// SPDX-License-Identifier: GPL-3.0-or-later

//! Legacy function key encoding.

use alloc::vec::Vec;

use crate::keyboard::num::push_u32;

pub(super) fn encode_function_key(number: u8, mod_param: u32, out: &mut Vec<u8>) {
    match number {
        1..=4 => {
            let final_byte = match number {
                1 => b'P',
                2 => b'Q',
                3 => b'R',
                _ => b'S',
            };
            if mod_param > 1 {
                out.extend_from_slice(b"\x1b[1;");
                push_u32(out, mod_param);
                out.push(final_byte);
            } else {
                out.extend_from_slice(b"\x1bO");
                out.push(final_byte);
            }
        }
        5..=12 => {
            let code = match number {
                5 => 15,
                6 => 17,
                7 => 18,
                8 => 19,
                9 => 20,
                10 => 21,
                11 => 23,
                _ => 24,
            };
            out.extend_from_slice(b"\x1b[");
            push_u32(out, code);
            if mod_param > 1 {
                out.push(b';');
                push_u32(out, mod_param);
            }
            out.push(b'~');
        }
        _ => {}
    }
}
