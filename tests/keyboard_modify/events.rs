// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyCode, KeyEvent, KeyEventKind};
use corvnox_types::Modifiers;

use super::encode::encode;

#[test]
fn modify_ignores_release_handles_repeat_and_only_chars() {
    let mut modes = InputModes::new();
    modes.set_modify_other_keys(2);
    let mut press = KeyEvent::char('a', Modifiers::CTRL);
    press.text = Some("x".into());
    let mut repeat = press.clone();
    repeat.kind = KeyEventKind::Repeat;
    assert_eq!(encode(&modes, &repeat), b"\x1b[27;5;97~");
    let mut release = press;
    release.kind = KeyEventKind::Release;
    assert!(encode(&modes, &release).is_empty());

    assert_eq!(
        encode(&modes, &KeyEvent::new(KeyCode::Up, Modifiers::CTRL)),
        b"\x1b[1;5A"
    );
    let mut plain = KeyEvent::char('a', Modifiers::empty());
    plain.text = Some("A".into());
    assert_eq!(encode(&modes, &plain), b"A");

    let mut up_release = KeyEvent::new(KeyCode::Up, Modifiers::CTRL);
    up_release.kind = KeyEventKind::Release;
    assert!(encode(&modes, &up_release).is_empty());
}
