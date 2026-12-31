// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse protocol encoding (X10, VT200, SGR, urxvt, pixel).

mod code;
mod coordinates;
mod dispatch;
mod filter;
mod protocol;

pub(crate) use dispatch::encode;
