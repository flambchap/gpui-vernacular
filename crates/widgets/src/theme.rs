// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Colors and fonts for the active look and system appearance.

use gpui::{App, Hsla, Pixels, SharedString, Window, WindowAppearance};

use crate::look::{Look, look};
use crate::looks;

/// Light or dark, following the operating system setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Appearance {
    Light,
    Dark,
}

impl From<WindowAppearance> for Appearance {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Appearance::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Appearance::Dark,
        }
    }
}

/// Everything a widget needs to draw itself in the current look and
/// appearance. Apps can use it too, e.g. for the window background.
#[derive(Clone, Debug)]
pub struct Theme {
    pub look: Look,
    pub appearance: Appearance,
    pub colors: Colors,
    /// The platform's default UI font for dialogs.
    pub font_family: SharedString,
    /// Size of regular control text.
    pub font_size: Pixels,
}

#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub window_background: Hsla,
    pub text: Hsla,
    pub text_disabled: Hsla,
    pub button: ButtonColors,
    pub bottom_bar: BottomBarColors,
}

#[derive(Clone, Copy, Debug)]
pub struct ButtonColors {
    pub fill: Hsla,
    /// Under the pointer. Looks without a hover effect (macOS) use `fill`.
    pub fill_hover: Hsla,
    pub fill_pressed: Hsla,
    pub fill_disabled: Hsla,
    pub text: Hsla,
    pub text_disabled: Hsla,
}

/// Colors of a [`BottomBar`](crate::BottomBar).
#[derive(Clone, Copy, Debug)]
pub struct BottomBarColors {
    pub background: Hsla,
    /// The hairline between the window's content and the bar.
    pub separator: Hsla,
    /// Plain text placed in the bar.
    pub text: Hsla,
}

impl Theme {
    /// The theme for a look and appearance.
    ///
    /// This is the single place colors and fonts are looked up. Colors come
    /// from each look's built-in tables, or from the user's platform palette
    /// where the look reads one (Breeze on Linux, see
    /// `docs/design/platform-palette.md`); the font from the user's settings
    /// where the look reads them (Adwaita and Breeze on Linux, see
    /// `docs/design/fonts.md`). `init` and `set_look` read these beforehand,
    /// so this does no system calls.
    pub fn resolve(look: Look, appearance: Appearance, cx: &App) -> Theme {
        match look {
            #[cfg(look_macos)]
            Look::MacOs => looks::macos::theme(appearance),
            #[cfg(look_adwaita)]
            Look::Adwaita => looks::adwaita::theme(appearance, cx),
            #[cfg(look_breeze)]
            Look::Breeze => looks::breeze::theme(appearance, cx),
        }
    }

    /// The theme for the app's active look and this window's appearance.
    pub fn current(window: &Window, cx: &App) -> Theme {
        Theme::resolve(look(cx), window.appearance().into(), cx)
    }
}
