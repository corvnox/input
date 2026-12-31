// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyCode, KeyEvent, KeyEventKind, KeypadKey};
use corvnox_types::Modifiers;

use super::encode::encoded;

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
