// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

use super::encode::encode;

#[test]
fn mouse_buttons_and_modifiers() {
    let mut sgr = InputModes::new();
    sgr.mouse_mode = MouseMode::Normal;
    sgr.mouse_sgr = true;
    for (button, code) in [
        (MouseButton::Middle, 1),
        (MouseButton::Right, 2),
        (MouseButton::None, 3),
        (MouseButton::WheelDown, 65),
        (MouseButton::WheelLeft, 66),
        (MouseButton::WheelRight, 67),
    ] {
        let event = MouseEvent::new(
            MouseEventKind::Press,
            button,
            CellPos::new(0, 0),
            Modifiers::empty(),
        );
        let expected = format!("\x1b[<{code};1;1M");
        assert_eq!(encode(&sgr, &event).0, expected.as_bytes());
    }

    let mut many = Modifiers::SHIFT;
    many.insert(Modifiers::ALT);
    many.insert(Modifiers::CTRL);
    let modified = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(0, 0),
        many,
    );
    assert_eq!(encode(&sgr, &modified), (b"\x1b[<28;1;1M".to_vec(), true));
    let meta = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(0, 0),
        Modifiers::META,
    );
    assert_eq!(encode(&sgr, &meta), (b"\x1b[<8;1;1M".to_vec(), true));
}
