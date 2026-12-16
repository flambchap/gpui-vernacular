// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! GNOME's libadwaita.
//!
//! Values come from libadwaita 1.10's stylesheet and from real widgets
//! (`GtkButton`, `GtkActionBar` in an `AdwToolbarView`) rendered in its light
//! and dark styles. See `docs/design/` for each widget.

use std::borrow::Cow;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, BoxShadow, DefiniteLength, FontWeight, Global, Hsla, Length, Pixels,
    SharedString, Window, div, linear_color_stop, linear_gradient, point, prelude::*, px, relative,
    rgb, rgba,
};

use crate::adwaita::{BarStyle, BarText, ButtonShape, ButtonStyle};
use crate::bottom_bar::BottomBar;
use crate::button::Button;
use crate::look::Look;
use crate::looks::bar_regions;
use crate::theme::{Appearance, BottomBarColors, ButtonColors, Colors, Theme};

/// GNOME's UI font since GNOME 48 (`org.gnome.desktop.interface font-name`).
/// The library bundles it, so it draws the same on every machine.
const FONT_FAMILY: &str = "Adwaita Sans";
/// Adwaita Sans 1.0 (adwaita-fonts 51), a variable font covering every
/// weight. OFL 1.1, see `fonts/adwaita-sans/LICENSE`.
static ADWAITA_SANS: &[u8] = include_bytes!("../../fonts/adwaita-sans/AdwaitaSans-Regular.ttf");
/// GNOME's default font size, in points.
const FONT_SIZE_PT: f32 = 11.;
/// libadwaita's `.caption`: 82 % of the UI font.
const CAPTION_SCALE: f32 = 0.82;

/// A text button: `min-height: 24px` plus `padding: 5px 17px`
/// (`button.text-button`). libadwaita has a single button size.
const BUTTON_HEIGHT: f32 = 34.;
const BUTTON_PADDING_X: f32 = 17.;
const BUTTON_RADIUS: f32 = 9.;
/// `.pill`: `padding: 10px 32px` around the same 24 px minimum.
const PILL_HEIGHT: f32 = 24. + 2. * 10.;
const PILL_PADDING_X: f32 = 32.;
/// `.circular`: `min-width: 34px; min-height: 34px; padding: 0`.
const CIRCULAR_SIZE: f32 = 34.;

/// `AdwToolbarView` bottom bar holding a `GtkActionBar`: 6 px padding around
/// a button.
const BOTTOM_BAR_HEIGHT: f32 = 6. + BUTTON_HEIGHT + 6.;
const BOTTOM_BAR_PADDING: f32 = 6.;
/// `GtkActionBar` spacing between items, and between regions.
const BOTTOM_BAR_GAP: f32 = 6.;
/// How long `GtkActionBar`'s revealer takes to slide the bar in or out
/// (`GtkRevealer` default `transition-duration`).
const REVEAL_DURATION: Duration = Duration::from_millis(250);
/// Height of the shadow a flat bar shows while content is under it
/// (`undershoot.bottom`).
const UNDERSHOOT_HEIGHT: f32 = 4.;

/// libadwaita's `--dim-opacity`.
const DIM_OPACITY: f32 = 0.55;
/// libadwaita's `--disabled-opacity`, applied to the whole button.
const DISABLED_OPACITY: f32 = 0.5;

/// The UI font as the user set it, read by [`prepare`].
struct UiFont {
    family: SharedString,
    size: Pixels,
}

impl Global for UiFont {}

fn points_to_pixels(points: f32) -> Pixels {
    // GTK draws at 96 dpi.
    px(points * 96. / 72.)
}

