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

fn mods(flags: &[Modifiers]) -> Modifiers {
    let mut modifiers = Modifiers::empty();
    for &flag in flags {
        modifiers.insert(flag);
    }
    modifiers
}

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

#[test]
fn kitty_event_types_release_repeat_and_textual_modifiers() {
    let mut events = InputModes::new();
    events.kitty_push(KITTY_REPORT_EVENT_TYPES | KITTY_DISAMBIGUATE);
    let press = KeyEvent::char('a', Modifiers::empty());
    assert_eq!(encode(&events, &press), b"a");
    let mut repeat = press.clone();
    repeat.kind = KeyEventKind::Repeat;
    assert_eq!(encode(&events, &repeat), b"\x1b[97;1:2u");
    let mut release = press;
    release.kind = KeyEventKind::Release;
    assert_eq!(encode(&events, &release), b"\x1b[97;1:3u");

    let up = KeyEvent::new(KeyCode::Up, Modifiers::empty());
    assert_eq!(encode(&events, &up), b"\x1b[57352;1:1u");
    let mut up_repeat = up.clone();
    up_repeat.kind = KeyEventKind::Repeat;
    assert_eq!(encode(&events, &up_repeat), b"\x1b[57352;1:2u");
    let mut up_release = up;
    up_release.kind = KeyEventKind::Release;
    assert_eq!(encode(&events, &up_release), b"\x1b[57352;1:3u");

    let mut no_events = InputModes::new();
    no_events.kitty_push(KITTY_DISAMBIGUATE);
    assert_eq!(encode(&no_events, &repeat), b"a");
    assert!(encode(&no_events, &release).is_empty());
    assert_eq!(encode(&no_events, &up_repeat), b"\x1b[57352;1u");
    assert!(encode(&no_events, &up_release).is_empty());

    let shift = KeyEvent::char('a', Modifiers::SHIFT);
    assert_eq!(encode(&no_events, &shift), b"a");
    let mut shift_text = shift;
    shift_text.text = Some("A".into());
    assert_eq!(encode(&no_events, &shift_text), b"A");
    let meta = KeyEvent::char('a', Modifiers::META);
    assert_eq!(encode(&no_events, &meta), b"\x1b[97;33u");
}

#[test]
fn kitty_modifier_bits_and_lock_states() {
    let mut modes = InputModes::new();
    modes.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    let cases: [(&[Modifiers], u32); 10] = [
        (&[Modifiers::SHIFT], 2),
        (&[Modifiers::ALT], 3),
        (&[Modifiers::CTRL], 5),
        (&[Modifiers::SUPER], 9),
        (&[Modifiers::HYPER], 17),
        (&[Modifiers::META], 33),
        (&[Modifiers::CAPS_LOCK], 65),
        (&[Modifiers::NUM_LOCK], 129),
        (&[Modifiers::SHIFT, Modifiers::CTRL], 6),
        (
            &[
                Modifiers::SHIFT,
                Modifiers::ALT,
                Modifiers::CTRL,
                Modifiers::SUPER,
                Modifiers::HYPER,
                Modifiers::META,
                Modifiers::CAPS_LOCK,
                Modifiers::NUM_LOCK,
            ],
            256,
        ),
    ];
    for (flags, param) in cases {
        let expected = format!("\x1b[97;{param}u");
        let event = KeyEvent::char('a', mods(flags));
        assert_eq!(encode(&modes, &event), expected.as_bytes());
    }

    let mut soft = InputModes::new();
    soft.kitty_push(KITTY_DISAMBIGUATE);
    let locks = mods(&[Modifiers::CAPS_LOCK, Modifiers::NUM_LOCK]);
    assert_eq!(encode(&soft, &KeyEvent::char('a', locks)), b"a");
}
