// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, KeyCode, KeyEvent, KeyEventKind, KeypadKey};
use corvnox_types::Modifiers;

fn encoded(modes: InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes);
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}

#[test]
fn legacy_chars_and_control_mappings() {
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('a', Modifiers::empty())),
        b"a"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('é', Modifiers::empty())),
        "é".as_bytes()
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('a', Modifiers::CTRL)),
        &[1]
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('C', Modifiers::CTRL)),
        &[3]
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('[', Modifiers::CTRL)),
        &[0x1b]
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('?', Modifiers::CTRL)),
        &[0x7f]
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::char('a', Modifiers::ALT)),
        b"\x1ba"
    );
    let mut event = KeyEvent::char('a', Modifiers::SHIFT);
    event.text = Some("A".into());
    assert_eq!(encoded(InputModes::new(), &event), b"A");
    let mut ctrl_alt = KeyEvent::char('a', Modifiers::CTRL);
    ctrl_alt.modifiers.insert(Modifiers::ALT);
    assert_eq!(encoded(InputModes::new(), &ctrl_alt), &[0x1b, 1]);
}

#[test]
fn legacy_editing_and_cursor_keys() {
    let empty = Modifiers::empty();
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Enter, empty)),
        b"\r"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Tab, empty)),
        b"\t"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::BackTab, empty)),
        b"\x1b[Z"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Backspace, empty)),
        &[0x7f]
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Escape, empty)),
        &[0x1b]
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Up, empty)),
        b"\x1b[A"
    );
    let mut app = InputModes::new();
    app.application_cursor_keys = true;
    assert_eq!(
        encoded(app.clone(), &KeyEvent::new(KeyCode::Up, empty)),
        b"\x1bOA"
    );
    assert_eq!(
        encoded(app.clone(), &KeyEvent::new(KeyCode::Home, empty)),
        b"\x1bOH"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Home, empty)),
        b"\x1b[H"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::Delete, empty)),
        b"\x1b[3~"
    );
    assert_eq!(
        encoded(
            InputModes::new(),
            &KeyEvent::new(KeyCode::Up, Modifiers::CTRL)
        ),
        b"\x1b[1;5A"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::F(1), empty)),
        b"\x1bOP"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::F(5), empty)),
        b"\x1b[15~"
    );
    assert_eq!(
        encoded(InputModes::new(), &KeyEvent::new(KeyCode::F(12), empty)),
        b"\x1b[24~"
    );
    assert_eq!(
        encoded(
            InputModes::new(),
            &KeyEvent::new(KeyCode::F(5), Modifiers::SHIFT)
        ),
        b"\x1b[15;2~"
    );
}

#[test]
fn legacy_keypad_modes_and_release() {
    let empty = Modifiers::empty();
    let event = KeyEvent::new(KeyCode::Keypad(KeypadKey::Digit(5)), empty);
    assert_eq!(encoded(InputModes::new(), &event), b"5");
    let mut app = InputModes::new();
    app.application_keypad = true;
    assert_eq!(encoded(app.clone(), &event), b"\x1bOu");
    assert_eq!(
        encoded(
            app,
            &KeyEvent::new(KeyCode::Keypad(KeypadKey::Enter), empty)
        ),
        b"\x1bOM"
    );
    let mut release = KeyEvent::char('a', empty);
    release.kind = KeyEventKind::Release;
    assert!(encoded(InputModes::new(), &release).is_empty());
}
