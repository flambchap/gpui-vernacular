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
  platform has). The app reaches them through Rust's conditional
  compilation, or dynamic dispatch when the choice is made at runtime. The
  intersection of all platforms is where the shared API stops, not where
  the library stops.
- **Draw everything with GPUI**, which renders on the GPU. The widgets
  behave the same in every look, any look can be previewed on any machine
  in a debug build (Adwaita on a Mac, for example), and apps are fast. See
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
- **Fast and light.** Apps built with the library should be much faster and
  use much less memory than WebView-based apps (Electron, Tauri, Dioxus),
  and than JVM toolkits like SWT even once HotSpot has compiled
  everything. Squeezing out every CPU cycle is not the goal, but a widget
  never does blocking work or system calls while rendering, and never
  causes a redraw without a reason.

## What it is

`gpui-vernacular` is a library of widgets for [GPUI](https://www.gpui.rs) apps
that look and feel like the native controls of the desktop they run on:
Cocoa on macOS, Windows 11 controls on Windows, and libadwaita, Breeze,
COSMIC or elementary OS on Linux.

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
  KDE Plasma 6 Breeze, COSMIC, elementary OS.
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
| `Breeze`    | KDE Plasma 6 (Qt 6)   | Planned |
| `Cosmic`    | COSMIC (libcosmic)    | Planned |
| `Elementary`| elementary OS (Pantheon, Granite) | Planned |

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

How a look option is offered depends on the case:

- **Extra compilation**, the usual way. Each look has a public module,
  such as `gpui_vernacular::adwaita`, that exists only when the look is
  compiled in (see below). It holds extension traits that add the look's
  options to shared widgets, such as `BottomBarExt::adwaita_text`. The app
  puts the code that uses it behind the matching `cfg`, typically one
  function per platform:

  ```rust
  #[cfg(all(unix, not(target_os = "macos")))]
  fn status_bar(bar: BottomBar) -> BottomBar {
      use gpui_vernacular::adwaita::{BarText, BottomBarExt};
      bar.adwaita_text(BarText::Caption)
  }

  #[cfg(not(all(unix, not(target_os = "macos"))))]
  fn status_bar(bar: BottomBar) -> BottomBar {
      bar
  }
  ```

- **Dynamic dispatch**, where the choice can only be made at runtime, for
  example between Linux looks that are all compiled into the same build.

A look can also have **look widgets**: controls that exist only on its
platform, such as a libadwaita banner. They live in the same public module
(`gpui_vernacular::adwaita::…`), exist only when the look is compiled in, and
are used behind the same `cfg` as look options. None exists yet.

Look options never change the shared API: adding one touches only the
look's module and the widget's stored settings. Each widget's design doc
lists what its platforms offer beyond the shared API, and which of those
are look options.

| Look      | Module               | Options |
|-----------|----------------------|---------|
| `Adwaita` | `gpui_vernacular::adwaita` | `BottomBarExt::adwaita_text` |

## Which looks are compiled in

Looks the target platform can never use are left out of release builds, to
keep apps small.

| Build                          | Looks compiled in                 |
|--------------------------------|-----------------------------------|
| Release, macOS                 | `MacOs`                           |
| Release, Windows               | `Windows11`                       |
| Release, Linux and other Unix  | `Adwaita`, `Breeze`, `Cosmic`, `Elementary` |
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
the build. Every look the library knows, compiled in or not, is listed once
in the internal `LookId` enum (`crates/widgets/src/look_id.rs`), which both
`build.rs` and the library use. The public `Look` enum has only the
compiled-in looks.

## Choosing the look at runtime

The app calls `gpui_vernacular::init(cx)` once at startup. The look is chosen
in this order, first match wins:

1. **The app**: `gpui_vernacular::set_look(cx, Look::…)`.
2. **The user**: the `GPUI_VERNACULAR_LOOK` environment variable
   (`macos`, `windows11`, `adwaita`, `breeze`, `cosmic`, `elementary`).
   A value naming a
   look that is not compiled in, or an unknown value, is ignored with a
   warning.
3. **Detection**:
   - macOS → `MacOs`
   - Windows → `Windows11`
   - Linux and other Unix, from `XDG_CURRENT_DESKTOP` (a colon-separated
     list, compared case-insensitively), first match wins:

     | `XDG_CURRENT_DESKTOP` contains | Look         |
     |--------------------------------|--------------|
     | `COSMIC`                       | `Cosmic`     |
     | `KDE`, `LXQt`                  | `Breeze`     |
     | `Pantheon`                     | `Elementary` |
     | anything else: `GNOME`, `X-Cinnamon`, `XFCE`, `MATE`, `Budgie`, `Deepin`, a bare window manager, … | `Adwaita` |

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
measured from the real platform controls. All colors are looked up in one
place, `Theme::resolve`, so a later version can read live system colors
without changing any widget:

- **macOS**: `NSColor`, which also gives Increase Contrast and the accent
  color.
- **Linux (planned)**: the XDG Desktop Portal setting namespace
  `org.freedesktop.appearance`, which GNOME, KDE and COSMIC all provide:
  `color-scheme` (light/dark), `accent-color` (the user's accent, e.g.
  GNOME 47+ accents and Ubuntu's orange) and `contrast` (high contrast).
  One API covers every Linux look.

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

Every widget has two documents, written when the widget is added:

- a **guide** in `docs/guide/` for apps using the library, with matching
  rustdoc on the public types;
- a **design doc** in `docs/design/` for the library's developers: the
  decisions taken, what the platforms do, and each look's measurements.

| Widget      | Guide | Design |
|-------------|-------|--------|
| `Button`    | [guide/button.md](guide/button.md) | [design/button.md](design/button.md) |
| `BottomBar` | [guide/bottom-bar.md](guide/bottom-bar.md) | [design/bottom-bar.md](design/bottom-bar.md) |

The project's vocabulary (look, appearance, bottom bar, …) is defined in
[`CONTEXT.md`](../CONTEXT.md).

## The gallery

`crates/gallery` is a demo app. It opens one maximized window whose
background follows the system theme, and shows the widgets in the current
look: a button in the middle, and a bottom bar whose small button hides and
shows it. On Linux the bar uses the Adwaita caption look option. It will
grow to show every widget in every compiled-in look.
