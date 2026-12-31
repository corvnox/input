// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyCode, KeyEvent};
use corvnox_types::Modifiers;

use super::encode::encoded;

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
