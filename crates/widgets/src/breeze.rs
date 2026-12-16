// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Look options for the Breeze (KDE Plasma) look.
//!
//! A look option is a setting only one look reads; every other look ignores
//! it silently. This module exists in every build, whichever looks are
//! compiled in, so code that uses it needs no `cfg`: the same code draws the
//! options on KDE Plasma, ignores them on macOS, and draws them again when
//! you preview the Breeze look with `GPUI_VERNACULAR_LOOK=breeze`.
//!
//! See `docs/guide/button.md` and `docs/guide/bottom-bar.md`, "Breeze look
//! options", and `docs/vision.md`, "Shared API and look options".
//!
//! ```ignore
//! use gpui_vernacular::breeze::{BarStyle, BottomBarExt, ButtonExt};
//!
//! BottomBar::new()
//!     .start(Button::new("Update").breeze_neutral_highlight(true))
//!     .end("3 items")
//!     .breeze_style(BarStyle::Footer)
//! ```
//!
//! The Adwaita module has traits of the same names; to use both, import
//! them anonymously: `use gpui_vernacular::{adwaita::ButtonExt as _,
//! breeze::ButtonExt as _};`.

use crate::{BottomBar, Button};

/// Breeze look options for [`Button`].
pub trait ButtonExt {
    /// Fully rounded ends instead of Breeze's 5 px corners, like a Qt
    /// button with the `_kde_round_button` property. Other looks ignore it.
    fn breeze_round(self, round: bool) -> Self;
    /// An orange outline that draws attention to the button, like a Qt
    /// button with the `_kde_highlight_neutral` property, for an action the
    /// user should notice, such as "Update". The color is the color
    /// scheme's neutral text color. Other looks ignore it.
    fn breeze_neutral_highlight(self, highlight: bool) -> Self;
}

impl ButtonExt for Button {
    fn breeze_round(mut self, round: bool) -> Self {
        self.breeze.round = round;
        self
    }

    fn breeze_neutral_highlight(mut self, highlight: bool) -> Self {
        self.breeze.neutral_highlight = highlight;
        self
    }
}

/// Which KDE bar a [`BottomBar`] copies in the Breeze look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BarStyle {
    /// A `QStatusBar`, as in Dolphin, Okular or Kate: as tall as its
    /// contents, a separator above, the normal text color.
    #[default]
    StatusBar,
    /// The footer `ToolBar` of a Kirigami page, as in Kirigami apps: at
    /// least 48 px tall with 4 px padding, and a separator above.
    Footer,
}

/// Breeze look options for [`BottomBar`].
pub trait BottomBarExt {
    /// Which KDE bar the bar copies when the Breeze look is active. Other
    /// looks ignore it.
    fn breeze_style(self, style: BarStyle) -> Self;
}

impl BottomBarExt for BottomBar {
    fn breeze_style(mut self, style: BarStyle) -> Self {
        self.breeze.style = style;
        self
    }
}

/// The Breeze look options a [`Button`] stores.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(look_breeze), allow(dead_code))]
pub(crate) struct ButtonOptions {
    pub(crate) round: bool,
    pub(crate) neutral_highlight: bool,
}

/// The Breeze look options a [`BottomBar`] stores.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(look_breeze), allow(dead_code))]
pub(crate) struct BarOptions {
    pub(crate) style: BarStyle,
}
