// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! macOS 26 (Tahoe).
//!
//! Values were measured from real AppKit controls (`NSButton`, bezel style
//! `.push`, control sizes `.regular` and `.small`) and `NSColor` in the Aqua
//! and Dark Aqua appearances. See `docs/design/` for each widget.

use gpui::{AnyElement, App, Entity, Hsla, MouseButton, Window, div, hsla, prelude::*, px, rgb};

use crate::bottom_bar::BottomBar;
use crate::button::Button;
use crate::control_size::ControlSize;
use crate::look::Look;
use crate::looks::bar_regions;
use crate::theme::{Appearance, BottomBarColors, ButtonColors, Colors, Theme};

/// AppKit's system font; GPUI maps it to SF Pro on macOS and to the host's UI
/// font elsewhere.
const FONT_FAMILY: &str = ".SystemUIFont";
/// Regular control text size.
const FONT_SIZE: f32 = 13.;

/// `NSFont.systemFontSize(for: .small)`.
const SMALL_FONT_SIZE: f32 = 11.;

/// A push button's measurements at one control size.
struct ButtonMetrics {
    height: f32,
    corner_radius: f32,
    padding_x: f32,
    font_size: f32,
}

fn button_metrics(size: ControlSize) -> ButtonMetrics {
    match size {
        ControlSize::Regular => ButtonMetrics {
            height: 24.,
            corner_radius: 6.,
            padding_x: 13.,
            font_size: FONT_SIZE,
        },
        ControlSize::Small => ButtonMetrics {
            height: 20.,
            corner_radius: 5.,
            padding_x: 10.,
            font_size: SMALL_FONT_SIZE,
        },
    }
}

/// Native bottom bar height: a small button with 4 pt above and below.
const BOTTOM_BAR_HEIGHT: f32 = 28.;
const BOTTOM_BAR_PADDING_X: f32 = 8.;
/// Space between items, and between regions.
const BOTTOM_BAR_GAP: f32 = 8.;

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
                // AppKit buttons have no hover effect.
                fill_hover: ink(0.078),
                fill_pressed: ink(0.169),
                fill_disabled: ink(0.039),
                text,
                text_disabled,
            },
            bottom_bar: BottomBarColors {
                background: window_background,
                // NSColor.separatorColor.
                separator: ink(0.098),
                // NSColor.secondaryLabelColor.
                text: match appearance {
                    Appearance::Light => ink(0.498),
                    Appearance::Dark => ink(0.549),
                },
            },
        },
        font_family: FONT_FAMILY.into(),
        font_size: px(FONT_SIZE),
    }
}

/// A push button. Like AppKit, it has no hover effect, and shows the pressed
/// fill only while the pointer is over the pressed button.
pub(crate) fn button(
    button: Button,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = theme.colors.button;
    let metrics = button_metrics(button.size);
    let base = div()
        .id(button.id.clone())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(metrics.height))
        .px(px(metrics.padding_x))
        .rounded(px(metrics.corner_radius))
        .font_family(theme.font_family.clone())
        .text_size(px(metrics.font_size))
        .whitespace_nowrap();

    let element = if button.disabled {
        base.bg(colors.fill_disabled)
            .text_color(colors.text_disabled)
    } else {
        // GPUI's `.active()` keeps its style until the mouse button is
        // released, even after the pointer leaves. AppKit removes the
        // highlight while the pointer is outside, so remember that the button
        // is pressed and show the pressed fill as a hover style meanwhile.
        let pressed = window.use_keyed_state(button.id.clone(), cx, |_, _| false);
        let fill_pressed = colors.fill_pressed;
        let element = base
            .bg(colors.fill)
            .text_color(colors.text)
            .when(*pressed.read(cx), |element| {
                element.hover(move |style| style.bg(fill_pressed))
            })
            .on_mouse_down(MouseButton::Left, set_pressed(&pressed, true))
            .on_mouse_up(MouseButton::Left, set_pressed(&pressed, false))
            .on_mouse_up_out(MouseButton::Left, set_pressed(&pressed, false));
        match button.on_click {
            Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
            None => element,
        }
    };

    element.child(button.label).into_any_element()
}

/// A mouse handler that records whether a button is pressed.
fn set_pressed<E>(
    pressed: &Entity<bool>,
    value: bool,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    let pressed = pressed.clone();
    move |_, _, cx| {
        pressed.update(cx, |pressed, cx| {
            if *pressed != value {
                *pressed = value;
                cx.notify();
            }
        })
    }
}

/// A bottom bar like the ones AppKit draws with
/// `NSWindow.setContentBorderThickness(_:for: .minY)`: the window background,
/// a hairline above, small secondary-colored text.
pub(crate) fn bottom_bar(bar: BottomBar, theme: &Theme) -> AnyElement {
    // AppKit has no bar to animate; a hidden bar is simply not there.
    if !bar.revealed {
        return div().into_any_element();
    }
    let colors = theme.colors.bottom_bar;
    let gap = px(BOTTOM_BAR_GAP);
    let element = div()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .w_full()
        .px(px(BOTTOM_BAR_PADDING_X))
        .gap(gap)
        .bg(colors.background)
        .border_t_1()
        .border_color(colors.separator)
        .font_family(theme.font_family.clone())
        .text_size(px(SMALL_FONT_SIZE))
        .text_color(colors.text)
        .whitespace_nowrap();
    let element = match bar.height {
        Some(height) => element.h(height).overflow_hidden(),
        None => element.min_h(px(BOTTOM_BAR_HEIGHT)),
    };

    bar_regions(element, bar.start, bar.center, bar.end, gap).into_any_element()
}
