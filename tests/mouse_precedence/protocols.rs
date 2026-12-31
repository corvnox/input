// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

use super::encode::encode;

#[test]
fn mouse_protocol_precedence_and_reserved_utf8() {
    let press = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Right,
        CellPos::new(0, 0),
        Modifiers::empty(),
    );
    let mut modes = InputModes::new();
    modes.mouse_mode = MouseMode::Normal;
    modes.mouse_urxvt = true;
    modes.mouse_sgr = true;
    assert_eq!(encode(&modes, &press), (b"\x1b[<2;1;1M".to_vec(), true));

    modes.mouse_sgr = false;
    modes.mouse_pixel = true;
    let mut pixel = press;
    pixel.pixel = Some((99, 49));
    assert_eq!(encode(&modes, &pixel), (b"\x1b[<2;100;50M".to_vec(), true));
    pixel.pixel = None;
    assert_eq!(encode(&modes, &pixel), (Vec::new(), false));

    let mut urxvt = InputModes::new();
    urxvt.mouse_mode = MouseMode::Normal;
    urxvt.mouse_urxvt = true;
    urxvt.mouse_utf8 = true;
    assert_eq!(encode(&urxvt, &press).0, b"\x1b[2;1;1M");
    let release = MouseEvent::new(
        MouseEventKind::Release,
        MouseButton::Right,
        CellPos::new(0, 0),
        Modifiers::SHIFT,
    );
    assert_eq!(encode(&urxvt, &release).0, b"\x1b[3;1;1M");

    let mut utf8 = InputModes::new();
    utf8.mouse_mode = MouseMode::Normal;
    utf8.mouse_utf8 = true;
    let moved = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(10, 20),
        Modifiers::empty(),
    );
    assert_eq!(encode(&utf8, &moved).0, b"\x1b[M\x20\x35\x2b");
}
