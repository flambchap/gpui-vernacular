# gpui-vernacular

Widgets for [GPUI](https://www.gpui.rs) apps that look and behave like the
native controls of the desktop they run on.

**Write your desktop UI once, in Rust, and have it look and behave natively
on macOS, Windows and each major Linux desktop. Then go further on any
platform you care about, without leaving the library.**

## Why

Cross-platform toolkits have long left a bad choice. Swing draws its own
widgets and looks native nowhere. SWT/JFace wraps the native controls, but
behaves differently on each platform and only offers what all platforms have
in common. So the usual advice is to write the business logic once and the
UI once per operating system, and on Linux that means more than once, since
a libadwaita app looks alien on KDE Plasma or COSMIC.

`gpui-vernacular` gives every widget one **shared API** that draws natively in
every **look** (macOS, Windows 11, libadwaita, Breeze, COSMIC, elementary
OS). Where you want more of one platform, **look options** give it to you
in the same code, with no `cfg`: each look draws its own and ignores the
others'. Controls only one platform has will be **look widgets**. Everything is drawn by GPUI on
the GPU, so apps are fast and light compared with WebView-based ones.

See [docs/vision.md](docs/vision.md) for the full design.

## Example

```rust
use gpui::{Context, Render, Window, div, prelude::*};
use gpui_vernacular::{BottomBar, Button, ControlSize, Theme};

struct Editor;

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.colors.window_background)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Button::new("Advanced…")),
            )
            .child(
                BottomBar::new()
                    .start(Button::new("Add").size(ControlSize::Small))
                    .end("Line 4, Column 10"),
            )
    }
}
```

Call `gpui_vernacular::init(cx)` once at startup. `cargo run --bin gallery`
shows the widgets in the current look. In a debug build any look can be
previewed exactly on any machine: `GPUI_VERNACULAR_LOOK=adwaita cargo run
--bin gallery` on a Mac draws the GNOME look. See
[docs/guide/looks.md](docs/guide/looks.md).

## Status

Early. Widgets: `Button`, `BottomBar`. Each has a guide in
[docs/guide/](docs/guide/).

| Look         | Platform            | Status  |
|--------------|---------------------|---------|
| `MacOs`      | macOS 26            | Started |
| `Adwaita`    | GNOME (libadwaita)  | Started |
| `Windows11`  | Windows 11          | Planned |
| `Breeze`     | KDE Plasma 6        | Planned |
| `Cosmic`     | COSMIC              | Planned |
| `Elementary` | elementary OS       | Planned |

## License

Licensed under the GNU Lesser General Public License v3.0 only, with a
static/dynamic linking exception
(`LGPL-3.0-only WITH LGPL-3.0-linking-exception`). See [LICENSE](LICENSE),
[COPYING.LESSER](COPYING.LESSER), [COPYING](COPYING) and
[LICENSE-EXCEPTION](LICENSE-EXCEPTION).

You may link this library, statically or dynamically, into software under
any license, including closed source. Modifications to the library itself
must be released under the same terms.

Unless you explicitly state otherwise, any contribution you intentionally
submit for inclusion in this project is licensed under the same terms,
without any additional terms or conditions.
