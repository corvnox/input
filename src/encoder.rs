// SPDX-License-Identifier: GPL-3.0-or-later

//! Encoder facade connecting input events to the mode snapshot.

use alloc::vec::Vec;

use crate::keyboard::{self, KeyEvent};
use crate::modes::InputModes;
use crate::mouse::{self, MouseEvent};
use crate::{InputError, focus, ime, paste};

/// Deterministic terminal input encoder.
#[derive(Clone, Debug, Default)]
pub struct InputEncoder {
    modes: InputModes,
}

impl InputEncoder {
    /// Creates an encoder with the supplied mode snapshot.
    #[must_use]
    pub fn new(modes: InputModes) -> Self {
        Self { modes }
    }

    /// Returns the current mode snapshot.
    #[must_use]
    pub fn modes(&self) -> &InputModes {
        &self.modes
    }

    /// Returns mutable access to the mode snapshot (e.g. to apply terminal modes).
    pub fn modes_mut(&mut self) -> &mut InputModes {
        &mut self.modes
    }

    /// Encodes one key event, appending bytes to `out`.
    pub fn encode_key(&self, event: &KeyEvent, out: &mut Vec<u8>) {
        keyboard::encode(&self.modes, event, out);
    }

    /// Encodes one mouse event; returns `false` when the event is not reported.
    pub fn encode_mouse(&self, event: &MouseEvent, out: &mut Vec<u8>) -> bool {
        mouse::encode(&self.modes, event, out)
    }

    /// Encodes a UTF-8 paste with a 1 MiB cap and bracketed-paste wrapping.
    pub fn encode_paste(&self, text: &str, out: &mut Vec<u8>) -> Result<(), InputError> {
        paste::encode(&self.modes, text.as_bytes(), out)
    }

    /// Encodes raw paste bytes with a 1 MiB cap.
    pub fn encode_paste_bytes(&self, text: &[u8], out: &mut Vec<u8>) -> Result<(), InputError> {
        paste::encode(&self.modes, text, out)
    }

    /// Encodes focus in/out when focus reporting is enabled; returns `false` otherwise.
    pub fn encode_focus(&self, focused: bool, out: &mut Vec<u8>) -> bool {
        focus::encode(&self.modes, focused, out)
    }

    /// Encodes committed IME text as UTF-8 bytes.
    pub fn encode_ime_commit(&self, text: &str, out: &mut Vec<u8>) {
        ime::encode(text, out);
    }
}
