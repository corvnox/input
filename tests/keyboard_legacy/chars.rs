// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyEvent};
use corvnox_types::Modifiers;

use super::encode::encoded;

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
