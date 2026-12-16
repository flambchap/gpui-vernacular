// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! KDE Plasma's Breeze.
//!
//! Values come from Breeze 6.8 (`kstyle/breezemetrics.h`,
//! `breezehelper.cpp`, `breezestyle.cpp`) and from real widgets
//! (`QPushButton`, `QStatusBar`, a Kirigami footer `ToolBar`) drawn by the
//! Breeze style with the stock Breeze Light and Breeze Dark color schemes.
//! See `docs/design/` for each widget, and `docs/design/platform-palette.md`
//! for the colors.

use std::borrow::Cow;

use gpui::{
    AnyElement, App, BoxShadow, Global, Hsla, MouseButton, Pixels, Rgba, SharedString, Window, div,
    font, point, prelude::*, px,
};

use crate::bottom_bar::BottomBar;
use crate::breeze::BarStyle;
use crate::button::Button;
use crate::kde::{BREEZE_DARK, KConfig, Palette, Scheme, hsv_interpolate, mix, parse_qt_font};
use crate::look::Look;
use crate::looks::{bar_regions, set_pressed};
use crate::theme::{Appearance, BottomBarColors, ButtonColors, Colors, Theme};

/// Plasma's default UI font (`[General] font` in `kdeglobals`). The library
/// bundles it, so it draws the same on every machine.
const FONT_FAMILY: &str = "Noto Sans";
/// Noto Sans Regular 2.015 (google-noto-sans-fonts 20251201). Breeze draws
/// button and bar text in the regular weight only. OFL 1.1, see
/// `fonts/noto-sans/LICENSE`.
static NOTO_SANS: &[u8] = include_bytes!("../../fonts/noto-sans/NotoSans-Regular.ttf");
/// Plasma's default font size, in points.
const FONT_SIZE_PT: f32 = 10.;
/// Noto Sans's ascent plus descent, per em (1069 + 293 units of 1000): the
/// line height when the font's own metrics can't be read.
const NOTO_LINE_HEIGHT: f32 = 1.362;

/// `Button_MarginWidth` plus `Frame_FrameWidth`, on every side of a
/// button's text.
const BUTTON_MARGIN: f32 = 6. + 2.;
/// `Button_MinWidth` plus the frame on both sides.
const BUTTON_MIN_WIDTH: f32 = 80. + 2. * 2.;
/// The frame is drawn 1 px inside the button (`shadowedRect`); the shadow
/// shows in the space below it.
const BUTTON_INSET: f32 = 1.;
/// `Frame_FrameRadius`.
const BUTTON_RADIUS: f32 = 5.;
/// `Metrics::Blend_Value`: how much accent a pressed button mixes in.
const BLEND: f32 = 0.3;
/// `Helper::shadowColor`: black at 12.5 %.
const SHADOW_ALPHA: f32 = 0.125;

/// `QStatusBar`'s margins (2 px; none on the right, where the size grip
/// would be) and spacing (6 px) under the Breeze style.
const STATUS_BAR_MARGIN: f32 = 2.;
const STATUS_BAR_GAP: f32 = 6.;
/// The Kirigami footer: `padding: Kirigami.Units.smallSpacing` and an
/// implicit height of 48 px.
const FOOTER_PADDING: f32 = 4.;
const FOOTER_GAP: f32 = 4.;
const FOOTER_MIN_HEIGHT: f32 = 48.;

/// What the look read from the system, once, in [`prepare`].
struct Settings {
    family: SharedString,
    size: Pixels,
    /// Qt's `QFontMetrics::height()` for the font: rounded ascent plus
    /// rounded descent.
    line_height: Pixels,
    /// The user's color scheme, if one was read.
    user: Option<Scheme>,
    light: Scheme,
    dark: Scheme,
}

impl Global for Settings {}

fn points_to_pixels(points: f32) -> Pixels {
    // Qt draws at 96 dpi; Wayland scales the result.
    px(points * 96. / 72.)
}

fn built_in(dark: bool) -> Scheme {
    if dark {
        Scheme::from_config(&KConfig::parse([BREEZE_DARK]))
    } else {
        Scheme::from_config(&KConfig::parse([""]))
    }
}

