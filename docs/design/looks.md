# Looks: design

User guide: [../guide/looks.md](../guide/looks.md).
Code: `crates/widgets/src/look.rs` (choosing the look), `src/linux.rs`
(detecting the desktop), `build.rs` and `src/look_id.rs` (which looks are
compiled in), `src/<look>.rs` (look options).

## Choosing the look per platform

Decided by the project's goal: every platform gets its own look, and only
Linux has a fallback.

| Platform | Look | When it is not implemented |
|----------|------|----------------------------|
| macOS | `MacOs` | Not applicable: it is implemented |
| Windows | `Windows11` | The library does not build (`compile_error!` in `lib.rs`, from the `no_native_look` cfg `build.rs` sets). Drawing Windows apps in another platform's look would break "native beats looking the same". |
| Linux and other Unix | The desktop's look | `Adwaita` |

Linux falls back to Adwaita because Linux desktops without a design system
of their own (Xfce, Cinnamon, MATE, …) mostly run GTK apps, and on current
Ubuntu GNOME apps are libadwaita. A planned look (COSMIC)
also falls back to Adwaita until it lands; the log says so at
`info` level. Before this rule, the fallback was the first compiled-in look,
which in a debug build on KDE was `MacOs`.

## Detecting the Linux desktop

`linux::desktop_look`, once, from `init`. Sources in order; the first that
names a known desktop wins:

1. `XDG_CURRENT_DESKTOP`, each entry of the colon-separated list in order.
   The XDG spec orders the list by preference, so `pop:COSMIC` is COSMIC
   and `Budgie:GNOME` is Budgie (Adwaita). Unknown entries are skipped.
2. `XDG_SESSION_DESKTOP`.
3. `DESKTOP_SESSION`, which some display managers set to a session file
   path such as `/usr/share/xsessions/plasma`; only its name is used.
4. Variables only one desktop sets: `KDE_FULL_SESSION`,
   `KDE_SESSION_VERSION` (KDE); `GNOME_DESKTOP_SESSION_ID`,
   `MATE_DESKTOP_SESSION_ID`.
5. The desktop's own processes (`/proc/<pid>/comm`): `cosmic-comp`,
   `plasmashell`, `kwin_wayland`, `gala`, `gnome-shell`, … This catches
   apps started with a reduced environment (`sudo`, `ssh -X`, some
   launchers and IDEs). It reads one small file per process, a few
   milliseconds, and only when the environment had no answer.

Names are compared case-insensitively. Window managers and desktops
without a design system (Sway, Hyprland, i3, Xfce, Cinnamon, MATE, LXDE,
Deepin, …) are known names that map to Adwaita, so they stop the search
rather than fall through to the process scan.

Not used: `loginctl`/D-Bus session queries (a dependency or a subprocess
for no better answer), `XDG_DATA_DIRS` guesses.

## Look options in every build

Look options (`gpui_vernacular::<look>`) are compiled into every build,
whichever looks are compiled in; only the look's drawing code
(`looks/<look>.rs`) depends on its `look_<name>` cfg. Widgets store each
look's options unconditionally.

Why: the first design compiled `gpui_vernacular::adwaita` only with the
Adwaita look, and told apps to wrap option code in
`#[cfg(all(unix, not(target_os = "macos")))]`. That broke previews: a
debug build on a Mac has the Adwaita look, but the app's `cfg` left the
options out, so `GPUI_VERNACULAR_LOOK=adwaita` drew something no GNOME user
sees. And code written without the `cfg` built in debug on a Mac but failed
in a release build. An app can't test the library's own `look_<name>` cfgs,
so no `cfg` the app writes matches "the look is compiled in" exactly.

Cost: a few bytes per widget for options no compiled-in look reads, and
the option types in the binary. No drawing code.

**Look widgets** (none yet) still need an answer. They draw something only
one look has, so they can't simply be ignored like an option. When the
first one lands, it must keep previews exact too: for example compile the
widget with its look, and offer the app a macro or a public cfg that is true
exactly when the look is compiled in.

## Previews

The vision promises that any look can be previewed on any machine in a
debug build. That means the preview must draw exactly what the platform
draws, which requires:

- **Look options apply** in previews (see above).
- **The look's font is there.** The Adwaita look bundles Adwaita Sans and
  the Breeze look Noto Sans (see [fonts.md](fonts.md)); macOS's SF Pro
  can't be bundled, so a macOS preview elsewhere uses the host's UI font.
- **Settings read from the platform come from the platform only.** A
  preview uses the platform's defaults, not the host's settings: an
  Adwaita preview on a Mac draws GNOME's default font, not the Mac's, and a
  Breeze preview draws Breeze Light or Breeze Dark, not the host's colors.
  On a Linux machine, the Adwaita and Breeze looks read GNOME's and KDE's
  settings wherever they are, so a Breeze preview on a GNOME machine with
  a `kdeglobals` uses it.

A preview can't change what the library doesn't draw: the window frame and
title bar, and how the host rasterizes text.
