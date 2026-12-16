// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Look options for the Adwaita (GNOME, libadwaita) look.
//!
//! A look option is a setting only one look reads; every other look ignores
//! it silently. This module exists in every build, whichever looks are
//! compiled in, so code that uses it needs no `cfg`: the same code draws the
//! options on GNOME, ignores them on macOS, and draws them again when you
//! preview the Adwaita look on a Mac with `GPUI_VERNACULAR_LOOK=adwaita`.
//!
//! See `docs/guide/button.md` and `docs/guide/bottom-bar.md`, "Adwaita look
//! options", and `docs/vision.md`, "Shared API and look options".
//!
//! ```ignore
//! use gpui_vernacular::adwaita::{BarText, BottomBarExt, ButtonExt, ButtonStyle};
//!
//! BottomBar::new()
//!     .start(Button::new("Add").adwaita_style(ButtonStyle::Opaque))
//!     .end("3 items")
//!     .adwaita_text(BarText::Caption)
//! ```

use gpui::Hsla;

use crate::{BottomBar, Button};

/// How a [`Button`] is filled in the Adwaita look: libadwaita's button style
/// classes.
///
/// libadwaita's `.flat` is shared API: [`Button::flat`]. A style other than
/// [`Raised`](ButtonStyle::Raised) wins over it, so an `Opaque` button stays
/// opaque even when it is also flat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum ButtonStyle {
    /// The usual button: a translucent fill of the label color.
    #[default]
    Raised,
    /// A solid fill mixed from the window colors (`.opaque`), for buttons
    /// over content of any color.
    Opaque,
    /// A solid fill in colors the app picks (`.opaque` with custom colors,
    /// as libadwaita documents it), for buttons that need a color of their
    /// own.
    OpaqueColors {
        /// The fill.
        background: Hsla,
        /// The label, also mixed into the hover fill as in libadwaita.
        text: Hsla,
    },
    /// White on dark translucent black (`.osd`), for buttons drawn over
    /// images or video.
    Osd,
}

/// The shape of a [`Button`] in the Adwaita look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ButtonShape {
    /// Rounded corners (9 px).
    #[default]
    Rounded,
    /// Fully rounded ends and more padding (`.pill`): 44 px tall, for the
    /// main action of a page such as "Get Started".
    Pill,
    /// A circle at least 34 px wide (`.circular`), for one character or a
    /// short label.
    Circular,
}

/// Adwaita look options for [`Button`].
pub trait ButtonExt {
    /// How the button is filled when the Adwaita look is active. Other
    /// looks ignore it.
    fn adwaita_style(self, style: ButtonStyle) -> Self;
    /// The button's shape when the Adwaita look is active. Other looks
    /// ignore it.
    fn adwaita_shape(self, shape: ButtonShape) -> Self;
}

impl ButtonExt for Button {
    fn adwaita_style(mut self, style: ButtonStyle) -> Self {
        self.adwaita.style = style;
        self
    }

    fn adwaita_shape(mut self, shape: ButtonShape) -> Self {
        self.adwaita.shape = shape;
        self
    }
}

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

/// How a [`BottomBar`] is set off from the content above it in the Adwaita
/// look: `AdwToolbarView`'s bottom bar styles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BarStyle {
    /// The header bar background and a 1 px line above
    /// (`ADW_TOOLBAR_RAISED_BORDER`).
    #[default]
    RaisedBorder,
    /// The header bar background and a soft shadow above
    /// (`ADW_TOOLBAR_RAISED`).
    Raised,
    /// No background or line (`ADW_TOOLBAR_FLAT`, libadwaita's default).
    /// libadwaita shows a shadow above the bar while content is scrolled
    /// under it; tell the bar when that is so.
    Flat {
        /// Whether content continues below the bar's top edge, for example
        /// a list not scrolled to its end.
        content_under: bool,
    },
}

/// Adwaita look options for [`BottomBar`].
pub trait BottomBarExt {
    /// How plain text in the whole bar is drawn when the Adwaita look is
    /// active. Other looks ignore it.
    fn adwaita_text(self, text: BarText) -> Self;
    /// How the bar is set off from the content when the Adwaita look is
    /// active. Other looks ignore it.
    fn adwaita_style(self, style: BarStyle) -> Self;
}

impl BottomBarExt for BottomBar {
    fn adwaita_text(mut self, text: BarText) -> Self {
        self.adwaita.text = text;
        self
    }

    fn adwaita_style(mut self, style: BarStyle) -> Self {
        self.adwaita.style = style;
        self
    }
}

/// The Adwaita look options a [`Button`] stores.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(look_adwaita), allow(dead_code))]
pub(crate) struct ButtonOptions {
    pub(crate) style: ButtonStyle,
    pub(crate) shape: ButtonShape,
}

/// The Adwaita look options a [`BottomBar`] stores.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(look_adwaita), allow(dead_code))]
pub(crate) struct BarOptions {
    pub(crate) text: BarText,
    pub(crate) style: BarStyle,
}
