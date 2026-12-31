// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, KeyEvent};
use corvnox_types::Modifiers;

pub(super) fn encode(modes: &InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}

pub(super) fn mods(flags: &[Modifiers]) -> Modifiers {
    let mut modifiers = Modifiers::empty();
    for &flag in flags {
        modifiers.insert(flag);
    }
    modifiers
}
