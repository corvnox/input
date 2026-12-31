// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse encoding dispatch.

use alloc::vec::Vec;

use crate::modes::InputModes;
use crate::mouse::event::MouseEvent;

use super::code::event_code;
use super::coordinates::coordinates;
use super::filter::is_reported;
use super::protocol::write;

pub(crate) fn encode(modes: &InputModes, event: &MouseEvent, out: &mut Vec<u8>) -> bool {
    if !is_reported(modes, event) {
        return false;
    }
    let Some((x, y)) = coordinates(modes, event) else {
        return false;
    };
    let code = event_code(event);
    write(modes, event, code, x, y, out)
}
