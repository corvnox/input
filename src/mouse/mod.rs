// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse module wiring.

mod encode;
mod event;

pub(crate) use encode::encode;
pub use event::{MouseButton, MouseEvent, MouseEventKind, MouseMode};
