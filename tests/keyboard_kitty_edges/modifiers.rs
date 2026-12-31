// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_DISAMBIGUATE, KeyEvent};
use corvnox_types::Modifiers;

use super::encode::{encode, mods};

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
