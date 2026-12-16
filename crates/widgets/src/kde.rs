// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! KDE's color schemes, as the Breeze look reads them: the `kdeglobals`
//! file format, how `KColorScheme` turns a scheme into a Qt palette, and the
//! color math behind it. See `docs/design/platform-palette.md`.
//!
//! Everything here is pure, so it runs and is tested on any machine. Reading
//! the files is in `crate::linux`.
//!
//! The math is ported from KDE Frameworks: `KColorUtils` and `KColorSpaces`
//! (KGuiAddons), `KColorScheme` and its state effects (KColorScheme), and
//! `ColorUtils::linearInterpolation` (Kirigami).

use std::collections::HashMap;

use gpui::Rgba;

/// A KConfig file such as `kdeglobals`, merged from every file in the
/// cascade: groups of keys, later files overriding earlier ones.
#[derive(Debug, Default)]
pub(crate) struct KConfig {
    groups: HashMap<String, HashMap<String, String>>,
}

impl KConfig {
    /// Parses files in the order KConfig applies them: least important
    /// first, the user's own file last.
    pub(crate) fn parse<'a>(files: impl IntoIterator<Item = &'a str>) -> KConfig {
        let mut config = KConfig::default();
        for text in files {
            let mut group = String::new();
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if line.starts_with('[') {
                    // `[Colors:Header][Inactive]`, possibly ending with a
                    // `[$i]` (immutable) marker, which changes nothing here.
                    let name = line.strip_suffix("[$i]").unwrap_or(line);
                    group = name
                        .trim_start_matches('[')
                        .trim_end_matches(']')
                        .replace("][", "/");
                    continue;
                }
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                let key = key.trim();
                // `Key[$e]` (shell expansion) and `Key[$i]` keep their key;
                // `Key[de]` is a translation, which we never read.
                let key = match key.split_once('[') {
                    Some((name, flags)) if flags.starts_with('$') => name,
                    Some(_) => continue,
                    None => key,
                };
                config
                    .groups
                    .entry(group.clone())
                    .or_default()
                    .insert(key.to_owned(), value.trim().to_owned());
            }
        }
        config
    }

    /// The raw value of `key` in `group`. Nested groups are joined with `/`,
    /// as in `Colors:Header/Inactive`.
    pub(crate) fn get(&self, group: &str, key: &str) -> Option<&str> {
        self.groups.get(group)?.get(key).map(String::as_str)
    }

    fn color(&self, group: &str, key: &str) -> Option<Rgba> {
        parse_color(self.get(group, key)?)
    }

    fn number(&self, group: &str, key: &str) -> Option<f32> {
        self.get(group, key)?
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite())
    }

    fn flag(&self, group: &str, key: &str) -> Option<bool> {
        match self.get(group, key)?.to_ascii_lowercase().as_str() {
            "true" | "1" | "on" | "yes" => Some(true),
            "false" | "0" | "off" | "no" => Some(false),
            _ => None,
        }
    }
}

/// A KConfig color: `r,g,b`, `r,g,b,a` (0–255) or `#rrggbb`.
fn parse_color(value: &str) -> Option<Rgba> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        let hex = u32::from_str_radix(hex, 16).ok()?;
        return Some(match value.len() {
            7 => rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8),
            9 => Rgba {
                a: ((hex >> 24) & 0xFF) as f32 / 255.,
                ..rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
            },
            _ => return None,
        });
    }
    let parts: Vec<u8> = value
        .split(',')
        .map(|part| part.trim().parse::<u8>())
        .collect::<Result<_, _>>()
        .ok()?;
    match parts[..] {
        [r, g, b] => Some(rgb8(r, g, b)),
        [r, g, b, a] => Some(Rgba {
            a: a as f32 / 255.,
            ..rgb8(r, g, b)
        }),
        _ => None,
    }
}

pub(crate) const fn rgb8(r: u8, g: u8, b: u8) -> Rgba {
    Rgba {
        r: r as f32 / 255.,
        g: g as f32 / 255.,
        b: b as f32 / 255.,
        a: 1.,
    }
}

