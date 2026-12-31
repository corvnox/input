// SPDX-License-Identifier: GPL-3.0-or-later

//! Event phase for a key event.

/// Event phase for a key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeyEventKind {
    /// Key pressed.
    #[default]
    Press,
    /// Key auto-repeated.
    Repeat,
    /// Key released.
    Release,
}
