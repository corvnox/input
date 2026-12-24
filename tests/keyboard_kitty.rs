// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{
    InputEncoder, InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_ALTERNATE_KEYS,
    KITTY_ASSOCIATED_TEXT, KITTY_DISAMBIGUATE, KITTY_REPORT_EVENT_TYPES, KeyCode, KeyEvent,
    KeyEventKind,
};
use corvnox_types::Modifiers;

fn encode(modes: &InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}

#[test]
fn kitty_stack_push_pop_set_reset() {
    let mut modes = InputModes::new();
    assert!(!modes.kitty_enabled());
    modes.kitty_push(KITTY_DISAMBIGUATE);
    assert!(modes.kitty_enabled());
    assert_eq!(modes.kitty_flags(), 1);
    modes.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    assert_eq!(modes.kitty_flags(), 8);
    assert_eq!(modes.kitty_stack_len(), 2);
    modes.kitty_pop(1);
    assert_eq!(modes.kitty_flags(), 1);
    assert!(modes.kitty_enabled());
    modes.kitty_pop(1);
    assert_eq!(modes.kitty_flags(), 0);
    assert!(!modes.kitty_enabled());
    modes.kitty_pop(5);
    assert_eq!(modes.kitty_flags(), 0);

    for _ in 0..20 {
        modes.kitty_push(1);
    }
    assert_eq!(modes.kitty_stack_len(), 16);
    modes.kitty_reset();
    assert!(!modes.kitty_enabled());
    assert_eq!(modes.kitty_stack_len(), 0);

    modes.kitty_set(1, 1);
    assert_eq!(modes.kitty_flags(), 1);
    modes.kitty_set(2, 2);
    assert_eq!(modes.kitty_flags(), 3);
    modes.kitty_set(1, 3);
    assert_eq!(modes.kitty_flags(), 2);
    modes.kitty_set(4, 9);
    assert_eq!(modes.kitty_flags(), 2);
}

#[test]
fn kitty_stack_partial_pop_and_eviction() {
    let mut modes = InputModes::new();
    modes.kitty_push(1);
    modes.kitty_push(2);
    modes.kitty_push(4);
    assert_eq!(modes.kitty_stack_len(), 3);
    assert_eq!(modes.kitty_flags(), 4);
    modes.kitty_pop(2);
    assert_eq!(modes.kitty_flags(), 1);
    assert!(modes.kitty_enabled());
    assert_eq!(modes.kitty_stack_len(), 1);
    modes.kitty_pop(3);
    assert_eq!(modes.kitty_flags(), 0);
    assert!(!modes.kitty_enabled());
    assert_eq!(modes.kitty_stack_len(), 0);

    let mut full = InputModes::new();
    full.kitty_push(10);
    for flags in 1..=16 {
        full.kitty_push(flags);
    }
    assert_eq!(full.kitty_stack_len(), 16);
    assert_eq!(full.kitty_flags(), 16);
    full.kitty_pop(15);
    assert_eq!(full.kitty_flags(), 1);
    assert_eq!(full.kitty_stack_len(), 1);
    full.kitty_pop(1);
    assert_eq!(full.kitty_flags(), 0);
    assert!(!full.kitty_enabled());
}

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
