// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputModes, MouseEvent};

pub(super) fn encode(modes: &InputModes, event: &MouseEvent) -> (Vec<u8>, bool) {
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    let sent = encoder.encode_mouse(event, &mut out);
    (out, sent)
}
