// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyCode, KeyEvent};
use corvnox_types::Modifiers;

use super::encode::encode;

#[test]
fn legacy_editing_control_and_function_edges() {
    let empty = Modifiers::empty();
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::Tab, Modifiers::SHIFT)
        ),
        b"\x1b[Z"
    );
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::new(KeyCode::Insert, empty)),
        b"\x1b[2~"
    );
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::new(KeyCode::PageUp, empty)),
        b"\x1b[5~"
    );
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::new(KeyCode::PageDown, empty)),
        b"\x1b[6~"
    );
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::Insert, Modifiers::SHIFT)
        ),
        b"\x1b[2;2~"
    );
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::F(2), Modifiers::ALT)
        ),
        b"\x1b[1;3Q"
    );
    assert_eq!(
        encode(
            &InputModes::new(),
            &KeyEvent::new(KeyCode::F(4), Modifiers::SHIFT)
        ),
        b"\x1b[1;2S"
    );
    assert!(encode(&InputModes::new(), &KeyEvent::new(KeyCode::F(0), empty)).is_empty());
    assert!(encode(&InputModes::new(), &KeyEvent::new(KeyCode::F(13), empty)).is_empty());

    for (ch, expected) in [
        ('@', 0_u8),
        (' ', 0),
        ('\\', 0x1c),
        (']', 0x1d),
        ('^', 0x1e),
        ('_', 0x1f),
        ('?', 0x7f),
        ('Z', 26),
    ] {
        assert_eq!(
            encode(&InputModes::new(), &KeyEvent::char(ch, Modifiers::CTRL)),
            &[expected]
        );
    }
    assert_eq!(
        encode(&InputModes::new(), &KeyEvent::char('-', Modifiers::CTRL)),
        b"-"
    );
    let mut ctrl_text = KeyEvent::char('-', Modifiers::CTRL);
    ctrl_text.text = Some("–".into());
    assert_eq!(encode(&InputModes::new(), &ctrl_text), "–".as_bytes());
}
