// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse button and modifier code computation.

use corvnox_types::Modifiers;

use crate::mouse::event::{MouseButton, MouseEvent, MouseEventKind};

pub(super) fn event_code(event: &MouseEvent) -> u8 {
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
    code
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
