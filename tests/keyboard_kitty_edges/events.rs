// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{
    InputModes, KITTY_DISAMBIGUATE, KITTY_REPORT_EVENT_TYPES, KeyCode, KeyEvent, KeyEventKind,
};
use corvnox_types::Modifiers;

use super::encode::encode;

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
