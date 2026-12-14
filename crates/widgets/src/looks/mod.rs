// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! One module per look. Each is compiled only when `build.rs` enables its
//! `look_<name>` cfg.

#[cfg(look_macos)]
pub(crate) mod macos;
