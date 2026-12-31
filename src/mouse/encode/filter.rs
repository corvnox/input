// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse reporting eligibility checks.

use crate::modes::InputModes;
use crate::mouse::event::{MouseButton, MouseEvent, MouseEventKind, MouseMode};

pub(super) fn is_reported(modes: &InputModes, event: &MouseEvent) -> bool {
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
    !(event.kind == MouseEventKind::Release && modes.mouse_mode == MouseMode::X10)
}
