// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};

fn encode(modes: &InputModes, event: &MouseEvent) -> (Vec<u8>, bool) {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    let sent = encoder.encode_mouse(event, &mut out);
    (out, sent)
}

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

#[test]
fn mouse_buttons_modifiers_and_legacy_boundary() {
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