/// The UI font from `[General] font`, in `QFont::toString` form:
/// `family,pointSize,pixelSize,…`. Returns the family and the size in
/// points; a size given in pixels is converted at 96 dpi.
pub(crate) fn parse_qt_font(value: &str) -> Option<(String, f32)> {
    let mut fields = value.split(',');
    let family = fields.next()?.trim();
    if family.is_empty() {
        return None;
    }
    let number = |field: Option<&str>| {
        field
            .and_then(|f| f.trim().parse::<f32>().ok())
            .filter(|n| n.is_finite() && *n > 0.)
    };
    let points = number(fields.next());
    let pixels = number(fields.next());
    let size = points.or(pixels.map(|px| px * 72. / 96.)).unwrap_or(10.);
    Some((family.to_owned(), size))
}

// ---------------------------------------------------------------------------
// Color math, from KColorUtils and KColorSpaces (HCY, Rec. 709 luma).

const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

fn normalize(x: f32) -> f32 {
    x.clamp(0., 1.)
}

fn gamma(x: f32) -> f32 {
    normalize(x).powf(2.2)
}

fn igamma(x: f32) -> f32 {
    normalize(x).powf(1. / 2.2)
}

/// `KColorUtils::luma`: perceived brightness, from 0 to 1.
pub(crate) fn luma(color: Rgba) -> f32 {
    gamma(color.r) * LUMA[0] + gamma(color.g) * LUMA[1] + gamma(color.b) * LUMA[2]
}

/// A color in KDE's hue, chroma, luma space.
#[derive(Clone, Copy, Debug)]
struct Hcy {
    h: f32,
    c: f32,
    y: f32,
    a: f32,
}

impl Hcy {
    fn new(color: Rgba) -> Hcy {
        let (r, g, b) = (gamma(color.r), gamma(color.g), gamma(color.b));
        let y = r * LUMA[0] + g * LUMA[1] + b * LUMA[2];
        let p = r.max(g).max(b);
        let n = r.min(g).min(b);
        let d = 6. * (p - n);
        let h = if n == p {
            0.
        } else if r == p {
            (g - b) / d
        } else if g == p {
            (b - r) / d + 1. / 3.
        } else {
            (r - g) / d + 2. / 3.
        };
        let c = if r == g && g == b {
            0.
        } else {
            ((y - n) / y).max((p - y) / (1. - y))
        };
        Hcy {
            h,
            c,
            y,
            a: color.a,
        }
    }

    fn rgba(self) -> Rgba {
        let h = self.h.rem_euclid(1.);
        let (c, y) = (normalize(self.c), normalize(self.y));
        let hs = h * 6.;
        let (th, tm) = if hs < 1. {
            (hs, LUMA[0] + LUMA[1] * hs)
        } else if hs < 2. {
            (2. - hs, LUMA[1] + LUMA[0] * (2. - hs))
        } else if hs < 3. {
            (hs - 2., LUMA[1] + LUMA[2] * (hs - 2.))
        } else if hs < 4. {
            (4. - hs, LUMA[2] + LUMA[1] * (4. - hs))
        } else if hs < 5. {
            (hs - 4., LUMA[2] + LUMA[0] * (hs - 4.))
        } else {
            (6. - hs, LUMA[0] + LUMA[2] * (6. - hs))
        };
        let (tn, to, tp) = if tm >= y {
            (
                y - y * c,
                y + y * c * (th - tm) / tm,
                y + y * c * (1. - tm) / tm,
            )
        } else {
            (
                y - (1. - y) * c * tm / (1. - tm),
                y + (1. - y) * c * (th - tm) / (1. - tm),
                y + (1. - y) * c,
            )
        };
        let (r, g, b) = if hs < 1. {
            (tp, to, tn)
        } else if hs < 2. {
            (to, tp, tn)
        } else if hs < 3. {
            (tn, tp, to)
        } else if hs < 4. {
            (tn, to, tp)
        } else if hs < 5. {
            (to, tn, tp)
        } else {
            (tp, tn, to)
        };
        Rgba {
            r: igamma(r),
            g: igamma(g),
            b: igamma(b),
            a: self.a,
        }
    }
}

