# Platform palette: design

User guide: [../guide/looks.md](../guide/looks.md#colors).
Code: `crates/widgets/src/kde.rs` (the file format, the color math, the
scheme), `src/linux.rs` (`kdeglobals`, reading the files),
`src/looks/breeze.rs` (`prepare`, `scheme`).

A **platform palette** (see `CONTEXT.md`) is the colors a user picked in
their platform's settings, drawn by a look in place of its built-in colors.
Only the Breeze look has one so far, because Plasma users change color
schemes and accents far more than users of other desktops, and Breeze shows
the accent even on a button at rest under the pointer.

## Where KDE keeps it

Qt apps on Plasma get their palette from the KDE platform theme
(plasma-integration), which builds it with
`KColorScheme::createApplicationPalette` from `kdeglobals`. KConfig merges
that file over a cascade, least important first:

1. each directory of `XDG_CONFIG_DIRS` (default `/etc/xdg`), from last to
   first; a Plasma session puts `~/.config/kdedefaults`, the look-and-feel
   package's defaults, at its front;
2. the user's `$XDG_CONFIG_HOME/kdeglobals` (default `~/.config`).

A key missing everywhere takes KColorScheme's compiled-in default, which is
Breeze Light. So an empty cascade gives Breeze Light, and the tests check
exactly that.

The accent: Qt's `Highlight`, which Breeze draws hover outlines and pressed
fills with, is `[Colors:Selection] BackgroundNormal` (KColorScheme's
`Selection` set), and KColorScheme reads no other accent key. We read the
same key, so the look shows whatever accent Qt apps show. `[General]
AccentColor`, which System Settings also writes, is not read; to verify
against plasma-workspace's colors module whether it can ever differ from
the selection color.

## What we read

| Palette role | `kdeglobals` key |
|--------------|------------------|
| `Window`, `WindowText` | `[Colors:Window] BackgroundNormal`, `ForegroundNormal` |
| `Button`, `ButtonText` | `[Colors:Button] BackgroundNormal`, `ForegroundNormal` |
| `Highlight` (accent) | `[Colors:Selection] BackgroundNormal` |
| Neutral text (Breeze's neutral highlight) | `[Colors:View] ForegroundNeutral`, faded over `[Colors:View] BackgroundNormal` when disabled |
| Frame contrast | `[KDE] frameContrast`, 0.2 by default, clamped to 0–1 |
| Disabled state | `[ColorEffects:Disabled]` |
| UI font | `[General] font` (see [fonts.md](fonts.md)) |

Colors are `r,g,b`, `r,g,b,a` or `#rrggbb`. The parser handles groups,
nested groups (`[Colors:Header][Inactive]`), comments, `[$i]` and `[$e]`
markers, and skips translated keys (`Key[de]`).

## Disabled colors

KDE doesn't store disabled colors. `KColorScheme` computes them from the
active ones with the `[ColorEffects:Disabled]` effects: text is faded
(`ContrastEffect` 1, `mix`) or tinted (2, `tint`) toward its color set's
background by `ContrastAmount`; then every color gets the intensity effect
(shade, darken or lighten by `IntensityAmount`, in KDE's HCY color space)
and the color effect (desaturate, fade or tint toward `Color`). A disabled
selection uses the window's colors. Defaults when keys are missing: enabled,
darken 0.1, no color effect, fade 0.65.

We port this, with KGuiAddons' `KColorUtils` (`mix`, `darken`, `lighten`,
`shade`, `tint`) and `KColorSpaces::KHCY` (Rec. 709 luma, gamma 2.2), in
`kde.rs`. Without it, a custom scheme's disabled buttons would be wrong, and
the stock schemes give an exact test: the port reproduces the disabled
palette Qt 6.11 builds for Breeze Light and Breeze Dark within one 8-bit
step per channel (Qt stores 16-bit channels and rounds differently).

Kirigami draws separators with `ColorUtils::linearInterpolation`, which
interpolates hue, saturation and value as Qt's integers; a gray's hue
(undefined, -1 in Qt) takes the other color's. Also ported.

## Light, dark and the window's appearance

The library follows each window's appearance live (`Window::appearance`,
which GPUI takes from the settings portal's `color-scheme` on Linux). A KDE
scheme is a single palette, light or dark. So the look draws a window with:

- the user's scheme, when it is as dark as the window: its window
  background's luma is under 0.5 for a dark window, at least 0.5 for a
  light one;
- otherwise Breeze Light or Breeze Dark, built from the same code
  (`kde::BREEZE_DARK` holds the Breeze Dark keys we read).

This keeps the shared promise (a dark window is dark) and the native one (a
Plasma user's own colors) whenever both can hold.

## When it is read

Once, from `prepare`, called by `init` and `set_look`, never while drawing.
The three schemes (the user's, Breeze Light, Breeze Dark) are resolved there
too, so drawing only picks one. A change of scheme while the app runs shows
after a restart. Watching `kdeglobals`, or the portal's KDE-specific
settings, is not done yet.

On platforms other than Linux, which have no KDE settings, nothing is read:
a preview draws Breeze Light or Breeze Dark.

## Measured values

Stock schemes, Plasma 6.8.4, Qt 6.11, palette read from a `QApplication`
with the KDE platform theme and a `kdeglobals` holding only the stock
scheme:

| Role | Breeze Light | Breeze Dark |
|------|--------------|-------------|
| `Window` (disabled) | #eff0f1 (#e3e5e7) | #202326 (#1f2124) |
| `WindowText` (disabled) | #232629 (#a0a1a3) | #fcfcfc (#686a6c) |
| `Button` (disabled) | #fcfcfc (#f0f0f0) | #292c30 (#272a2e) |
| `ButtonText` (disabled) | #232629 (#a8a9aa) | #fcfcfc (#6d6f72) |
| `Highlight` (disabled) | #3daee9 (#e3e5e7) | #3daee9 (#1f2124) |

## Out of scope

- Following changes live.
- The inactive-window palette (`[ColorEffects:Inactive]`, `[…][Inactive]`
  groups): the library has no inactive-window colors in any look yet.
- Other color sets (View, Header, Tooltip, Complementary) until a widget
  needs them.
- High contrast: KColorScheme picks a high-contrast scheme itself when the
  portal asks for one; to do with high contrast in every look.
- Platform palettes for other looks: GNOME's accent color (portal
  `accent-color`) is the natural next one.
