# Bottom bar: design

User guide: [../guide/bottom-bar.md](../guide/bottom-bar.md).
Code: `crates/widgets/src/bottom_bar.rs`, drawing in `looks/<look>.rs`.

## What platforms do

Every platform has some bottom strip, but they disagree on what it is for:

| Platform   | Widget                                   | Meant for |
|------------|------------------------------------------|-----------|
| AppKit     | none; `NSWindow.setContentBorderThickness(_:for: .minY)` plus ordinary controls | both |
| GTK 4      | `GtkActionBar` (start / center / end); `GtkStatusbar` is deprecated | actions |
| libadwaita | `AdwToolbarView.add_bottom_bar()`: a slot, not a bar; status text discouraged in favour of toasts | actions |
| Qt Widgets | `QStatusBar` (left widgets, permanent right widgets, `showMessage`) | status |
| Win32 / WinForms / WPF | status bar controls (`StatusStrip`, …) | status |
| WinUI 3    | none; apps build one by hand             | both |

We call it a **bottom bar** (see `CONTEXT.md`), not a status bar or action
bar, because it holds both text and buttons.

## Decisions

- **A plain element, not a window wrapper.** The app places `BottomBar` last
  in a column. A wrapper like `AdwToolbarView` can be added on top later
  (for example when top bars exist) without changing `BottomBar`.
- **Stateless.** Like `Button`, it is a `RenderOnce` builder that the app
  rebuilds from its own state each render. No message stack, no timers.
- **Three regions** (start, center, end), like `GtkActionBar`. Start and end
  are both `flex_1` with a zero basis, so they always get equal widths and
  the center region stays centered in the bar. A center region wider than the
  free space squeezes them; they clip (`overflow_hidden`).
- **Items are any `IntoElement`.** The bar sets font family, size and text
  color on itself, so plain strings inherit the look's bar text style. No
  separate label widget.
- **Height.** Without `.height()`, the look's native height is a *minimum*
  (`min_h`), so a taller item grows the bar. With `.height(len)` it is exact
  (`h`), taking any GPUI `Length` so fixed and parent-relative heights both
  work. Item sizes depend on runtime layout (look, fonts, text), so there is
  no way to reject a too-tall item at compile time.
- **Smaller buttons come from `ControlSize`**, set by the app on each
  button, not from the bar shrinking its children: GPUI builders can't
  change children after they are built, and an explicit size also works
  outside bars.
- **Buttons in the bar are not restyled.** libadwaita draws icon buttons
  in an action bar flat, but keeps text buttons raised. We only have text
  buttons, so nothing changes. When icon buttons exist, the bar will need
  a way to make them flat in the Adwaita look.
- **Look options live in the look's module**, not on `BottomBar` itself
  (see "Shared API and look options" in `../vision.md`). `BottomBar` only
  stores them. They exist in every build (see [looks.md](looks.md)).
- **Hiding is shared API: `.revealed(bool)`.** Every platform can hide a
  bar, so it is not a look option: an option other looks ignore would leave
  the bar visible there. Each look hides it natively: Adwaita animates like
  `GtkActionBar:revealed`, macOS removes it at once. The animation needs to
  remember the last value across renders, so the bar keeps a small state
  (`Window::use_keyed_state`) under its id, `.id(…)`, which defaults to a
  fixed name. It requests animation frames only while sliding.
- **Out of scope for now:** icon buttons (need an icon source; SF Symbols
  can't be bundled), transient messages (libadwaita would show these as
  toasts, so they are a separate feature), looks other than macOS and
  Adwaita, tracking scrolling for a flat Adwaita bar (the app says whether
  content is under it), the inactive-window (backdrop) colors.

## macOS 26 look

Measured on macOS 26.7 with AppKit (`NSButton`, `NSFont`, `NSColor`).

| Property | Value | Source |
|----------|-------|--------|
| Native height | 28 pt | Chosen: a small button (20 pt) plus 4 pt above and below. AppKit has no fixed value; apps set the content border thickness. |
| Horizontal padding | 8 pt | Estimated |
| Gap between items and regions | 8 pt | Estimated |
| Background | window background | Same as AppKit's content border area in Tahoe |
| Top hairline | 1 px `separatorColor`: black 9.8 % (light), white 9.8 % (dark) | Measured |
| Text | `.SystemUIFont` 11 pt (`systemFontSize(for: .small)`), `secondaryLabelColor`: black 49.8 % (light), white 54.9 % (dark) | Measured |

### What macOS has beyond the shared API

None is implemented yet.

