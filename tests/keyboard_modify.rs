// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, KeyCode, KeyEvent, KeyEventKind};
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
fn modify_levels_clamp_and_fallback_to_legacy() {
    let ctrl_a = KeyEvent::char('a', Modifiers::CTRL);
    let mut off = InputModes::new();
    assert_eq!(off.modify_other_keys(), 0);
    assert_eq!(encode(&off, &ctrl_a), &[1]);
    off.set_modify_other_keys(0);
    assert_eq!(encode(&off, &ctrl_a), &[1]);

    let mut level = InputModes::new();
    level.set_modify_other_keys(1);
    assert_eq!(level.modify_other_keys(), 1);
    assert_eq!(encode(&level, &ctrl_a), b"\x1b[27;5;97~");
    level.set_modify_other_keys(2);
    assert_eq!(level.modify_other_keys(), 2);
    assert_eq!(encode(&level, &ctrl_a), b"\x1b[27;5;97~");
    level.set_modify_other_keys(255);
    assert_eq!(level.modify_other_keys(), 2);
}

#[test]
fn modify_format_modifier_mapping_and_caps_num_exclusion() {
    let mut modes = InputModes::new();
    modes.set_modify_other_keys(2);
    let cases: [(Modifiers, u32); 9] = [
        (Modifiers::SHIFT, 2),
        (Modifiers::ALT, 3),
        (Modifiers::CTRL, 5),
        (Modifiers::SUPER, 9),
        (Modifiers::HYPER, 9),
        (Modifiers::META, 9),
        (mods(&[Modifiers::SHIFT, Modifiers::ALT]), 4),
        (mods(&[Modifiers::ALT, Modifiers::CTRL]), 7),
        (
            mods(&[
                Modifiers::SHIFT,
                Modifiers::ALT,
                Modifiers::CTRL,
                Modifiers::SUPER,
                Modifiers::HYPER,
                Modifiers::META,
            ]),
            32,
        ),
    ];
    for (modifiers, param) in cases {
        let expected = format!("\x1b[27;{param};97~");
        assert_eq!(
            encode(&modes, &KeyEvent::char('a', modifiers)),
            expected.as_bytes()
        );
    }

    let locks = mods(&[Modifiers::CAPS_LOCK, Modifiers::NUM_LOCK]);
    assert_eq!(encode(&modes, &KeyEvent::char('a', locks)), b"a");
    let ctrl_with_locks = mods(&[Modifiers::CTRL, Modifiers::CAPS_LOCK, Modifiers::NUM_LOCK]);
    assert_eq!(
        encode(&modes, &KeyEvent::char('a', ctrl_with_locks)),
        b"\x1b[27;5;97~"
    );
    assert_eq!(
        encode(&modes, &KeyEvent::char('é', Modifiers::SHIFT)),
        b"\x1b[27;2;233~"
    );

    let mut with_text = KeyEvent::char('a', mods(&[Modifiers::CTRL, Modifiers::ALT]));
    with_text.text = Some("x".into());
    assert_eq!(encode(&modes, &with_text), b"\x1b[27;7;97~");
}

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