/// Makes the look's font available and reads the user's font settings, once.
/// Called from `init` and `set_look`, never while drawing.
///
/// On Linux the font comes from GNOME's settings (`font-name` and
/// `text-scaling-factor`, see `crate::linux::ui_font`). Elsewhere, when the
/// look is previewed, it is GNOME's default, Adwaita Sans 11 pt. When a
/// setting can't be read, or names a font that isn't installed, the look uses
/// Adwaita Sans, which it registers itself if the system lacks it.
pub(crate) fn prepare(cx: &mut App) {
    if cx.has_global::<UiFont>() {
        return;
    }
    let mut names = cx.text_system().all_font_names();
    if !names.iter().any(|name| name == FONT_FAMILY) {
        match cx
            .text_system()
            .add_fonts(vec![Cow::Borrowed(ADWAITA_SANS)])
        {
            Ok(()) => names.push(FONT_FAMILY.into()),
            Err(err) => {
                log::warn!("gpui-vernacular: could not load the bundled {FONT_FAMILY}: {err}")
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    let user = crate::linux::ui_font().map(|font| (font.family, font.size_pt));
    // Previews draw what a GNOME user with default settings sees.
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    let user: Option<(String, f32)> = None;

    let (family, size_pt) = match user {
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
    cx.set_global(UiFont {
        family: family.into(),
        size: points_to_pixels(size_pt),
    });
}

/// Colors that only this look uses.
struct Shades {
    /// `--headerbar-shade-color`, for a raised bar's shadow.
    headerbar_shade: Hsla,
    /// `--shade-color`, for the shadow above a flat bar.
    shade: Hsla,
}

fn shades(appearance: Appearance) -> Shades {
    match appearance {
        Appearance::Light => Shades {
            headerbar_shade: rgba(0x0000061F).into(),
            shade: rgba(0x00000612).into(),
        },
        Appearance::Dark => Shades {
            headerbar_shade: rgba(0x0000065C).into(),
            shade: rgba(0x00000640).into(),
        },
    }
}

fn with_alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla {
        a: color.a * alpha,
        ..color
    }
}

/// CSS `color-mix(in srgb, a weight, b)`: premultiplied sRGB interpolation.
fn mix(a: Hsla, weight: f32, b: Hsla) -> Hsla {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    let alpha = a.a * weight + b.a * (1. - weight);
    if alpha == 0. {
        return Hsla::transparent_black();
    }
    let channel = |x: f32, y: f32| (x * a.a * weight + y * b.a * (1. - weight)) / alpha;
    gpui::Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    }
    .into()
}

/// `top` painted over `bottom`, as a background image over a background
/// color.
fn over(top: Hsla, bottom: Hsla) -> Hsla {
    let (top, bottom) = (top.to_rgb(), bottom.to_rgb());
    let alpha = top.a + bottom.a * (1. - top.a);
    if alpha == 0. {
        return Hsla::transparent_black();
    }
    let channel = |t: f32, b: f32| (t * top.a + b * bottom.a * (1. - top.a)) / alpha;
    gpui::Rgba {
        r: channel(top.r, bottom.r),
        g: channel(top.g, bottom.g),
        b: channel(top.b, bottom.b),
        a: alpha,
    }
    .into()
}

pub(crate) fn theme(appearance: Appearance, cx: &App) -> Theme {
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
    let (font_family, font_size) = match cx.try_global::<UiFont>() {
        Some(font) => (font.family.clone(), font.size),
        None => (FONT_FAMILY.into(), points_to_pixels(FONT_SIZE_PT)),
    };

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
        font_family,
        font_size,
    }
}

/// A button's fill and label in each state.
struct Paint {
    fill: Hsla,
    hover: Hsla,
    pressed: Hsla,
    text: Hsla,
    /// The label under the pointer and while pressed (`.osd` turns white).
    text_active: Hsla,
}

/// `flat` is the shared [`Button::flat`]; it applies to the raised style
/// only, as any other style is a more specific choice.
fn paint(style: ButtonStyle, flat: bool, theme: &Theme) -> Paint {
    let colors = theme.colors;
    let ink = |color: Hsla, percent: f32| with_alpha(color, percent / 100.);
    // `button.opaque:active`: a dark overlay in both styles.
    let opaque_pressed: Hsla = rgba(0x00000633).into();
    let opaque = |background: Hsla, text: Hsla| Paint {
        fill: background,
        hover: over(ink(text, 10.), background),
        pressed: over(opaque_pressed, background),
        text,
        text_active: text,
    };
    match style {
        // `button.flat`.
        ButtonStyle::Raised if flat => Paint {
            fill: Hsla::transparent_black(),
            hover: ink(colors.text, 7.),
            pressed: ink(colors.text, 16.),
            text: colors.button.text,
            text_active: colors.button.text,
        },
        ButtonStyle::Raised => Paint {
            fill: colors.button.fill,
            hover: colors.button.fill_hover,
            pressed: colors.button.fill_pressed,
            text: colors.button.text,
            text_active: colors.button.text,
        },
        // `color-mix(in srgb, var(--window-bg-color) 85%, var(--window-fg-color))`.
        ButtonStyle::Opaque => opaque(
            mix(colors.window_background, 0.85, colors.text),
            colors.text,
        ),
        ButtonStyle::OpaqueColors { background, text } => opaque(background, text),
        // `rgb(0 0 0 / 65%)` under 90 % white; hover and pressed mix 15 % and
        // 25 % of the (white) label into the black, at the same 65 %.
        ButtonStyle::Osd => Paint {
            fill: rgba(0x000000A6).into(),
            hover: with_alpha(mix(gpui::white(), 0.15, gpui::black()), 0.65),
            pressed: with_alpha(mix(gpui::white(), 0.25, gpui::black()), 0.65),
            text: with_alpha(gpui::white(), 0.9),
            text_active: gpui::white(),
        },
    }
}

/// A text button. libadwaita has one button size, so every
/// [`ControlSize`](crate::ControlSize) draws the same.
pub(crate) fn button(button: Button, theme: &Theme) -> AnyElement {
    let paint = paint(button.adwaita.style, button.flat, theme);
    let base = div()
        .id(button.id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .font_family(theme.font_family.clone())
        .text_size(theme.font_size)
        .font_weight(FontWeight::BOLD)
        .whitespace_nowrap()
        .bg(paint.fill)
        .text_color(paint.text);
    let base = match button.adwaita.shape {
        ButtonShape::Rounded => base
            .h(px(BUTTON_HEIGHT))
            .px(px(BUTTON_PADDING_X))
            .rounded(px(BUTTON_RADIUS)),
        ButtonShape::Pill => base
            .h(px(PILL_HEIGHT))
            .px(px(PILL_PADDING_X))
            .rounded_full(),
        ButtonShape::Circular => base
            .h(px(CIRCULAR_SIZE))
            .min_w(px(CIRCULAR_SIZE))
            .rounded_full(),
    };

    let element = if button.disabled {
        // `filter: opacity(var(--disabled-opacity))` on the whole button.
        base.opacity(DISABLED_OPACITY)
    } else {
        let Paint {
            hover,
            pressed,
            text_active,
            ..
        } = paint;
        let element = base
            .hover(move |style| style.bg(hover).text_color(text_active))
            .active(move |style| style.bg(pressed).text_color(text_active));
        match button.on_click {
            Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
            None => element,
        }
    };

    element.child(button.label).into_any_element()
}

/// How far a bar is revealed, kept across frames to animate a change of
/// [`BottomBar::revealed`].
struct Reveal {
    revealed: bool,
    /// Where the running animation started, and when.
    animation: Option<(f32, Instant)>,
}

impl Reveal {
    /// How much of the bar shows, from 0 to 1, and whether the animation is
    /// still running.
    fn progress(&mut self, now: Instant) -> (f32, bool) {
        let target = if self.revealed { 1. } else { 0. };
        let Some((from, start)) = self.animation else {
            return (target, false);
        };
        let t = (now.duration_since(start).as_secs_f32() / REVEAL_DURATION.as_secs_f32()).min(1.);
        if t >= 1. {
            self.animation = None;
            return (target, false);
        }
        // GtkRevealer eases out with a cubic curve.
        let eased = 1. - (1. - t).powi(3);
        (from + (target - from) * eased, true)
    }

    fn set_revealed(&mut self, revealed: bool, now: Instant) {
        if self.revealed != revealed {
            let (current, _) = self.progress(now);
            self.revealed = revealed;
            self.animation = Some((current, now));
        }
    }
}

/// `length` scaled by `factor`, for the height of a sliding bar.
fn scaled(length: Length, factor: f32) -> Length {
    match length {
        Length::Definite(DefiniteLength::Fraction(fraction)) => relative(fraction * factor).into(),
        Length::Definite(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(pixels))) => {
            (pixels * factor).into()
        }
        Length::Definite(DefiniteLength::Absolute(gpui::AbsoluteLength::Rems(rems))) => {
            gpui::rems(rems.0 * factor).into()
        }
        Length::Auto => Length::Auto,
    }
}

/// The bottom bar of an `AdwToolbarView` holding a `GtkActionBar`, in one of
/// the toolbar view's styles (see [`BarStyle`]). Text buttons stay raised, as
/// in GNOME. A change of [`BottomBar::revealed`] slides the bar in or out
/// like `GtkActionBar:revealed`.
pub(crate) fn bottom_bar(
    bar: BottomBar,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let revealed = bar.revealed;
    let reveal = window.use_keyed_state(bar.id.clone(), cx, |_, _| Reveal {
        revealed,
        animation: None,
    });
    let now = Instant::now();
    let (progress, animating) = reveal.update(cx, |reveal, _| {
        reveal.set_revealed(revealed, now);
        reveal.progress(now)
    });
    if animating {
        window.request_animation_frame();
    }
    if progress <= 0. {
        return div().into_any_element();
    }

    let colors = theme.colors.bottom_bar;
    let shades = shades(theme.appearance);
    let gap = px(BOTTOM_BAR_GAP);
    let text_size = match bar.adwaita.text {
        BarText::Regular => theme.font_size,
        BarText::Caption => theme.font_size * CAPTION_SCALE,
    };
    let element = div()
        .relative()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .w_full()
        .p(px(BOTTOM_BAR_PADDING))
        .gap(gap)
        .font_family(theme.font_family.clone())
        .text_size(text_size)
        .text_color(colors.text)
        .whitespace_nowrap();
    let (element, native_height) = match bar.adwaita.style {
        // The line is a box shadow 1 px above the bar; drawn as a border
        // inside it, it adds 1 px to the height.
        BarStyle::RaisedBorder => (
            element
                .bg(colors.background)
                .border_t_1()
                .border_color(colors.separator),
            BOTTOM_BAR_HEIGHT + 1.,
        ),
        // `box-shadow: 0 -1px shade 50%, 0 -2px 4px shade 50%`.
        BarStyle::Raised => {
            let shade = with_alpha(shades.headerbar_shade, 0.5);
            (
                element.bg(colors.background).shadow(vec![
                    BoxShadow {
                        color: shade,
                        offset: point(px(0.), px(-1.)),
                        blur_radius: px(0.),
                        spread_radius: px(0.),
                    },
                    BoxShadow {
                        color: shade,
                        offset: point(px(0.), px(-2.)),
                        blur_radius: px(4.),
                        spread_radius: px(0.),
                    },
                ]),
                BOTTOM_BAR_HEIGHT,
            )
        }
        // `undershoot.bottom`: a 1 px line in the shade color at 75 %, and a
        // gradient fading out 4 px above it, over the content.
        BarStyle::Flat { content_under } => {
            let shade = with_alpha(shades.shade, 0.75);
            let element = element.when(content_under, |element| {
                element.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_full()
                        .h(px(UNDERSHOOT_HEIGHT))
                        .bg(linear_gradient(
                            0.,
                            // 0° points up: strongest at the bar, fading upwards.
                            linear_color_stop(shade, 0.),
                            linear_color_stop(shade.opacity(0.), 1.),
                        ))
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .h(px(1.))
                                .bg(shade),
                        ),
                )
            });
            (element, BOTTOM_BAR_HEIGHT)
        }
    };
    let element = match bar.height {
        Some(height) => element.h(height).overflow_hidden(),
        None => element.min_h(px(native_height)),
    };
    let element = bar_regions(element, bar.start, bar.center, bar.end, gap);
    if progress >= 1. {
        return element.into_any_element();
    }

    // While sliding, a clip as tall as the revealed part shows the bar's top,
    // as `GtkRevealer`'s slide-up transition does.
    let full_height = bar.height.unwrap_or_else(|| px(native_height).into());
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .h(scaled(full_height, progress))
        .overflow_hidden()
        .child(element)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb_of(color: Hsla) -> (u8, u8, u8, u8) {
        let rgba = color.to_rgb();
        let byte = |x: f32| (x * 255.).round() as u8;
        (byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a))
    }

    #[test]
    fn opaque_fill_matches_libadwaita() {
        // Light: 85 % #fafafb with 15 % rgb(0 0 6 / 80%).
        let light = mix(rgb(0xFAFAFB).into(), 0.85, rgba(0x000006CC).into());
        assert_eq!(rgb_of(light), (219, 219, 221, 247));
        // Dark: 85 % #222226 with 15 % white.
        let dark = mix(rgb(0x222226).into(), 0.85, rgb(0xFFFFFF).into());
        assert_eq!(rgb_of(dark), (67, 67, 71, 255));
    }

    #[test]
    fn osd_fills() {
        let hover = with_alpha(mix(gpui::white(), 0.15, gpui::black()), 0.65);
        assert_eq!(rgb_of(hover), (38, 38, 38, 166));
    }

    #[test]
    fn reveal_animates_and_settles() {
        let start = Instant::now();
        let mut reveal = Reveal {
            revealed: true,
            animation: None,
        };
        assert_eq!(reveal.progress(start), (1., false));
        reveal.set_revealed(false, start);
        let (halfway, running) = reveal.progress(start + REVEAL_DURATION / 2);
        assert!(running && halfway > 0. && halfway < 0.5, "{halfway}");
        assert_eq!(reveal.progress(start + REVEAL_DURATION), (0., false));
        // Reversing mid-way starts from where the bar is.
        reveal.set_revealed(true, start);
        reveal.set_revealed(false, start + REVEAL_DURATION / 4);
        let (from, _) = reveal.progress(start + REVEAL_DURATION / 4);
        assert!(from < 1. && from > 0.);
    }
}
