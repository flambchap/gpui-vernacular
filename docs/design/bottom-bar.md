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
- **Out of scope for now:** icon buttons (need an icon source; SF Symbols
  can't be bundled), transient messages (libadwaita would show these as
  toasts, so they are a separate feature), looks other than macOS.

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

## Adding a look

Add a `bottom_bar(bar, theme)` function to the look's module, fill in
`Colors::bottom_bar` in its theme, and add the match arm in
`BottomBar::render`. Native references: Adwaita and elementary use
`GtkActionBar`; Breeze uses `QStatusBar`; Windows 11 and COSMIC have no
widget, so copy a first-party app (Notepad, COSMIC Files). Add the values
here, in a section per look.
