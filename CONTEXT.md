# gpui-vernacular

A library of GPUI widgets that look and feel like the native controls of the
desktop they run on.

## Language

### Looks

**Look**:
The visual style of one platform's design system (macOS 26, Windows 11,
libadwaita, Breeze, COSMIC) that every widget is drawn in.
_Avoid_: Theme, skin, style

**Shared API**:
The part of a widget's interface that works in every look, so a UI written
with it once runs natively everywhere.
_Avoid_: Common API, generic API, core API

**Look option**:
A setting that only one look reads, for apps that want more of that
platform than the shared API offers; other looks ignore it.
_Avoid_: Platform-specific API, extension, override

**Look widget**:
A widget that only one look has, for a control that exists only on that
platform; it can be used only where that look is compiled in.
_Avoid_: Platform widget, native widget, extra widget

**Preview**:
Drawing a look on a machine of another platform, in a debug build, by
setting `GPUI_VERNACULAR_LOOK`. It must match the real platform exactly.
_Avoid_: Emulation, simulation

**Appearance**:
Light or dark, following the operating system setting, within a look.
_Avoid_: Mode, color scheme

**Platform palette**:
The colors a user picked in their platform's settings, such as a KDE color
scheme or an accent color, that a look draws with in place of its built-in
colors when they suit the window's appearance.
_Avoid_: Color scheme, user theme

### Widgets

**Control size**:
A named size of a control, such as regular or small, that each look maps to
its own dimensions.
_Avoid_: Scale, variant

**Bottom bar**:
A thin strip along the bottom edge of a window that holds labels and buttons.
_Avoid_: Status bar, action bar, footer

**Region**:
One of a bottom bar's three areas: start, center or end. The center region
stays centered in the bar whatever the widths of the other two.
_Avoid_: Section, slot, side
