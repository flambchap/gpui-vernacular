// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! GNOME's libadwaita.
//!
//! Values come from libadwaita 1.10's stylesheet and from real widgets
//! (`GtkButton`, `GtkActionBar` in an `AdwToolbarView`) rendered in its light
//! and dark styles. See `docs/design/` for each widget.

use gpui::{AnyElement, FontWeight, Hsla, div, prelude::*, px, rgb, rgba};

use crate::adwaita::BarText;
use crate::bottom_bar::BottomBar;
use crate::button::Button;
use crate::look::Look;
use crate::looks::bar_regions;
use crate::theme::{Appearance, BottomBarColors, ButtonColors, Colors, Theme};

/// GNOME's UI font since GNOME 48 (`org.gnome.desktop.interface font-name`).
const FONT_FAMILY: &str = "Adwaita Sans";
/// 11 pt at 96 dpi.
const FONT_SIZE: f32 = 11. * 96. / 72.;
/// libadwaita's `.caption`: 82 % of the UI font.
const CAPTION_FONT_SIZE: f32 = FONT_SIZE * 0.82;

/// A text button: `min-height: 24px` plus `padding: 5px 17px`
/// (`button.text-button`). libadwaita has a single button size.
const BUTTON_HEIGHT: f32 = 34.;
const BUTTON_PADDING_X: f32 = 17.;
const BUTTON_RADIUS: f32 = 9.;

/// `AdwToolbarView` bottom bar holding a `GtkActionBar`: 6 px padding around
/// a button, plus the 1 px line above (`RAISED_BORDER` style).
const BOTTOM_BAR_HEIGHT: f32 = 1. + 6. + BUTTON_HEIGHT + 6.;
const BOTTOM_BAR_PADDING: f32 = 6.;
/// `GtkActionBar` spacing between items, and between regions.
const BOTTOM_BAR_GAP: f32 = 6.;

/// libadwaita's `--dim-opacity`.
const DIM_OPACITY: f32 = 0.55;
/// libadwaita's `--disabled-opacity`, applied to the whole button.
const DISABLED_OPACITY: f32 = 0.5;

fn with_alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla {
        a: color.a * alpha,
        ..color
    }
}

pub(crate) fn theme(appearance: Appearance) -> Theme {
    // `--window-bg-color`, `--window-fg-color`, `--headerbar-bg-color`,
    // `--headerbar-darker-shade-color`.
    let (window_background, text, bar_background, bar_separator): (Hsla, Hsla, Hsla, Hsla) =
        match appearance {
            Appearance::Light => (
                rgb(0xFAFAFB).into(),
                rgba(0x000006CC).into(),
                rgb(0xFFFFFF).into(),
                rgba(0x0000061F).into(),
            ),
            Appearance::Dark => (
                rgb(0x222226).into(),
                rgb(0xFFFFFF).into(),
                rgb(0x2E2E32).into(),
                rgba(0x00000CE6).into(),
            ),
        };
    // Button fills are `color-mix(currentColor N%, transparent)`.
    let ink = |percent: f32| with_alpha(text, percent / 100.);
    let fill = ink(10.);

    Theme {
        look: Look::Adwaita,
        appearance,
        colors: Colors {
            window_background,
            text,
            text_disabled: with_alpha(text, DISABLED_OPACITY),
            button: ButtonColors {
                fill,
                fill_hover: ink(15.),
                fill_pressed: ink(30.),
                fill_disabled: with_alpha(fill, DISABLED_OPACITY),
                text,
                text_disabled: with_alpha(text, DISABLED_OPACITY),
            },
            bottom_bar: BottomBarColors {
                background: bar_background,
                separator: bar_separator,
                // `.dim-label`.
                text: with_alpha(text, DIM_OPACITY),
            },
        },
        font_family: FONT_FAMILY.into(),
        font_size: px(FONT_SIZE),
    }
}

/// A text button. libadwaita has one button size, so every
/// [`ControlSize`](crate::ControlSize) draws the same.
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
        .rounded(px(BUTTON_RADIUS))
        .font_family(theme.font_family.clone())
        .text_size(theme.font_size)
        .font_weight(FontWeight::BOLD)
        .whitespace_nowrap();

    let element = if button.disabled {
        base.bg(colors.fill_disabled)
            .text_color(colors.text_disabled)
    } else {
        let (fill_hover, fill_pressed) = (colors.fill_hover, colors.fill_pressed);
        let element = base
            .bg(colors.fill)
            .text_color(colors.text)
            .hover(move |style| style.bg(fill_hover))
            .active(move |style| style.bg(fill_pressed));
        match button.on_click {
            Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
            None => element,
        }
    };

    element.child(button.label).into_any_element()
}

/// The bottom bar of an `AdwToolbarView` holding a `GtkActionBar`, in the
/// `RAISED_BORDER` style: the header bar background and a 1 px line above.
/// Text buttons stay raised, as in GNOME.
pub(crate) fn bottom_bar(bar: BottomBar, theme: &Theme) -> AnyElement {
    let colors = theme.colors.bottom_bar;
    let gap = px(BOTTOM_BAR_GAP);
    let text_size = match bar.adwaita_text {
        BarText::Regular => FONT_SIZE,
        BarText::Caption => CAPTION_FONT_SIZE,
    };
    let element = div()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .w_full()
        .p(px(BOTTOM_BAR_PADDING))
        .gap(gap)
        .bg(colors.background)
        .border_t_1()
        .border_color(colors.separator)
        .font_family(theme.font_family.clone())
        .text_size(px(text_size))
        .text_color(colors.text)
        .whitespace_nowrap();
    let element = match bar.height {
        Some(height) => element.h(height).overflow_hidden(),
        None => element.min_h(px(BOTTOM_BAR_HEIGHT)),
    };

    bar_regions(element, bar.start, bar.center, bar.end, gap).into_any_element()
}
