// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Look options for the Adwaita (GNOME, libadwaita) look.
//!
//! A look option is a setting only one look reads; every other look ignores
//! it silently. This module exists only in builds that compile the Adwaita
//! look in: every Linux and other Unix build, and debug builds anywhere. Put
//! the code that uses it behind
//! `#[cfg(all(unix, not(target_os = "macos")))]` in your app.
//!
//! See `docs/guide/bottom-bar.md`, "Adwaita look options", and
//! `docs/vision.md`, "Shared API and look options".
//!
//! ```ignore
//! #[cfg(all(unix, not(target_os = "macos")))]
//! fn status_bar(bar: BottomBar) -> BottomBar {
//!     use gpui_vernacular::adwaita::{BarText, BottomBarExt};
//!     bar.adwaita_text(BarText::Caption)
//! }
//!
//! #[cfg(not(all(unix, not(target_os = "macos"))))]
//! fn status_bar(bar: BottomBar) -> BottomBar {
//!     bar
//! }
//! ```

use crate::BottomBar;

/// How a [`BottomBar`] draws plain text in the Adwaita look. Either way the
/// text is dimmed (libadwaita's `.dim-label`), as secondary text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BarText {
    /// The regular UI font size (libadwaita `.dim-label`).
    #[default]
    Regular,
    /// Smaller text (libadwaita `.caption.dim-label`, 82 % of the UI font).
    Caption,
}

/// Adwaita look options for [`BottomBar`].
pub trait BottomBarExt {
    /// How plain text in the whole bar is drawn when the Adwaita look is
    /// active. Other looks ignore it.
    fn adwaita_text(self, text: BarText) -> Self;
}

impl BottomBarExt for BottomBar {
    fn adwaita_text(mut self, text: BarText) -> Self {
        self.adwaita_text = text;
        self
    }
}
