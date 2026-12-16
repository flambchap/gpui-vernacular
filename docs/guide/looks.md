# Looks

A **look** is the style of one platform's design system: macOS 26, Windows
11, libadwaita, Breeze, COSMIC. Every widget is drawn in the
active look. You write the UI once; the look makes it native.

## Setting up

Call `gpui_vernacular::init(cx)` once at startup, before opening windows.
It picks the look and reads what the look needs from the system (on GNOME,
the user's font; on KDE, the user's font and color scheme), so nothing is
read while drawing.

```rust
Application::new().run(|cx: &mut App| {
    gpui_vernacular::init(cx);
    // …open windows…
});
```

## Which look is used

The first of these that applies wins:

1. **Your app**: `gpui_vernacular::set_look(cx, Look::Adwaita)`.
2. **The user**: the `GPUI_VERNACULAR_LOOK` environment variable (`macos`,
   `windows11`, `adwaita`, `breeze`, `cosmic`). A look that
   is not compiled into the build is ignored with a warning.
3. **The platform**:
   - macOS always gets `MacOs`.
   - Windows always gets `Windows11`. That look doesn't exist yet, so the
     library doesn't build for Windows yet.
   - Linux and other Unix systems get the running desktop's look: `Breeze`
     on KDE Plasma and LXQt, `Cosmic` on COSMIC,
     `Adwaita` on GNOME and every other desktop. The library finds the
     desktop from `XDG_CURRENT_DESKTOP` and other session variables, and
     from the desktop's own processes when the app was started without
     them. If it can't tell, or the desktop's look isn't available yet
     (COSMIC is planned), it uses `Adwaita`.

`gpui_vernacular::look(cx)` tells you which look is active.

## Previewing another look

A debug build contains every look, so you can see your app exactly as it
looks on another platform without leaving your machine. On a Mac:

```bash
GPUI_VERNACULAR_LOOK=adwaita cargo run
```

draws every widget as on GNOME: the same sizes, colors, look options and
font (the library bundles Adwaita Sans). The preview shows a GNOME user's
default settings, since your Mac has no GNOME settings to read. Light and
dark follow your Mac's setting. What the library doesn't draw stays your
machine's: the window frame and title bar, and how the system renders text.

The same works for every look: `GPUI_VERNACULAR_LOOK=breeze` draws KDE
Plasma's defaults, Noto Sans 10 pt (bundled too) and the Breeze Light or
Breeze Dark color scheme, whatever your own desktop uses.

Release builds contain only the looks the target platform can use (see
[`docs/vision.md`](../vision.md#which-looks-are-compiled-in)). Enable the
`all-looks` feature to preview in a release build.

## Look options

Each look can offer **look options**: settings for what only its platform
has, such as GNOME's pill buttons or KDE's neutral highlight. They live in the look's module,
`gpui_vernacular::<look>`, as extension traits on the widgets:

```rust
use gpui_vernacular::adwaita::{ButtonExt, ButtonShape};

Button::new("Get Started").adwaita_shape(ButtonShape::Pill)
```

The active look draws its own options; every other look ignores them. The
modules exist in every build, so this code compiles for every platform with
no `cfg`, and a preview of the Adwaita look shows the options too. Set the
options of every look you care about on the same widget; each look picks out
its own.

| Module | Options |
|--------|---------|
| `gpui_vernacular::adwaita` | [Button](button.md#adwaita-look-options): `adwaita_style`, `adwaita_shape`. [Bottom bar](bottom-bar.md#adwaita-look-options): `adwaita_text`, `adwaita_style`. |
| `gpui_vernacular::breeze` | [Button](button.md#breeze-look-options): `breeze_round`, `breeze_neutral_highlight`. [Bottom bar](bottom-bar.md#breeze-look-options): `breeze_style`. |

Two looks' modules may have traits of the same name (`ButtonExt`). To use
both, import them anonymously:
`use gpui_vernacular::{adwaita::ButtonExt as _, breeze::ButtonExt as _};`.

## Colors

Each look draws in its platform's colors, light or dark as the system is
set. `Theme::current(window, cx).colors` gives you the same colors for your
own elements, such as the window background.

Most looks use the platform's stock colors. The **Breeze** look uses the
user's own color scheme instead (KDE System Settings → Colors & Themes →
Colors), including their accent color: on Linux it reads `kdeglobals` once,
in `init`. When the scheme doesn't suit the window (a dark scheme in a
window that is light, or the reverse), and in a preview, it uses Breeze
Light or Breeze Dark. A change of color scheme while the app runs shows
after a restart.

## Fonts

Each look draws in its platform's UI font:

- **macOS**: the system font, SF Pro, at the AppKit sizes.
- **Adwaita**: on Linux, the font the user chose in GNOME (Settings →
  Appearance, or GNOME Tweaks), at the size they chose and with their
  "Large Text" scaling. If the library can't read that setting, or the
  font isn't installed, it uses Adwaita Sans at 11 pt, GNOME's default. It
  bundles Adwaita Sans, so that font is always there. The font is read once,
  by `init` (or `set_look`): a change while the app runs shows after a
  restart.
- **Breeze**: on Linux, the font the user chose in KDE (System Settings →
  Text & Fonts, the "General" font), at its size. If it can't be read, or
  isn't installed, Noto Sans at 10 pt, Plasma's default, which the library
  bundles. Read once, like Adwaita's.

`Theme::current(window, cx).font_family` and `.font_size` give you the same
font for your own text.

## Not yet available

- COSMIC and Windows 11 looks.
- Following a font or color change while the app runs.
- High contrast; the user's accent color outside the Breeze look.
