// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{
    InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_ALTERNATE_KEYS, KITTY_ASSOCIATED_TEXT,
    KITTY_DISAMBIGUATE, KeyCode, KeyEvent,
};
use corvnox_types::Modifiers;

use super::encode::encode;

#[test]
fn kitty_alternate_fields_and_flag_gate() {
    let mut modes = InputModes::new();
    modes.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES | KITTY_ALTERNATE_KEYS);
    let base = KeyEvent::char('a', Modifiers::empty());
    assert_eq!(encode(&modes, &base), b"\x1b[97;1u");

    let mut shifted = base.clone();
    shifted.shifted = Some(KeyCode::Char('A'));
    assert_eq!(encode(&modes, &shifted), b"\x1b[97:65:;1u");
    let mut only_base = base.clone();
    only_base.base = Some(KeyCode::Char('a'));
    assert_eq!(encode(&modes, &only_base), b"\x1b[97::97;1u");
    let mut both = base;
    both.shifted = Some(KeyCode::Char('A'));
    both.base = Some(KeyCode::Char('a'));
    assert_eq!(encode(&modes, &both), b"\x1b[97:65:97;1u");

    let mut no_alt = InputModes::new();
    no_alt.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    assert_eq!(encode(&no_alt, &both), b"\x1b[97;1u");

    let mut f1 = KeyEvent::new(KeyCode::F(1), Modifiers::empty());
    f1.shifted = Some(KeyCode::Char('!'));
    assert_eq!(encode(&modes, &f1), b"\x1b[57364:33:;1u");
}

#[test]
fn kitty_associated_text_code_points_and_flags() {
    let mut modes = InputModes::new();
    modes.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES | KITTY_ASSOCIATED_TEXT);
    let mut event = KeyEvent::char('a', Modifiers::empty());
    assert_eq!(encode(&modes, &event), b"\x1b[97;1u");
    event.text = Some("aé😀".into());
    assert_eq!(
        encode(&modes, &event),
        "\x1b[97;1;97:233:128512u".as_bytes()
    );

    let mut alt = KeyEvent::char('a', Modifiers::ALT);
    alt.text = Some("x".into());
    assert_eq!(encode(&modes, &alt), b"\x1b[97;3;120u");

    let mut without = InputModes::new();
    without.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    assert_eq!(encode(&without, &event), b"\x1b[97;1u");

    let mut direct = InputModes::new();
    direct.kitty_push(KITTY_DISAMBIGUATE | KITTY_ASSOCIATED_TEXT);
    let mut plain = KeyEvent::char('a', Modifiers::empty());
    plain.text = Some("é".into());
    assert_eq!(encode(&direct, &plain), "é".as_bytes());
}
