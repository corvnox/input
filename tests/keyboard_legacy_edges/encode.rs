// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, KeyCode, KeyEvent, KeypadKey};
use corvnox_types::Modifiers;

pub(super) fn encode(modes: &InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}

pub(super) fn keypad(modes: &InputModes, key: KeypadKey) -> Vec<u8> {
    encode(
        modes,
        &KeyEvent::new(KeyCode::Keypad(key), Modifiers::empty()),
    )
}
