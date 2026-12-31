// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyEvent};
use corvnox_types::Modifiers;

use super::encode::{encode, mods};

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
