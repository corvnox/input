// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

use super::encode::encode;

#[test]
fn mouse_motion_and_legacy_boundary() {
    let mut any = InputModes::new();
    any.mouse_mode = MouseMode::AnyEvent;
    let motion = MouseEvent::new(
        MouseEventKind::Motion,
        MouseButton::None,
        CellPos::new(0, 0),
        Modifiers::empty(),
    );
    let (out, sent) = encode(&any, &motion);
    assert!(sent);
    assert_eq!(out, b"\x1b[M\x43\x21\x21");

    let mut legacy = InputModes::new();
    legacy.mouse_mode = MouseMode::Normal;
    let corner = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(222, 222),
        Modifiers::empty(),
    );
    assert_eq!(
        encode(&legacy, &corner),
        (b"\x1b[M\x20\xff\xff".to_vec(), true)
    );
    let row_over = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(223, 222),
        Modifiers::empty(),
    );
    assert_eq!(encode(&legacy, &row_over), (Vec::new(), false));
    let col_over = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(222, 223),
        Modifiers::empty(),
    );
    assert_eq!(encode(&legacy, &col_over), (Vec::new(), false));
    let saturated = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        CellPos::new(usize::MAX, usize::MAX),
        Modifiers::empty(),
    );
    assert_eq!(encode(&legacy, &saturated), (Vec::new(), false));
}
