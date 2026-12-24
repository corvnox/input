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
