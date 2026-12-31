// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

use super::encode::encode;

#[test]
fn mouse_modes_and_legacy_limits() {
    let event = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(10, 20),
        Modifiers::empty(),
    );
    let mut modes = InputModes::new();
    assert_eq!(encode(&modes, &event), (Vec::new(), false));
    modes.mouse_mode = MouseMode::Normal;
    assert_eq!(encode(&modes, &event).0, b"\x1b[M\x20\x35\x2b");
    let mut motion = event;
    motion.kind = MouseEventKind::Motion;
    assert!(!encode(&modes, &motion).1);
    modes.mouse_mode = MouseMode::ButtonEvent;
    motion.button = MouseButton::Left;
    assert!(encode(&modes, &motion).1);
    motion.button = MouseButton::None;
    assert!(!encode(&modes, &motion).1);
    modes.mouse_mode = MouseMode::AnyEvent;
    assert!(encode(&modes, &motion).1);
    modes.mouse_mode = MouseMode::X10;
    let release = MouseEvent::new(
        MouseEventKind::Release,
        MouseButton::Left,
        event.position,
        Modifiers::empty(),
    );
    assert!(!encode(&modes, &release).1);
    let far = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(223, 0),
        Modifiers::empty(),
    );
    assert!(!encode(&modes, &far).1);
}
