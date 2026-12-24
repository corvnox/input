// SPDX-License-Identifier: GPL-3.0-or-later

//! Bracketed paste encoding with a hard size cap.

use alloc::vec::Vec;

use crate::InputError;
use crate::modes::InputModes;

/// Maximum accepted paste payload in bytes (1 MiB).
pub const MAX_PASTE_BYTES: usize = 1_048_576;

pub(crate) fn encode(modes: &InputModes, text: &[u8], out: &mut Vec<u8>) -> Result<(), InputError> {
    if text.len() > MAX_PASTE_BYTES {
        return Err(InputError::TooLarge);
    }
    if modes.bracketed_paste {
        out.extend_from_slice(b"\x1b[200~");
        out.extend_from_slice(text);
        out.extend_from_slice(b"\x1b[201~");
    } else {
        out.extend_from_slice(text);
    }
    Ok(())
}
