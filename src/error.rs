// SPDX-License-Identifier: GPL-3.0-or-later

//! Input encoding errors.

use core::fmt;

/// Errors returned by bounded input encoding operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    /// Input exceeded a documented size cap.
    TooLarge,
    /// The requested encoding is not supported for this event/mode.
    Unsupported,
}

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => formatter.write_str("input is too large"),
            Self::Unsupported => formatter.write_str("unsupported input encoding"),
        }
    }
}

impl core::error::Error for InputError {}
