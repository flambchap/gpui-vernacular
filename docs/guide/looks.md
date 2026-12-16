# Looks

A **look** is the style of one platform's design system: macOS 26, Windows
11, libadwaita, Breeze, COSMIC, elementary OS. Every widget is drawn in the
active look. You write the UI once; the look makes it native.

## Setting up

Call `gpui_vernacular::init(cx)` once at startup, before opening windows.
It picks the look and reads what the look needs from the system (on GNOME,
the user's font), so nothing is read while drawing.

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
   `windows11`, `adwaita`, `breeze`, `cosmic`, `elementary`). A look that
   is not compiled into the build is ignored with a warning.
3. **The platform**:
   - macOS always gets `MacOs`.
   - Windows always gets `Windows11`. That look doesn't exist yet, so the
     library doesn't build for Windows yet.
   - Linux and other Unix systems get the running desktop's look: `Breeze`
     on KDE Plasma and LXQt, `Cosmic` on COSMIC, `Elementary` on Pantheon,
     `Adwaita` on GNOME and every other desktop. The library finds the
     desktop from `XDG_CURRENT_DESKTOP` and other session variables, and
     from the desktop's own processes when the app was started without
     them. If it can't tell, or the desktop's look isn't available yet
     (Breeze, COSMIC and elementary are planned), it uses `Adwaita`.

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

Release builds contain only the looks the target platform can use (see
[`docs/vision.md`](../vision.md#which-looks-are-compiled-in)). Enable the
`all-looks` feature to preview in a release build.

## Look options

Each look can offer **look options**: settings for what only its platform
has, such as GNOME's flat and pill buttons. They live in the look's module,
`gpui_vernacular::<look>`, as extension traits on the widgets:

```rust
use gpui_vernacular::adwaita::{ButtonExt, ButtonStyle};

Button::new("Edit").adwaita_style(ButtonStyle::Flat)
```

The active look draws its own options; every other look ignores them. The
modules exist in every build, so this code compiles for every platform with
no `cfg`, and a preview of the Adwaita look shows the options too. Set the
options of every look you care about on the same widget; each look picks out
its own.

| Module | Options |
|--------|---------|
| `gpui_vernacular::adwaita` | [Button](button.md#adwaita-look-options): `adwaita_style`, `adwaita_shape`. [Bottom bar](bottom-bar.md#adwaita-look-options): `adwaita_text`, `adwaita_style`. |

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

`Theme::current(window, cx).font_family` and `.font_size` give you the same
font for your own text.

## Not yet available

- Breeze, COSMIC, elementary OS and Windows 11 looks.
- Following a font change while the app runs.
- High contrast, and the user's accent color.
