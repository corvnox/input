// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse protocol encoding (X10, VT200, SGR, urxvt, pixel).

use alloc::vec::Vec;

use corvnox_types::Modifiers;

use crate::keyboard::push_u32;
use crate::modes::InputModes;

use super::event::{MouseButton, MouseEvent, MouseEventKind, MouseMode};

pub(crate) fn encode(modes: &InputModes, event: &MouseEvent, out: &mut Vec<u8>) -> bool {
    if modes.mouse_mode == MouseMode::Off {
        return false;
    }
    if event.kind == MouseEventKind::Motion {
        match modes.mouse_mode {
            MouseMode::Normal | MouseMode::X10 => return false,
            MouseMode::ButtonEvent if event.button == MouseButton::None => return false,
            _ => {}
        }
    }
    if event.kind == MouseEventKind::Release && modes.mouse_mode == MouseMode::X10 {
        return false;
    }

    let (mut x, mut y) = match modes.mouse_pixel {
        true => match event.pixel {
            Some((px, py)) => (px.saturating_add(1), py.saturating_add(1)),
            None => return false,
        },
        false => (
            u32::try_from(event.position.col)
                .unwrap_or(u32::MAX)
                .saturating_add(1),
            u32::try_from(event.position.row)
                .unwrap_or(u32::MAX)
                .saturating_add(1),
        ),
    };
    if x == 0 {
        x = 1;
    }
    if y == 0 {
        y = 1;
    }

    let mut code = button_code(event.button);
    if event.kind == MouseEventKind::Motion {
        code |= 32;
    }
    if event.modifiers.contains(Modifiers::SHIFT) {
        code |= 4;
    }
    if event.modifiers.contains(Modifiers::ALT) || event.modifiers.contains(Modifiers::META) {
        code |= 8;
    }
    if event.modifiers.contains(Modifiers::CTRL) {
        code |= 16;
    }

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

fn button_code(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        MouseButton::None => 3,
        MouseButton::WheelUp => 64,
        MouseButton::WheelDown => 65,
        MouseButton::WheelLeft => 66,
        MouseButton::WheelRight => 67,
    }
}
