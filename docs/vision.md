# gpui-widgets: vision

## Purpose

`gpui-widgets` is a library of widgets for [GPUI](https://www.gpui.rs) apps
that look and feel like the native controls of the desktop they run on:
Cocoa on macOS, Windows 11 controls on Windows, and libadwaita, Breeze or
COSMIC on Linux.

A GPUI app built with these widgets should not look like a web page or a
custom-themed game UI. A button on macOS should look and behave like an
`NSButton`; the same button on GNOME should look and behave like a libadwaita
button.

## How it works

- **Everything is drawn by GPUI.** The library never embeds real native
  controls. Each look recreates its platform's controls with GPUI elements.
- **One API, many looks.** Each widget (`Button`, …) has a single public API.
  How it is drawn is decided by the active **look**. Each look lives in its
  own module (`looks/macos.rs`, …), so adding a look never changes the
  widget API.
- **Modern designs only.** Each look copies the current design of its
  platform and nothing older: macOS 26 (Tahoe), Windows 11, libadwaita,
  KDE Plasma 6 Breeze, COSMIC.
- **Close, not pixel-perfect.** The goal is that the widget feels native to
  someone used to the platform: sizes, shapes, colors, fonts and behavior
  (for example, macOS buttons have no hover effect). Exact pixel matching is
  not a goal.

## Looks

| Look        | Platform              | Status  |
|-------------|-----------------------|---------|
| `MacOs`     | macOS 26              | Started |
| `Windows11` | Windows 11            | Planned |
| `Adwaita`   | GNOME (libadwaita)    | Planned |
| `Breeze`    | KDE Plasma 6 (Qt 6)   | Planned |
| `Cosmic`    | COSMIC (libcosmic)    | Planned |

## Which looks are compiled in

Looks the target platform can never use are left out of release builds, to
keep apps small.

| Build                          | Looks compiled in                 |
|--------------------------------|-----------------------------------|
| Release, macOS                 | `MacOs`                           |
| Release, Windows               | `Windows11`                       |
| Release, Linux and other Unix  | `Adwaita`, `Breeze`, `Cosmic`     |
| Debug (any platform)           | All                               |
| Any build with `all-looks`     | All                               |

Debug builds include every look so any look can be previewed on any
machine. The `all-looks` Cargo feature forces them into a release build
(for a gallery or screenshot tool, for example).

A look that is not compiled in does not exist in the `Look` enum, so naming
it is a compile error. **Trade-off:** code such as
`set_look(cx, Look::Breeze)` builds in debug on a Mac but fails in a macOS
release build. Run `cargo build --release` in CI for every target platform
to catch this early, and wrap such code in the matching `cfg`.

The selection is done in `crates/widgets/build.rs`, which sets a
`look_<name>` cfg for every look that is both implemented and allowed for
the build.

## Choosing the look at runtime

The app calls `gpui_widgets::init(cx)` once at startup. The look is chosen
in this order, first match wins:

1. **The app**: `gpui_widgets::set_look(cx, Look::…)`.
2. **The user**: the `GPUI_WIDGETS_LOOK` environment variable
   (`macos`, `windows11`, `adwaita`, `breeze`, `cosmic`). A value naming a
   look that is not compiled in, or an unknown value, is ignored with a
   warning.
3. **Detection**:
   - macOS → `MacOs`
   - Windows → `Windows11`
   - Linux and other Unix, from `XDG_CURRENT_DESKTOP` (a colon-separated
     list): `COSMIC` → `Cosmic`; `KDE` → `Breeze`; GNOME and everything
     else (XFCE, Cinnamon, a bare window manager, …) → `Adwaita`.

The look is chosen once at startup and stored app-wide; the desktop
environment does not change while an app runs. Changing it with `set_look`
redraws every window.

## Following the system theme

Widgets follow the operating system's light/dark setting live: when the
user switches, every widget redraws in the new colors. Widgets read the
window's current appearance (`Window::appearance`) every time they are
drawn.

### Colors

For now each look carries built-in color tables for Light and Dark,
measured from the real platform controls. All colors are looked up in one
place, `Theme::resolve`, so a later version can read live system colors
(for example `NSColor` on macOS, which would also pick up Increase
Contrast and the accent color) without changing any widget.

The `Theme` also gives apps the colors they need around the widgets, such
as the window background.

### Fonts

Each look names its platform's default UI font for dialogs: on macOS that
is `.SystemUIFont` (SF Pro). Other platforms find this font through
different APIs (fontconfig/the desktop's settings on Linux, the system
message font on Windows); those lookups will sit behind the same `cfg`
switches as the looks themselves. If a look's font is not installed, for
example when previewing a Linux look on a Mac, the host's system UI font is
used.

## Widgets

### Button

A push button with a text label and an optional click handler.

macOS 26 look, regular size:

- 24 pt tall, about 6 pt corner radius, 13 pt horizontal padding.
- Fill: black at 7.8 % opacity (light) or white at 7.8 % (dark).
  Pressed: 16.9 %. Disabled: 3.9 %.
- Label: `.SystemUIFont` 13 pt, `controlTextColor` (85 % opacity);
  disabled 25 % opacity.
- No hover effect.

Planned for the button: the default (accent-colored) style, other control
sizes, the keyboard focus ring, and activation with Space/Enter.

## The gallery

`crates/gallery` is a demo app. It opens one maximized window whose
background follows the system theme, and shows the widgets in the current
look. It will grow to show every widget in every compiled-in look.
