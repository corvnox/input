// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

use super::encode::encode;

#[test]
fn urxvt_and_pixel_protocols() {
    let mut modes = InputModes::new();
    modes.mouse_mode = MouseMode::Normal;
    modes.mouse_urxvt = true;
    let press = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Right,
        CellPos::new(0, 0),
        Modifiers::empty(),
    );
    assert_eq!(encode(&modes, &press).0, b"\x1b[2;1;1M");
    let release = MouseEvent::new(
        MouseEventKind::Release,
        MouseButton::Right,
        CellPos::new(0, 0),
        Modifiers::empty(),
    );
    assert_eq!(encode(&modes, &release).0, b"\x1b[3;1;1M");

    let mut pixel_modes = InputModes::new();
    pixel_modes.mouse_mode = MouseMode::Normal;
    pixel_modes.mouse_pixel = true;
    let mut pixel = press;
    pixel.pixel = Some((99, 49));
    assert_eq!(encode(&pixel_modes, &pixel).0, b"\x1b[<2;100;50M");
    pixel.pixel = None;
    assert!(!encode(&pixel_modes, &pixel).1);
}