/// `KColorUtils::mix`: `a` moved toward `b` by `bias`, in premultiplied
/// sRGB.
pub(crate) fn mix(a: Rgba, b: Rgba, bias: f32) -> Rgba {
    if bias <= 0. || bias.is_nan() {
        return a;
    }
    if bias >= 1. {
        return b;
    }
    let lerp = |x: f32, y: f32| x + (y - x) * bias;
    let alpha = lerp(a.a, b.a);
    if alpha <= 0. {
        return Rgba {
            r: 0.,
            g: 0.,
            b: 0.,
            a: 0.,
        };
    }
    let channel = |x: f32, y: f32| normalize(lerp(x * a.a, y * b.a)) / alpha;
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    }
}

/// `KColorUtils::darken`.
fn darken(color: Rgba, ky: f32, kc: f32) -> Rgba {
    let mut hcy = Hcy::new(color);
    hcy.y = normalize(hcy.y * (1. - ky));
    hcy.c = normalize(hcy.c * kc);
    hcy.rgba()
}

/// `KColorUtils::lighten`.
fn lighten(color: Rgba, ky: f32, kc: f32) -> Rgba {
    let mut hcy = Hcy::new(color);
    hcy.y = 1. - normalize((1. - hcy.y) * (1. - ky));
    hcy.c = 1. - normalize((1. - hcy.c) * kc);
    hcy.rgba()
}

/// `KColorUtils::shade`.
fn shade(color: Rgba, ky: f32, kc: f32) -> Rgba {
    let mut hcy = Hcy::new(color);
    hcy.y = normalize(hcy.y + ky);
    hcy.c = normalize(hcy.c + kc);
    hcy.rgba()
}

fn contrast_ratio(y1: f32, y2: f32) -> f32 {
    if y1 > y2 {
        (y1 + 0.05) / (y2 + 0.05)
    } else {
        (y2 + 0.05) / (y1 + 0.05)
    }
}

/// `KColorUtils::tint`: `base` tinted toward `color`, keeping enough
/// contrast with `base`.
fn tint(base: Rgba, color: Rgba, amount: f32) -> Rgba {
    if amount <= 0. || amount.is_nan() {
        return base;
    }
    if amount >= 1. {
        return color;
    }
    let base_luma = luma(base);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let tinted = |a: f32| {
        let mut hcy = Hcy::new(mix(base, color, a.powf(0.3)));
        hcy.y = lerp(base_luma, hcy.y, a);
        hcy
    };
    let ri = contrast_ratio(base_luma, luma(color));
    let rg = 1. + (ri + 1.) * amount * amount * amount;
    let (mut low, mut high, mut a) = (0., 1., 0.5);
    for _ in 0..12 {
        a = 0.5 * (low + high);
        if contrast_ratio(base_luma, tinted(a).y) > rg {
            high = a;
        } else {
            low = a;
        }
    }
    tinted(a).rgba()
}

/// Kirigami's `ColorUtils::linearInterpolation`: `a` moved toward `b` by
/// `balance` in Qt's integer HSV, as Kirigami draws its separators.
pub(crate) fn hsv_interpolate(a: Rgba, b: Rgba, balance: f32) -> Rgba {
    let (h1, s1, v1) = qt_hsv(a);
    let (h2, s2, v2) = qt_hsv(b);
    let lerp = |x: f32, y: f32| x + (y - x) * balance;
    // A gray has no hue (QColor reports -1); it takes the other color's, so
    // mixing toward white or black keeps the hue.
    let (h1, h2) = match (h1, h2) {
        (-1, -1) => (0, 0),
        (-1, h) | (h, -1) => (h, h),
        hues => hues,
    };
    let hue = lerp(h1 as f32, h2 as f32).rem_euclid(360.);
    from_qt_hsv(
        hue,
        lerp(s1 as f32, s2 as f32).clamp(0., 255.),
        lerp(v1 as f32, v2 as f32).clamp(0., 255.),
        lerp(a.a, b.a),
    )
}

