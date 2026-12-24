// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse tracking types.

use corvnox_types::{CellPos, Modifiers};

/// Active mouse tracking mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MouseMode {
    /// Mouse reporting disabled.
    #[default]
    Off,
    /// X10 compatibility mode (`?9`).
    X10,
    /// VT200 normal tracking (`?1000`).
    Normal,
    /// Button-event tracking (`?1002`).
    ButtonEvent,
    /// Any-event tracking (`?1003`).
    AnyEvent,
}

/// Mouse button identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    /// Left button.
    Left,
    /// Middle button.
    Middle,
    /// Right button.
    Right,
    /// No button (motion only).
    None,
    /// Wheel up.
    WheelUp,
    /// Wheel down.
    WheelDown,
    /// Wheel left.
    WheelLeft,
    /// Wheel right.
    WheelRight,
}

/// Mouse event phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseEventKind {
    /// Button press.
    Press,
    /// Button release.
    Release,
    /// Pointer motion.
    Motion,
}

/// Host mouse event in zero-based cell coordinates (and optional pixels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseEvent {
    /// Event phase.
    pub kind: MouseEventKind,
    /// Button involved (or `None` for bare motion).
    pub button: MouseButton,
    /// Zero-based cell position.
    pub position: CellPos,
    /// Optional zero-based pixel position for pixel mouse mode.
    pub pixel: Option<(u32, u32)>,
    /// Modifier state.
    pub modifiers: Modifiers,
}

impl MouseEvent {
    /// Creates a mouse event.
    #[must_use]
    pub fn new(
        kind: MouseEventKind,
        button: MouseButton,
        position: CellPos,
        modifiers: Modifiers,
    ) -> Self {
        Self {
            kind,
            button,
            position,
            pixel: None,
            modifiers,
        }
    }
}
