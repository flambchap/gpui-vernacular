// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! macOS 26 (Tahoe).
//!
//! Values were measured from real AppKit controls (`NSButton`, bezel style
//! `.push`, control size `.regular`) and `NSColor` in the Aqua and Dark Aqua
//! appearances.

use gpui::{AnyElement, Hsla, div, hsla, prelude::*, px, rgb};

use crate::button::Button;
use crate::look::Look;
use crate::theme::{Appearance, ButtonColors, Colors, Theme};

/// AppKit's system font; GPUI maps it to SF Pro on macOS and to the host's UI
/// font elsewhere.
const FONT_FAMILY: &str = ".SystemUIFont";
/// Regular control text size.
const FONT_SIZE: f32 = 13.;

const BUTTON_HEIGHT: f32 = 24.;
const BUTTON_CORNER_RADIUS: f32 = 6.;
const BUTTON_PADDING_X: f32 = 13.;

fn black(alpha: f32) -> Hsla {
    hsla(0., 0., 0., alpha)
}

fn white(alpha: f32) -> Hsla {
    hsla(0., 0., 1., alpha)
}

pub(crate) fn theme(appearance: Appearance) -> Theme {
    // Buttons and text are a translucent overlay: black on light, white on
    // dark. Alphas are the same in both appearances.
    let (window_background, ink): (Hsla, fn(f32) -> Hsla) = match appearance {
        Appearance::Light => (rgb(0xFFFFFF).into(), black),
        Appearance::Dark => (rgb(0x1E1E1E).into(), white),
    };
    // NSColor.controlTextColor / disabledControlTextColor.
    let text = ink(0.847);
    let text_disabled = ink(0.247);

    Theme {
        look: Look::MacOs,
        appearance,
        colors: Colors {
            window_background,
            text,
            text_disabled,
            button: ButtonColors {
                fill: ink(0.078),
                fill_pressed: ink(0.169),
                fill_disabled: ink(0.039),
                text,
                text_disabled,
            },
        },
        font_family: FONT_FAMILY.into(),
        font_size: px(FONT_SIZE),
    }
}

/// A regular-size push button. Like AppKit, it has no hover effect.
pub(crate) fn button(button: Button, theme: &Theme) -> AnyElement {
    let colors = theme.colors.button;
    let base = div()
        .id(button.id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(BUTTON_HEIGHT))
        .px(px(BUTTON_PADDING_X))
        .rounded(px(BUTTON_CORNER_RADIUS))
        .font_family(theme.font_family.clone())
        .text_size(theme.font_size)
        .whitespace_nowrap();

    let element = if button.disabled {
        base.bg(colors.fill_disabled).text_color(colors.text_disabled)
    } else {
        let fill_pressed = colors.fill_pressed;
        let element = base
            .bg(colors.fill)
            .text_color(colors.text)
            .active(move |style| style.bg(fill_pressed));
        match button.on_click {
            Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
            None => element,
        }
    };

    element.child(button.label).into_any_element()
}
