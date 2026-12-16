# Bottom bar

A **bottom bar** is the thin strip along the bottom edge of a window that
holds labels and buttons: Finder's item count, Xcode's debug bar,
Transmission's add/remove buttons.

`BottomBar` draws one in the active look. On macOS it looks like the bar
AppKit draws under a window's content. On GNOME it looks like a libadwaita
action bar at the bottom of a toolbar view.

## Adding a bar to a window

Make the window's root a column. Put the content first and let it fill the
space, then put the bar last:

```rust
use gpui::{Context, Render, Window, div, prelude::*};
use gpui_vernacular::{BottomBar, Button, ControlSize, Theme};

struct MyView;

impl Render for MyView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.colors.window_background)
            .child(div().flex_1().child("…your content…"))
            .child(
                BottomBar::new()
                    .start(Button::new("Add").size(ControlSize::Small))
                    .end("3 items, 12 GB available"),
            )
    }
}
```

## Regions

The bar has three regions. Call a region's method once for each item; items
appear in the order you add them.

| Method      | Where (left-to-right languages) |
|-------------|---------------------------------|
| `.start(…)` | Left                            |
| `.center(…)`| Middle                          |
| `.end(…)`   | Right                           |

The center region stays centered in the bar whatever is in the other two.
Any GPUI element can be an item. Leave a region empty if you don't need it.

## Text

Pass a string to show text: `.end("Line 4, Column 10")`. It is drawn in the
look's font, size and color for bar text (on macOS: 11 pt, secondary label
color; on GNOME: 11 pt, dimmed). The text stays until your view renders the
bar with different text. On GNOME you can make it smaller, see
[Adwaita look options](#adwaita-look-options).

## Buttons

Use `Button` with `ControlSize::Small`, which is the size native bars use
on macOS. GNOME has one button size, so there it changes nothing:

```rust
BottomBar::new().start(
    Button::new("Remove")
        .size(ControlSize::Small)
        .on_click(|_, _, _| println!("remove")),
)
```

A regular-size button also works; the bar grows to fit it.

## Changing what the bar shows

The bar holds no state. Build it in `render` from your view's own fields,
and call `cx.notify()` when they change. This bar's button hides and shows
another button:

```rust
struct MyView {
    shown: bool,
}

impl Render for MyView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle = Button::new(if self.shown { "Hide Button" } else { "Show Button" })
            // The label changes, so give the button a fixed id.
            .id("toggle")
            .size(ControlSize::Small)
            .on_click(cx.listener(|this, _, _, cx| {
                this.shown = !this.shown;
                cx.notify();
            }));
        // …put `toggle` in `BottomBar::new().start(toggle)`…
    }
}
```

The gallery app (`crates/gallery`) does exactly this.

## Height

By default the bar is the look's native height (28 pt on macOS, 47 px on
GNOME) and grows if an item is taller. To set an exact height, pass any GPUI length:

```rust
BottomBar::new().height(px(40.))       // fixed
BottomBar::new().height(relative(0.05)) // 5 % of the parent's height
```

With an exact height the bar no longer grows; items taller than it are
clipped.

## Adwaita look options

The Adwaita look can draw the bar's text as a caption: smaller (82 %) and
still dimmed, like libadwaita's `.caption.dim-label`. It applies to all the
plain text in the bar. This is a *look option*: it exists only in builds
that include the Adwaita look, and other looks ignore it.

Write the bar once, and pass it through a function that has one version per
platform:

```rust
fn render_bar(&self) -> BottomBar {
    status_bar(BottomBar::new().end("3 items"))
}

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

On Linux, if the user picks another look (for example
`GPUI_VERNACULAR_LOOK=breeze`, once it exists), the option is ignored, so you
don't need to check the look yourself.

| Option | Values | Default |
|--------|--------|---------|
| `.adwaita_text(…)` | `BarText::Regular` (`.dim-label`), `BarText::Caption` (`.caption.dim-label`) | `Regular` |

## Not yet available

- Icon buttons.
- Temporary messages that disappear by themselves. Use your own timer and
  change the text in your view for now.
- Looks other than macOS and Adwaita.
