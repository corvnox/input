// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{
    InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_ALTERNATE_KEYS, KITTY_ASSOCIATED_TEXT,
    KITTY_DISAMBIGUATE, KITTY_REPORT_EVENT_TYPES, KeyCode, KeyEvent, KeyEventKind,
};
use corvnox_types::Modifiers;

use super::encode::encode;

#[test]
fn kitty_default_text_and_modified_escape() {
    let mut modes = InputModes::new();
    modes.kitty_push(KITTY_DISAMBIGUATE);
    assert_eq!(
        encode(&modes, &KeyEvent::char('a', Modifiers::empty())),
        b"a"
    );
    assert_eq!(
        encode(&modes, &KeyEvent::char('a', Modifiers::CTRL)),
        b"\x1b[97;5u"
    );
    assert_eq!(
        encode(&modes, &KeyEvent::new(KeyCode::Escape, Modifiers::empty())),
        b"\x1b[27;1u"
    );
    assert_eq!(
        encode(&modes, &KeyEvent::new(KeyCode::Up, Modifiers::empty())),
        b"\x1b[57352;1u"
    );
    assert_eq!(
        encode(&modes, &KeyEvent::new(KeyCode::F(1), Modifiers::SHIFT)),
        b"\x1b[57364;2u"
    );
}

#[test]
fn kitty_all_keys_event_types_alternate_and_text() {
    let mut modes = InputModes::new();
    modes.kitty_push(
        KITTY_ALL_KEYS_AS_ESCAPES
            | KITTY_REPORT_EVENT_TYPES
            | KITTY_ALTERNATE_KEYS
            | KITTY_ASSOCIATED_TEXT,
    );
    let mut press = KeyEvent::char('a', Modifiers::empty());
    press.text = Some("a".into());
    assert_eq!(encode(&modes, &press), b"\x1b[97;1:1;97u");
    let mut repeat = press.clone();
    repeat.kind = KeyEventKind::Repeat;
    assert_eq!(encode(&modes, &repeat), b"\x1b[97;1:2;97u");
    let mut release = press.clone();
    release.kind = KeyEventKind::Release;
    assert_eq!(encode(&modes, &release), b"\x1b[97;1:3;97u");

    let mut alt = KeyEvent::char('a', Modifiers::empty());
    alt.shifted = Some(KeyCode::Char('A'));
    alt.base = Some(KeyCode::Char('a'));
    assert_eq!(encode(&modes, &alt), b"\x1b[97:65:97;1:1u");

    let mut text = KeyEvent::char('a', Modifiers::ALT);
    text.text = Some("é".into());
    assert_eq!(encode(&modes, &text), b"\x1b[97;3:1;233u");

    let mut no_release = InputModes::new();
    no_release.kitty_push(KITTY_DISAMBIGUATE);
    let mut ignored = press;
    ignored.kind = KeyEventKind::Release;
    assert!(encode(&no_release, &ignored).is_empty());
}
