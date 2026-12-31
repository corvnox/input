// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KeyEvent};
use corvnox_types::Modifiers;

use super::encode::encode;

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