/// `QColor::hue()`, `saturation()` and `value()`: hue in degrees (-1 for a
/// gray), saturation and value from 0 to 255.
fn qt_hsv(color: Rgba) -> (i32, i32, i32) {
    let byte = |x: f32| (normalize(x) * 255.).round();
    let (r, g, b) = (byte(color.r), byte(color.g), byte(color.b));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let value = max as i32;
    if delta == 0. {
        return (-1, 0, value);
    }
    let saturation = (255. * delta / max).round() as i32;
    let hue = if r == max {
        (g - b) / delta
    } else if g == max {
        2. + (b - r) / delta
    } else {
        4. + (r - g) / delta
    } * 60.;
    (hue.rem_euclid(360.).round() as i32 % 360, saturation, value)
}

fn from_qt_hsv(hue: f32, saturation: f32, value: f32, alpha: f32) -> Rgba {
    let (s, v) = (saturation / 255., value / 255.);
    let h = hue / 60.;
    let i = h.floor();
    let f = h - i;
    let p = v * (1. - s);
    let q = v * (1. - s * f);
    let t = v * (1. - s * (1. - f));
    let (r, g, b) = match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Rgba { r, g, b, a: alpha }
}

// ---------------------------------------------------------------------------
// Color schemes, from KColorScheme.

/// How a color scheme changes colors in one state (`[ColorEffects:…]`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct StateEffects {
    /// 0 none, 1 shade, 2 darken, 3 lighten.
    intensity: (u8, f32),
    /// 0 none, 1 desaturate, 2 fade, 3 tint; and the color to fade or tint
    /// toward.
    color: (u8, f32, Rgba),
    /// 0 none, 1 fade, 2 tint, toward the background.
    contrast: (u8, f32),
}

impl StateEffects {
    /// `[ColorEffects:Disabled]`, with KColorScheme's defaults.
    fn disabled(config: &KConfig) -> StateEffects {
        const GROUP: &str = "ColorEffects:Disabled";
        if !config.flag(GROUP, "Enable").unwrap_or(true) {
            return StateEffects {
                intensity: (0, 0.),
                color: (0, 0., rgb8(0, 0, 0)),
                contrast: (0, 0.),
            };
        }
        let effect = |key: &str, default: u8| {
            config
                .number(GROUP, key)
                .map_or(default, |n| n.clamp(0., 3.) as u8)
        };
        let amount = |key: &str, default: f32| config.number(GROUP, key).unwrap_or(default);
        StateEffects {
            intensity: (effect("IntensityEffect", 2), amount("IntensityAmount", 0.1)),
            color: (
                effect("ColorEffect", 0),
                amount("ColorAmount", 0.),
                config.color(GROUP, "Color").unwrap_or(rgb8(56, 56, 56)),
            ),
            contrast: (effect("ContrastEffect", 1), amount("ContrastAmount", 0.65)),
        }
    }

    /// `StateEffects::brush(background)`.
    fn background(&self, color: Rgba) -> Rgba {
        let (kind, amount) = self.intensity;
        let color = match kind {
            1 => shade(color, amount, 0.),
            2 => darken(color, amount, 1.),
            3 => lighten(color, amount, 1.),
            _ => color,
        };
        let (kind, amount, target) = self.color;
        match kind {
            1 => darken(color, 0., 1. - amount),
            2 => mix(color, target, amount),
            3 => tint(color, target, amount),
            _ => color,
        }
    }

    /// `StateEffects::brush(foreground, background)`.
    fn foreground(&self, color: Rgba, background: Rgba) -> Rgba {
        let (kind, amount) = self.contrast;
        let color = match kind {
            1 => mix(color, background, amount),
            2 => tint(color, background, amount),
            _ => color,
        };
        self.background(color)
    }
}

/// The colors of a scheme the Breeze look draws with, in the active and
/// disabled states: the part of `KColorScheme::createApplicationPalette`
/// it needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Palette {
    pub(crate) window: Rgba,
    pub(crate) window_text: Rgba,
    pub(crate) button: Rgba,
    pub(crate) button_text: Rgba,
    /// `QPalette::Highlight`: the selection background, which is the accent.
    pub(crate) highlight: Rgba,
    /// The view's neutral text, for Breeze's neutral highlight.
    pub(crate) neutral: Rgba,
}