/// Makes the look's font available and reads the user's KDE settings, once.
/// Called from `init` and `set_look`, never while drawing.
///
/// On Linux, the font and colors come from `kdeglobals` (see
/// `crate::linux::kdeglobals`). Elsewhere, when the look is previewed, they
/// are Plasma's defaults: Noto Sans 10 pt and Breeze Light or Dark. A font
/// that isn't installed falls back to Noto Sans, which the look registers
/// itself if the system lacks it.
pub(crate) fn prepare(cx: &mut App) {
    if cx.has_global::<Settings>() {
        return;
    }
    let mut names = cx.text_system().all_font_names();
    if !names.iter().any(|name| name == FONT_FAMILY) {
        match cx.text_system().add_fonts(vec![Cow::Borrowed(NOTO_SANS)]) {
            Ok(()) => names.push(FONT_FAMILY.into()),
            Err(err) => {
                log::warn!("gpui-vernacular: could not load the bundled {FONT_FAMILY}: {err}")
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    let config = {
        let files = crate::linux::kdeglobals();
        (!files.is_empty()).then(|| KConfig::parse(files.iter().map(String::as_str)))
    };
    // Previews draw what a Plasma user with default settings sees.
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    let config: Option<KConfig> = None;

    let user_font = config
        .as_ref()
        .and_then(|config| config.get("General", "font"))
        .and_then(parse_qt_font);
    let (family, size_pt) = match user_font {
        Some((family, size_pt)) => {
            match names.iter().find(|name| name.eq_ignore_ascii_case(&family)) {
                Some(name) => (name.clone(), size_pt),
                None => {
                    log::warn!(
                        "gpui-vernacular: the UI font `{family}` is not installed; using {FONT_FAMILY}"
                    );
                    (FONT_FAMILY.to_owned(), size_pt)
                }
            }
        }
        None => (FONT_FAMILY.to_owned(), FONT_SIZE_PT),
    };
    let size = points_to_pixels(size_pt);
    let text_system = cx.text_system();
    let font_id = text_system.resolve_font(&font(family.clone()));
    let line_height = text_system.ascent(font_id, size).round()
        + text_system.descent(font_id, size).abs().round();
    let line_height = if line_height > px(0.) {
        line_height
    } else {
        (size * NOTO_LINE_HEIGHT).round()
    };

    cx.set_global(Settings {
        family: family.into(),
        size,
        line_height,
        user: config.as_ref().map(Scheme::from_config),
        light: built_in(false),
        dark: built_in(true),
    });
}

/// The scheme to draw a window of `appearance` with: the user's, when it is
/// as dark as the window, else Breeze Light or Breeze Dark.
fn scheme(appearance: Appearance, cx: &App) -> Scheme {
    let dark = appearance == Appearance::Dark;
    match cx.try_global::<Settings>() {
        Some(settings) => match settings.user {
            Some(user) if user.is_dark() == dark => user,
            _ if dark => settings.dark,
            _ => settings.light,
        },
        None => built_in(dark),
    }
}

/// The font, its size and line height.
fn font_settings(cx: &App) -> (SharedString, Pixels, Pixels) {
    match cx.try_global::<Settings>() {
        Some(settings) => (settings.family.clone(), settings.size, settings.line_height),
        None => {
            let size = points_to_pixels(FONT_SIZE_PT);
            (FONT_FAMILY.into(), size, (size * NOTO_LINE_HEIGHT).round())
        }
    }
}

fn color(rgba: Rgba) -> Hsla {
    rgba.into()
}

fn with_alpha(rgba: Rgba, alpha: f32) -> Hsla {
    color(Rgba {
        a: rgba.a * alpha,
        ..rgba
    })
}

/// A button's frame: `mix(button, button text, frame contrast)`.
fn outline(palette: &Palette, frame_contrast: f32) -> Hsla {
    color(mix(palette.button, palette.button_text, frame_contrast))
}

pub(crate) fn theme(appearance: Appearance, cx: &App) -> Theme {
    let scheme = scheme(appearance, cx);
    let (active, disabled) = (scheme.active, scheme.disabled);
    let (font_family, font_size, _) = font_settings(cx);
    Theme {
        look: Look::Breeze,
        appearance,
        colors: Colors {
            window_background: color(active.window),
            text: color(active.window_text),
            text_disabled: color(disabled.window_text),
            button: ButtonColors {
                fill: color(active.button),
                // Hovering changes only the outline, to the accent.
                fill_hover: color(active.button),
                fill_pressed: color(mix(active.button, active.highlight, BLEND)),
                fill_disabled: color(disabled.button),
                text: color(active.button_text),
                text_disabled: color(disabled.button_text),
            },
            bottom_bar: BottomBarColors {
                background: color(active.window),
                // `Helper::separatorColor`.
                separator: color(mix(
                    active.window,
                    active.window_text,
                    scheme.frame_contrast,
                )),
                // A status bar's text is not dimmed.
                text: color(active.window_text),
            },
        },
        font_family,
        font_size,
    }
}

/// A button's colors in one state.
#[derive(Clone, Copy)]
struct Paint {
    fill: Hsla,
    border: Hsla,
    shadow: bool,
}

impl Paint {
    fn apply<E: Styled>(self, element: E) -> E {
        let shadow = if self.shadow {
            vec![BoxShadow {
                color: gpui::hsla(0., 0., 0., SHADOW_ALPHA),
                offset: point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
            }]
        } else {
            Vec::new()
        };
        element
            .bg(self.fill)
            .border_color(self.border)
            .shadow(shadow)
    }
}

/// A `QPushButton` as `Helper::renderButtonFrame` draws it. Breeze has one
/// push button size, so every [`ControlSize`](crate::ControlSize) draws the
/// same. Like Qt, the button shows pressed only while the pointer is over
/// it, and hover changes the outline only.
pub(crate) fn button(
    button: Button,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let scheme = scheme(theme.appearance, cx);
    let (active, disabled) = (scheme.active, scheme.disabled);
    let (_, _, line_height) = font_settings(cx);
    let options = button.breeze;
    let transparent = Hsla::transparent_black();
    let neutral = |palette: &Palette| color(palette.neutral);
    let flat = button.flat;

    let rest = |palette: &Palette, enabled: bool| -> Paint {
        let border = if options.neutral_highlight {
            neutral(palette)
        } else if flat {
            transparent
        } else {
            outline(palette, scheme.frame_contrast)
        };
        Paint {
            fill: if flat {
                transparent
            } else {
                color(palette.button)
            },
            border,
            shadow: enabled && !flat,
        }
    };
    let hover = Paint {
        border: color(active.highlight),
        ..rest(&active, true)
    };
    let pressed = Paint {
        fill: if flat {
            with_alpha(active.highlight, BLEND)
        } else {
            color(mix(active.button, active.highlight, BLEND))
        },
        border: color(active.highlight),
        shadow: false,
    };
    // Flat buttons draw their label in the window's text color.
    let (text, text_disabled) = if flat {
        (active.window_text, disabled.window_text)
    } else {
        (active.button_text, disabled.button_text)
    };

    // The frame is the element; its margin is the space Breeze leaves for
    // the shadow, so the button takes its full size in a layout.
    let height = line_height + px(2. * BUTTON_MARGIN - 2. * BUTTON_INSET);
    let base = div()
        .id(button.id.clone())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .m(px(BUTTON_INSET))
        .h(height)
        .min_w(px(BUTTON_MIN_WIDTH - 2. * BUTTON_INSET))
        .px(px(BUTTON_MARGIN - BUTTON_INSET - 1.))
        .border_1()
        .font_family(theme.font_family.clone())
        .text_size(theme.font_size)
        .whitespace_nowrap();
    let base = if options.round {
        base.rounded_full()
    } else {
        base.rounded(px(BUTTON_RADIUS))
    };

    let element = if button.disabled {
        rest(&disabled, false)
            .apply(base)
            .text_color(color(text_disabled))
    } else {
        // GPUI's `.active()` keeps its style until the mouse button is
        // released, even after the pointer leaves; Qt releases the button
        // while the pointer is outside. So remember that the button is
        // pressed, and show the pressed colors as a hover style meanwhile.
        let state = window.use_keyed_state(button.id.clone(), cx, |_, _| false);
        let under_pointer = if *state.read(cx) { pressed } else { hover };
        let element = rest(&active, true)
            .apply(base)
            .text_color(color(text))
            .hover(move |style| under_pointer.apply(style))
            .on_mouse_down(MouseButton::Left, set_pressed(&state, true))
            .on_mouse_up(MouseButton::Left, set_pressed(&state, false))
            .on_mouse_up_out(MouseButton::Left, set_pressed(&state, false));
        match button.on_click {
            Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
            None => element,
        }
    };

    element.child(button.label).into_any_element()
}

/// A `QStatusBar` in a main window, or a Kirigami footer `ToolBar` (see
/// [`BarStyle`]). Both are drawn on the window background under a
/// separator, and both hide at once: neither animates.
pub(crate) fn bottom_bar(bar: BottomBar, theme: &Theme, cx: &App) -> AnyElement {
    if !bar.revealed {
        return div().into_any_element();
    }
    let colors = theme.colors.bottom_bar;
    let (_, _, line_height) = font_settings(cx);
    let element = div()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .w_full()
        .bg(colors.background)
        .border_t_1()
        .font_family(theme.font_family.clone())
        .text_size(theme.font_size)
        .text_color(colors.text)
        .whitespace_nowrap();
    let (element, gap, native_height) = match bar.breeze.style {
        // `drawPanelStatusBarPrimitive` draws `Helper::separatorColor`.
        BarStyle::StatusBar => (
            element
                .border_color(colors.separator)
                .pl(px(STATUS_BAR_MARGIN))
                .py(px(STATUS_BAR_MARGIN)),
            STATUS_BAR_GAP,
            line_height + px(1. + 2. * STATUS_BAR_MARGIN),
        ),
        // `Kirigami.Separator`: interpolated in HSV, not mixed.
        BarStyle::Footer => {
            let scheme = scheme(theme.appearance, cx);
            let separator = hsv_interpolate(
                scheme.active.window,
                scheme.active.window_text,
                scheme.frame_contrast,
            );
            (
                element.border_color(color(separator)).p(px(FOOTER_PADDING)),
                FOOTER_GAP,
                px(FOOTER_MIN_HEIGHT),
            )
        }
    };
    let gap = px(gap);
    let element = element.gap(gap);
    let element = match bar.height {
        Some(height) => element.h(height).overflow_hidden(),
        None => element.min_h(native_height),
    };
    bar_regions(element, bar.start, bar.center, bar.end, gap).into_any_element()
}
