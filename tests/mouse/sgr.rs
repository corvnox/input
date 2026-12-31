// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

use super::encode::encode;

#[test]
fn sgr_press_release_wheel_and_modifiers() {
    let mut modes = InputModes::new();
    modes.mouse_mode = MouseMode::Normal;
    modes.mouse_sgr = true;
    let pos = CellPos::new(0, 0);
    let (out, sent) = encode(
        &modes,
        &MouseEvent::new(
            MouseEventKind::Press,
            MouseButton::Left,
            pos,
            Modifiers::empty(),
        ),
    );
    assert!(sent);
    assert_eq!(out, b"\x1b[<0;1;1M");
    let (out, sent) = encode(
        &modes,
        &MouseEvent::new(
            MouseEventKind::Release,
            MouseButton::Left,
            pos,
            Modifiers::empty(),
        ),
    );
    assert!(sent);
    assert_eq!(out, b"\x1b[<0;1;1m");
    let (out, sent) = encode(
        &modes,
        &MouseEvent::new(
            MouseEventKind::Press,
            MouseButton::WheelUp,
            pos,
            Modifiers::empty(),
        ),
    );
    assert!(sent);
    assert_eq!(out, b"\x1b[<64;1;1M");
    let (out, sent) = encode(
        &modes,
        &MouseEvent::new(
            MouseEventKind::Press,
            MouseButton::Left,
            pos,
            Modifiers::CTRL,
        ),
    );
    assert!(sent);
    assert_eq!(out, b"\x1b[<16;1;1M");
    let (out, sent) = encode(
        &modes,
        &MouseEvent::new(
            MouseEventKind::Press,
            MouseButton::Left,
            CellPos::new(300, 400),
            Modifiers::empty(),
        ),
    );
    assert!(sent);
    assert_eq!(out, b"\x1b[<0;401;301M");
}