/// A color scheme, resolved into the palettes Qt apps get from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scheme {
    pub(crate) active: Palette,
    pub(crate) disabled: Palette,
    /// `[KDE] frameContrast`: how far frames and separators move from the
    /// background toward the text.
    pub(crate) frame_contrast: f32,
}

impl Scheme {
    /// The scheme a `kdeglobals` describes. Keys it lacks take
    /// KColorScheme's defaults, which are Breeze Light's, so an empty file
    /// gives Breeze Light.
    pub(crate) fn from_config(config: &KConfig) -> Scheme {
        let read =
            |group: &str, key: &str, default: Rgba| config.color(group, key).unwrap_or(default);
        let window = read("Colors:Window", "BackgroundNormal", rgb8(239, 240, 241));
        let window_text = read("Colors:Window", "ForegroundNormal", rgb8(35, 38, 41));
        let button = read("Colors:Button", "BackgroundNormal", rgb8(252, 252, 252));
        let button_text = read("Colors:Button", "ForegroundNormal", rgb8(35, 38, 41));
        let highlight = read("Colors:Selection", "BackgroundNormal", rgb8(61, 174, 233));
        let view = read("Colors:View", "BackgroundNormal", rgb8(255, 255, 255));
        let neutral = read("Colors:View", "ForegroundNeutral", rgb8(246, 116, 0));
        let active = Palette {
            window,
            window_text,
            button,
            button_text,
            highlight,
            neutral,
        };

        // Each color set's text is faded toward its own background, then
        // every color gets the intensity and color effects. A disabled
        // selection uses the window's colors, as in GTK.
        let effects = StateEffects::disabled(config);
        let disabled_window = effects.background(window);
        let disabled = Palette {
            window: disabled_window,
            window_text: effects.foreground(window_text, window),
            button: effects.background(button),
            button_text: effects.foreground(button_text, button),
            highlight: disabled_window,
            neutral: effects.foreground(neutral, view),
        };

        let frame_contrast = config
            .number("KDE", "frameContrast")
            .map_or(0.2, |n| n.clamp(0., 1.));
        Scheme {
            active,
            disabled,
            frame_contrast,
        }
    }

    /// Whether the scheme is dark: its window background is darker than
    /// mid-gray.
    pub(crate) fn is_dark(&self) -> bool {
        luma(self.active.window) < 0.5
    }
}

