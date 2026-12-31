// SPDX-License-Identifier: GPL-3.0-or-later

//! urxvt, SGR, pixel and legacy mouse protocol writers.

use alloc::vec::Vec;

use crate::keyboard::push_u32;
use crate::modes::InputModes;
use crate::mouse::event::{MouseEvent, MouseEventKind};

pub(super) fn write(
    modes: &InputModes,
    event: &MouseEvent,
    code: u8,
    x: u32,
    y: u32,
    out: &mut Vec<u8>,
) -> bool {
    if modes.mouse_urxvt && !modes.mouse_sgr && !modes.mouse_pixel {
        let urxvt_button = if event.kind == MouseEventKind::Release {
            3
        } else {
            code
        };
        out.extend_from_slice(b"\x1b[");
        push_u32(out, u32::from(urxvt_button));
        out.push(b';');
        push_u32(out, x);
        out.push(b';');
        push_u32(out, y);
        out.push(b'M');
        return true;
    }

    if modes.mouse_sgr || modes.mouse_pixel {
        let final_byte = if event.kind == MouseEventKind::Release {
            b'm'
        } else {
            b'M'
        };
        out.extend_from_slice(b"\x1b[<");
        push_u32(out, u32::from(code));
        out.push(b';');
        push_u32(out, x);
        out.push(b';');
        push_u32(out, y);
        out.push(final_byte);
        return true;
    }

    if x > 223 || y > 223 {
        return false;
    }
    let Some(cb) = code.checked_add(32) else {
        return false;
    };
    let Ok(cx) = u8::try_from(x.saturating_add(32)) else {
        return false;
    };
    let Ok(cy) = u8::try_from(y.saturating_add(32)) else {
        return false;
    };
    out.extend_from_slice(b"\x1b[M");
    out.push(cb);
    out.push(cx);
    out.push(cy);
    true
}
