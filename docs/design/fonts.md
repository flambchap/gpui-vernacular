# Fonts: design

User guide: [../guide/looks.md](../guide/looks.md#fonts).
Code: `crates/widgets/src/looks/<look>.rs` (each look's font),
`src/linux.rs` (reading GNOME's and KDE's settings), `src/kde.rs` (parsing
KDE's).

## Rule

Prefer the user's settings. When they can't be read, or name a font that
isn't installed, use the look's default font, which the library makes sure
is there.

## Adwaita

| Platform | Font |
|----------|------|
| Linux and other Unix | The user's GNOME UI font, else Adwaita Sans 11 pt |
| Elsewhere (a preview) | Adwaita Sans 11 pt, GNOME's default |

### Where the user's font comes from

GTK 4 apps get the UI font from `GtkSettings:gtk-font-name`, which comes
from GNOME's `org.gnome.desktop.interface font-name` (through the settings
portal or xsettings), or from `gtk-font-name` in
`~/.config/gtk-4.0/settings.ini`. KDE's GTK settings module (kde-gtk-config)
writes `settings.ini`, and gsettings too where GNOME's schemas are installed.
GNOME's "Large Text" sets `org.gnome.desktop.interface text-scaling-factor`,
which scales the font size.

We read, once, from `init` or `set_look` (never while drawing):

1. `gsettings list-recursively org.gnome.desktop.interface`: one process
   for both `font-name` and `text-scaling-factor`. About as fast as
   starting any small program; it only runs when the Adwaita look is
   active.
2. If that fails (no `gsettings`, no GNOME schemas): `gtk-font-name` from
   `$XDG_CONFIG_HOME/gtk-4.0/settings.ini`.

Both values are Pango font descriptions, such as `Adwaita Sans 11` or
`Noto Sans Bold Italic 10`. We keep the first family and the size in points
(or pixels, with a `px` suffix), and drop style words: each look sets its own
weights (libadwaita buttons are bold whatever the UI font). Points become
pixels at 96 dpi, as GTK does.

The family must be in GPUI's font list (`TextSystem::all_font_names`),
compared case-insensitively. Otherwise the look uses Adwaita Sans at the
user's size. Generic names such as `Sans` aren't resolved through
fontconfig, so they also fall back to Adwaita Sans.

Not done: reading the settings over D-Bus (the portal's
`org.freedesktop.portal.Settings`) would avoid the process and allow
following changes live, but needs a D-Bus client dependency. Following a
change live is not done yet.

### The bundled font

`crates/widgets/fonts/adwaita-sans/AdwaitaSans-Regular.ttf`, Adwaita Sans
from adwaita-fonts 51, a variable font with every weight, about 880 KB.
SIL Open Font License 1.1 (`LICENSE` next to it), which allows bundling.

It is compiled into every build that has the Adwaita look, and registered
with GPUI only when the system lacks a font of that name, so a GNOME system
uses its own copy. It makes previews exact on any machine and gives Linux
systems without it (older GNOME, other desktops) the right fallback.

To verify on macOS: that GPUI picks the bold instance of the variable font
for button labels.

## Breeze

| Platform | Font |
|----------|------|
| Linux and other Unix | The user's KDE UI font, else Noto Sans 10 pt |
| Elsewhere (a preview) | Noto Sans 10 pt, Plasma's default |

### Where the user's font comes from

Qt apps on Plasma get their font from the KDE platform theme
(plasma-integration), which reads `font` in the `[General]` group of
`kdeglobals`, merged over KConfig's cascade (see
[platform-palette.md](platform-palette.md) for the files). The value is
`QFont::toString()`: `Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1`, that is
family, point size, pixel size (when the point size is -1), then style
fields we don't need. We keep the family and the size, and draw at 96 dpi
as Qt does; Wayland scales the result. When the key is missing, Plasma's
default is Noto Sans 10 pt.

KDE's `forceFontDPI` is an X11-only setting; the library targets Wayland and
ignores it.

The family must be installed, as for Adwaita; otherwise the look uses Noto
Sans at the user's size. Breeze sizes buttons and bars from the font's line
height, so the look reads the font's ascent and descent once, in `prepare`,
and rounds each as `QFontMetrics::height()` does (18 px for Noto Sans
10 pt).

### The bundled font

`crates/widgets/fonts/noto-sans/NotoSans-Regular.ttf`, Noto Sans 2.015
(Latin, Greek, Cyrillic) from Fedora's google-noto-sans-fonts 20251201,
about 620 KB. SIL Open Font License 1.1 (`LICENSE` next to it). Only the
regular weight: Breeze draws button and bar labels in it, never bold. It is
registered only when the system lacks a font of that name, like Adwaita
Sans.

## macOS

`.SystemUIFont` (SF Pro) at AppKit's sizes. AppKit has no user font
setting for controls. SF Pro can't be bundled (its license allows it only
on Apple platforms), so a macOS preview elsewhere uses the host's UI font.