/// The keys of Breeze Dark (`BreezeDark.colors`, Plasma 6.8) that
/// [`Scheme::from_config`] reads, for drawing dark windows when the user's
/// scheme is light, and for previews.
pub(crate) const BREEZE_DARK: &str = "\
[Colors:Window]
BackgroundNormal=32,35,38
ForegroundNormal=252,252,252
[Colors:Button]
BackgroundNormal=41,44,48
ForegroundNormal=252,252,252
[Colors:Selection]
BackgroundNormal=61,174,233
[Colors:View]
BackgroundNormal=20,22,24
ForegroundNeutral=246,116,0
[ColorEffects:Disabled]
Color=56,56,56
ColorAmount=0
ColorEffect=0
ContrastAmount=0.65
ContrastEffect=1
IntensityAmount=0.1
IntensityEffect=2
";

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(color: Rgba) -> String {
        let byte = |x: f32| (normalize(x) * 255.).round() as u8;
        format!(
            "{:02x}{:02x}{:02x}",
            byte(color.r),
            byte(color.g),
            byte(color.b)
        )
    }

    /// Qt stores colors with 16 bits per channel and rounds them
    /// differently, so allow one step of difference per channel.
    fn assert_close(color: Rgba, expected: &str) {
        let expected = parse_color(&format!("#{expected}")).unwrap();
        let close = |a: f32, b: f32| (a - b).abs() <= 1.5 / 255.;
        assert!(
            close(color.r, expected.r) && close(color.g, expected.g) && close(color.b, expected.b),
            "got #{}, expected #{}",
            hex(color),
            hex(expected)
        );
    }

    // Expected values: what Qt 6.11 with plasma-integration and Breeze
    // 6.8.4 put in the application palette for the stock schemes.

    #[test]
    fn empty_config_is_breeze_light() {
        let scheme = Scheme::from_config(&KConfig::parse([""]));
        assert_close(scheme.active.window, "eff0f1");
        assert_close(scheme.active.button, "fcfcfc");
        assert_close(scheme.disabled.window, "e3e5e7");
        assert_close(scheme.disabled.window_text, "a0a1a3");
        assert_close(scheme.disabled.button, "f0f0f0");
        assert_close(scheme.disabled.button_text, "a8a9aa");
        assert_close(scheme.disabled.highlight, "e3e5e7");
        assert!(!scheme.is_dark());
    }

    #[test]
    fn breeze_dark_disabled_colors() {
        let scheme = Scheme::from_config(&KConfig::parse([BREEZE_DARK]));
        assert_close(scheme.disabled.window, "1f2124");
        assert_close(scheme.disabled.window_text, "686a6c");
        assert_close(scheme.disabled.button, "272a2e");
        assert_close(scheme.disabled.button_text, "6d6f72");
        assert!(scheme.is_dark());
    }

    #[test]
    fn breeze_frame_colors() {
        // Breeze's outline and pressed fill, as measured from QPushButton.
        let light = Scheme::from_config(&KConfig::parse([""])).active;
        assert_close(mix(light.button, light.button_text, 0.2), "d1d1d2");
        assert_close(mix(light.button, light.highlight, 0.3), "c3e5f6");
        assert_close(mix(light.button, light.highlight, 0.2), "d6ecf8");
        // The status bar separator, and Kirigami's.
        assert_close(mix(light.window, light.window_text, 0.2), "c6c8c9");
        assert_close(
            hsv_interpolate(light.window, light.window_text, 0.2),
            "c2c5c9",
        );
        let dark = Scheme::from_config(&KConfig::parse([BREEZE_DARK])).active;
        assert_close(mix(dark.button, dark.button_text, 0.2), "535659");
        assert_close(mix(dark.button, dark.highlight, 0.3), "2f5368");
        assert_close(
            hsv_interpolate(dark.window, dark.window_text, 0.2),
            "474c51",
        );
    }

    #[test]
    fn later_files_override_earlier_ones() {
        let system = "[Colors:Window]\nBackgroundNormal=1,2,3\nForegroundNormal=4,5,6\n";
        let user = "# comment\n[Colors:Window]\nBackgroundNormal[$e]=10,20,30\nBackgroundNormal[de]=0,0,0\n";
        let config = KConfig::parse([system, user]);
        assert_eq!(
            config.get("Colors:Window", "BackgroundNormal"),
            Some("10,20,30")
        );
        assert_eq!(
            config.get("Colors:Window", "ForegroundNormal"),
            Some("4,5,6")
        );
        let nested = KConfig::parse(["[Colors:Header][Inactive]\nBackgroundNormal=1,1,1\n"]);
        assert_eq!(
            nested.get("Colors:Header/Inactive", "BackgroundNormal"),
            Some("1,1,1")
        );
    }

    #[test]
    fn colors() {
        assert_eq!(parse_color("61,174,233"), Some(rgb8(61, 174, 233)));
        assert_eq!(parse_color("#3daee9"), Some(rgb8(61, 174, 233)));
        assert_eq!(parse_color("61,174"), None);
        assert_eq!(parse_color("red"), None);
    }

    #[test]
    fn qt_fonts() {
        assert_eq!(
            parse_qt_font("Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1"),
            Some(("Noto Sans".into(), 10.))
        );
        assert_eq!(
            parse_qt_font("Inter,-1,16,5,50,0,0,0,0,0"),
            Some(("Inter".into(), 12.))
        );
        assert_eq!(parse_qt_font("Hack,10.5"), Some(("Hack".into(), 10.5)));
        assert_eq!(parse_qt_font(""), None);
    }

    #[test]
    fn color_effects_round_trip_through_hcy() {
        for color in [rgb8(61, 174, 233), rgb8(246, 116, 0), rgb8(35, 38, 41)] {
            assert_close(Hcy::new(color).rgba(), &hex(color));
        }
        assert_close(tint(rgb8(255, 255, 255), rgb8(61, 174, 233), 0.), "ffffff");
    }
}
