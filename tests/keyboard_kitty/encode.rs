// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, KeyEvent};

pub(super) fn encode(modes: &InputModes, event: &KeyEvent) -> Vec<u8> {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_key(event, &mut out);
    out
}
