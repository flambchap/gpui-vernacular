# gpui-vernacular: vision

## Goal

Write your desktop UI once, in Rust, and have it look and behave natively
on macOS, Windows and each major Linux desktop. Then go further on any
platform you care about, without leaving the library.

## Why this library exists

Cross-platform desktop toolkits have long made developers choose between
two bad options.

- **Swing** draws its own widgets. One code path, but the app looks like a
  Java app everywhere, and native on none of them.
- **SWT/JFace** wraps the real native controls: Win32 on Windows, Cocoa on
  macOS, GTK on Linux. In practice:
  - **The same code behaves differently per platform.** Events such as a
    click arrive differently at different times, and large SWT apps carry
    platform-specific hacks to make, say, the macOS version behave like
    everyone else's, even though the API was supposed to handle it.
  - **Apps still look alike everywhere.** Each platform has its own
    conventions, which a shared wrapper can't follow, so SWT apps look
    similar to each other on every platform despite using native controls.
  - **The API is the intersection of every platform.** A control or option
    only Windows has can't be used, because SWT has no way to reach
    anything that isn't common to all three.
  - **No GPU rendering**, and no way to see the GTK version of an app
    without a Linux machine.

The result is the advice Andrey Breslav, Kotlin's original designer, gave
in a talk (paraphrased): *write the business logic once, and the UI three
times, once per operating system.* (He said it in one of these talks:
[1](https://www.youtube.com/watch?v=QOIn8Uh3lkE),
[2](https://www.youtube.com/watch?v=XFmZq8RxAiw).) That is a hard sell. And
on Linux it is worse than three times: Linux is not one platform. A
libadwaita app looks alien on KDE Plasma or COSMIC, and the other way
round.

`gpui-vernacular` takes a third way:

- **Write the UI once** with each widget's **shared API**. It works in
  every look and follows each platform's best practices for you, as well as
  it can. That is enough to prototype and ship a general UI that looks at
  home on every platform.
- **Then go further where you care.** Each look adds **look options**
  (settings only its platform has) and **look widgets** (controls only its
  platform has). Look options sit in the same code as the shared API, and
  each look draws its own and ignores the others'. The
  intersection of all platforms is where the shared API stops, not where
  the library stops.
- **Draw everything with GPUI**, which renders on the GPU. The widgets
  behave the same in every look, any look can be previewed exactly on any
  machine in a debug build (Adwaita on a Mac, for example), and apps are
  fast. See
  [ADR 0001](adr/0001-draw-instead-of-wrapping-native-controls.md).

## Principles

- **Native beats looking the same everywhere.** The same app should look
  different on macOS, GNOME and KDE, because each platform's users expect
  their own conventions.
- **The shared API always works.** Every widget in the shared API draws in
  every look. When a platform has no such widget, the look draws the
  closest native equivalent (GNOME discourages status bars, so `BottomBar`
  draws a libadwaita action bar). Nothing in the shared API fails to compile
  or refuses to draw in some look.
- **Never the lowest common denominator.** What only one platform has
  becomes a look option or a look widget, never a reason to leave it out
  (see "Shared API and look options" below).
- **Any look previews exactly on any machine.** In a debug build, setting
  `GPUI_VERNACULAR_LOOK` draws an app exactly as on that platform: the same
  sizes, colors, fonts, behavior and look options, with the platform's
  default settings. Previewing GNOME or KDE on a Mac is a debugging tool,
  so a preview that differs from the real thing is a bug. Only what the
  library doesn't draw (the window frame, the host's text rasterizer) stays
  the host's. See [design/looks.md](design/looks.md#previews).
- **Fast and light.** Apps built with the library should be much faster and
  use much less memory than WebView-based apps (Electron, Tauri, Dioxus),
  and than JVM toolkits like SWT even once HotSpot has compiled
  everything. Squeezing out every CPU cycle is not the goal, but a widget
  never does blocking work or system calls while rendering, and never
  causes a redraw without a reason.

## What it is

`gpui-vernacular` is a library of widgets for [GPUI](https://www.gpui.rs) apps
that look and feel like the native controls of the desktop they run on:
Cocoa on macOS, Windows 11 controls on Windows, and libadwaita, Breeze
or COSMIC on Linux.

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
| `Adwaita`   | GNOME (libadwaita)    | Started |
| `Breeze`    | KDE Plasma 6 (Qt 6)   | Started |
| `Cosmic`    | COSMIC (libcosmic)    | Planned |

Linux desktops without a design system of their own (Xfce, Cinnamon,
MATE, Budgie, LXQt, …) use whichever GTK or Qt theme the user picked. The
library does not copy those themes; such desktops get the closest look
instead (see detection below). Theme families like Yaru on Ubuntu are
covered by accent colors rather than looks of their own: on current Ubuntu,
GNOME apps are libadwaita with an orange accent.

## Shared API and look options

The library never limits an app to what every platform has in common.
Each widget has one **shared API** that works in every look, and each look
may add **look options** (see [`CONTEXT.md`](../CONTEXT.md)) for what only
its platform offers. Other looks ignore a look option silently, so using
one is never a mistake.

This serves two kinds of apps:

- **Single-platform apps.** An app made only for Windows 11, say, still
  uses this cross-platform library, and gets the full power of its
  platform: every Windows 11-only option, not just what macOS and GNOME
  also have. It chose the platform, so it should be able to use it.
- **Cross-platform apps** that want to improve chosen parts of their UI on
  some platforms. The app writes its UI once with the shared API, then
  adds look options in the places it cares about, per platform and per
  look.

Each look has a public module, such as `gpui_vernacular::adwaita`, with
extension traits that add the look's options to shared widgets, such as
`ButtonExt::adwaita_style`. The modules exist in **every build**, whichever
looks are compiled in, so code that uses them needs no `cfg`. The app sets
the options of every look it cares about on the same widget, and each look
picks out its own:

```rust
use gpui_vernacular::adwaita::{BarText, BottomBarExt as _, ButtonExt as _, ButtonShape};
use gpui_vernacular::breeze::{BarStyle, BottomBarExt as _};

BottomBar::new()
    .start(Button::new("Add").adwaita_shape(ButtonShape::Pill))
    .end("3 items")
    .adwaita_text(BarText::Caption)
    .breeze_style(BarStyle::Footer)
```

On GNOME the bar has a pill button and caption text; on KDE Plasma it is a
Kirigami footer; on macOS every option is ignored; previewing Adwaita on a
Mac shows its options, exactly as on GNOME.
The choice between Linux looks, all compiled into the same build, is made at
runtime, and the same code serves each. (An earlier design compiled the
modules only with their look and had apps wrap option code in a `cfg`; that
broke previews, see [design/looks.md](design/looks.md#look-options-in-every-build).)

A look can also have **look widgets**: controls that exist only on its
platform, such as a libadwaita banner. They will live in the same public
module (`gpui_vernacular::adwaita::…`) and be compiled only with their
look. None exists yet; when the first one lands it needs a way for apps to
use it that keeps previews exact.

Look options never change the shared API: adding one touches only the
look's module and the widget's stored settings. Each widget's design doc
lists what its platforms offer beyond the shared API, and which of those
are look options.

| Look      | Module               | Options |
|-----------|----------------------|---------|
| `Adwaita` | `gpui_vernacular::adwaita` | `ButtonExt::adwaita_style`, `ButtonExt::adwaita_shape`, `BottomBarExt::adwaita_text`, `BottomBarExt::adwaita_style` |
| `Breeze`  | `gpui_vernacular::breeze`  | `ButtonExt::breeze_round`, `ButtonExt::breeze_neutral_highlight`, `BottomBarExt::breeze_style` |

## Which looks are compiled in

Looks the target platform can never use are left out of release builds, to
keep apps small.

| Build                          | Looks compiled in             |
|--------------------------------|-------------------------------|
| Release, macOS                 | `MacOs`                       |
| Release, Windows               | `Windows11`                   |
| Release, Linux and other Unix  | `Adwaita`, `Breeze`, `Cosmic` |
| Debug (any platform)           | All                           |
| Any build with `all-looks`     | All                           |

Debug builds include every look so any look can be previewed on any
machine. The `all-looks` Cargo feature forces them into a release build
(for a gallery or screenshot tool, for example).

Every build must contain its platform's own look: macOS needs `MacOs`,
Windows `Windows11`, Linux and other Unix `Adwaita`. `build.rs` sets the
`no_native_look` cfg when it is not implemented yet, and the library then
stops the build with a `compile_error!`. Until `Windows11` exists, the
library does not build for Windows, even in debug.

A look that is not compiled in does not exist in the `Look` enum, so naming
it is a compile error. **Trade-off:** code such as
`set_look(cx, Look::Breeze)` builds in debug on a Mac but fails in a macOS
release build. Run `cargo build --release` in CI for every target platform
to catch this early, and wrap such code in the matching `cfg`.

The selection is done in `crates/widgets/build.rs`, which sets a
`look_<name>` cfg for every look that is both implemented and allowed for
the build. Every look the library knows, compiled in or not, is listed once
in the internal `LookId` enum (`crates/widgets/src/look_id.rs`), which both
`build.rs` and the library use. The public `Look` enum has only the
compiled-in looks.

## Choosing the look at runtime

The app calls `gpui_vernacular::init(cx)` once at startup. The look is chosen
in this order, first match wins:

1. **The app**: `gpui_vernacular::set_look(cx, Look::…)`.
2. **The user**: the `GPUI_VERNACULAR_LOOK` environment variable
   (`macos`, `windows11`, `adwaita`, `breeze`, `cosmic`).
   A value naming a
   look that is not compiled in, or an unknown value, is ignored with a
   warning.
3. **Detection**:
   - macOS → `MacOs`, always.
   - Windows → `Windows11`, always (not built yet, see above).
   - Linux and other Unix → the running desktop's look, found from
     `XDG_CURRENT_DESKTOP` (each entry in order), `XDG_SESSION_DESKTOP`,
     `DESKTOP_SESSION`, desktop-specific session variables, and finally
     the desktop's own processes:

     | Desktop                        | Look         |
     |--------------------------------|--------------|
     | COSMIC                         | `Cosmic`     |
     | KDE Plasma, LXQt               | `Breeze`     |
     | GNOME, Cinnamon, Xfce, MATE, Budgie, Pantheon, Deepin, a bare window manager, … | `Adwaita` |

     When nothing names the desktop, or its look is not available yet,
     the look is `Adwaita`. Only Linux has this fallback. Details in
     [design/looks.md](design/looks.md).

The look is chosen once at startup and stored app-wide; the desktop
environment does not change while an app runs. Changing it with `set_look`
redraws every window.

## Following the system theme

Widgets follow the operating system's light/dark setting live: when the
user switches, every widget redraws in the new colors. Widgets read the
window's current appearance (`Window::appearance`) every time they are
drawn.

### High contrast (planned)

Adwaita, Breeze, COSMIC, macOS (Increase Contrast) and Windows (contrast
themes) all have a high-contrast mode for accessibility. It will be a
variant inside each look, alongside light and dark, not a separate look:
each look will carry color tables for light, dark, and their high-contrast
versions.

### Colors

For now each look carries built-in color tables for Light and Dark,
measured from the real platform controls. All colors and fonts are looked
up in one place, `Theme::resolve`, so a later version can read live system colors
without changing any widget:

- **macOS**: `NSColor`, which also gives Increase Contrast and the accent
  color.
- **Breeze**: the user's KDE color scheme, from `kdeglobals`, read once by
  `init`: the look's **platform palette** (see
  [design/platform-palette.md](design/platform-palette.md)).
- **Linux, other looks (planned)**: the XDG Desktop Portal setting
  namespace `org.freedesktop.appearance`, which GNOME, KDE and COSMIC all
  provide: `color-scheme` (light/dark), `accent-color` (the user's accent,
  e.g. GNOME 47+ accents and Ubuntu's orange) and `contrast` (high
  contrast).

The `Theme` also gives apps the colors they need around the widgets, such
as the window background.

### Fonts

Each look uses its platform's UI font, preferring the user's setting: on
macOS `.SystemUIFont` (SF Pro); in the Adwaita look the font chosen in
GNOME's settings, and in the Breeze look the one chosen in KDE's, read once
by `init` on Linux. When the setting can't be read or names a missing font,
a look uses its platform's default font. The Adwaita look bundles Adwaita
Sans and the Breeze look Noto Sans for that, so they also draw the right
font in a preview on any machine. SF Pro can't be bundled, so a macOS preview
elsewhere uses the host's UI font. See [design/fonts.md](design/fonts.md).

## Widgets

Every widget has two documents, written when the widget is added:

- a **guide** in `docs/guide/` for apps using the library, with matching
  rustdoc on the public types;
- a **design doc** in `docs/design/` for the library's developers: the
  decisions taken, what the platforms do, and each look's measurements.

| Widget      | Guide | Design |
|-------------|-------|--------|
| `Button`    | [guide/button.md](guide/button.md) | [design/button.md](design/button.md) |
| `BottomBar` | [guide/bottom-bar.md](guide/bottom-bar.md) | [design/bottom-bar.md](design/bottom-bar.md) |

Features that aren't widgets have the same two documents:

| Feature | Guide | Design |
|---------|-------|--------|
| Looks: choosing, previewing, look options | [guide/looks.md](guide/looks.md) | [design/looks.md](design/looks.md) |
| Fonts | [guide/looks.md](guide/looks.md#fonts) | [design/fonts.md](design/fonts.md) |
| Platform palette (the user's KDE color scheme) | [guide/looks.md](guide/looks.md#colors) | [design/platform-palette.md](design/platform-palette.md) |

The project's vocabulary (look, appearance, bottom bar, …) is defined in
[`CONTEXT.md`](../CONTEXT.md).

## The gallery

`crates/gallery` is a demo app. It opens one maximized window whose
background follows the system theme, and shows the widgets in the current
look: a button in the middle, flat and disabled buttons, a row of buttons
with the Adwaita look options and one with the Breeze look options, a
button that slides the bottom bar out and back, and a bottom bar whose
small button hides and shows the first button. Run it with
`GPUI_VERNACULAR_LOOK=adwaita` or `=breeze` to preview those looks anywhere. It will
grow to show every widget in every compiled-in look.