| Feature | AppKit | Becomes |
|---------|--------|---------|
| Square `+` / `−` buttons joined to the bar's edge, the usual buttons in Mac bottom bars | `NSButton` with `NSBezelStyle.smallSquare` | Depends on the button's macOS bezel look option. Until then the guide's advice to use small push buttons is a stand-in, not the native choice. |
| Dragging the bar moves the window, like the title bar | The content border area is part of the window frame | To verify on macOS 26, then do it in the macOS look without any option |
| How the bar looks in an inactive window | The window frame draws it | To verify on macOS 26 |

## Adwaita look

From libadwaita 1.10 (GTK 4.24): its stylesheet, and a real `GtkActionBar`
added as the bottom bar of an `AdwToolbarView`, rendered in light and dark.

We copy the toolbar view's `RAISED_BORDER` bottom bar style. It is the
modern libadwaita way to put an action bar under content, and it stays
visible without tracking scrolling. The default `FLAT` style has no
background or line, and only shows a shadow when content scrolls under it.

| Property | Value | Source |
|----------|-------|--------|
| Native height | 47 px: 6 + 34 (button) + 6, plus the 1 px line (46 px in the other styles) | Measured: the bar is 46 px; the line is a box shadow 1 px above it, which we draw as a top border inside |
| Padding | 6 px all around | `toolbarview > .bottom-bar actionbar > revealer > box`; measured |
| Gap between items and regions | 6 px | `actionbar` `border-spacing`; measured |
| Background | `--headerbar-bg-color`: #ffffff (light), #2e2e32 (dark) | CSS `.bottom-bar.raised`; measured |
| Top line | 1 px `--headerbar-darker-shade-color`: `rgb(0 0 6 / 12%)` (light), `rgb(0 0 12 / 90%)` (dark) | CSS `.bottom-bar.raised.border`; measured #dddddd / #03030e |
| Text | The user's UI font (Adwaita Sans 11 pt by default), `.dim-label` (55 % of the window text color) | CSS `--dim-opacity`; measured |
| Text, `BarText::Caption` | 82 % size (12.03 px), still dimmed | CSS `.caption` |
| Buttons | raised, 34 px, same as elsewhere | Measured: text buttons in an action bar are not flat |

A plain `GtkActionBar` (no toolbar view) differs a little: padding 7 px top,
6 px elsewhere, and its line is an inset shadow in `--headerbar-shade-color`.

### What GNOME has beyond the shared API

| Feature | Status |
|---------|--------|
| Caption-sized bar text (`.caption`) | Look option: `adwaita::BottomBarExt::adwaita_text(BarText::Caption)` |
| Raised bar with a shadow instead of the line (`ADW_TOOLBAR_RAISED`) | Look option: `adwaita_style(BarStyle::Raised)` |
| Flat bar (`ADW_TOOLBAR_FLAT`, libadwaita's default) | Look option: `adwaita_style(BarStyle::Flat { content_under })` |
| Revealing and hiding the bar with an animation (`GtkActionBar:revealed`) | Shared API: `BottomBar::revealed`, animated in this look |

Values for the styles, from the stylesheet:

| Style | Background | Above the bar | Source |
|-------|------------|---------------|--------|
| `RaisedBorder` | `--headerbar-bg-color` | 1 px `--headerbar-darker-shade-color` | `.bottom-bar.raised.border` |
| `Raised` | `--headerbar-bg-color` | shadows `0 -1px` and `0 -2px 4px`, both `--headerbar-shade-color` at 50 %: `rgb(0 0 6 / 12%)` light, `/ 36%` dark | `.bottom-bar.raised` |
| `Flat` | none | while content is under it: a 1 px line and a 4 px gradient fading upwards, `--shade-color` at 75 %: `rgb(0 0 6 / 7%)` light, `/ 25%` dark | `toolbarview.undershoot-bottom scrolledwindow > undershoot.bottom` |

Revealing: `GtkActionBar` wraps its box in a `GtkRevealer` with the
slide-up transition, GTK's default 250 ms, eased out with a cubic curve. We
clip the bar to the revealed height, so its top edge shows first, as in GTK.
The final step is exact: a hidden bar takes no space and isn't drawn.

## Adding a look

Add a `bottom_bar(bar, theme)` function to the look's module, fill in
`Colors::bottom_bar` in its theme, and add the match arm in
`BottomBar::render`. Native references: Adwaita and elementary use
`GtkActionBar`; Breeze uses `QStatusBar`; Windows 11 and COSMIC have no
widget, so copy a first-party app (Notepad, COSMIC Files). Add the values
here, in a section per look.
