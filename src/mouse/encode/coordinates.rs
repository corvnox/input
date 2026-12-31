// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse coordinate extraction in cell or pixel units.

use crate::modes::InputModes;
use crate::mouse::event::MouseEvent;

pub(super) fn coordinates(modes: &InputModes, event: &MouseEvent) -> Option<(u32, u32)> {
    let (mut x, mut y) = match modes.mouse_pixel {
        true => match event.pixel {
            Some((px, py)) => (px.saturating_add(1), py.saturating_add(1)),
            None => return None,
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
    Some((x, y))
}
