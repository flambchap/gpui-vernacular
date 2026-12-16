// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Opens one maximized window that follows the system theme. In the middle:
//! a button, a flat and a disabled button, a row of buttons using the
//! Adwaita look options and one using the Breeze look options (plain buttons
//! in other looks), a button that hides and shows the bottom bar, and one
//! that switches its Breeze style. The bottom bar's small button hides and
//! shows the first button; in the Adwaita look its text is a caption.
//!
//! Preview another look with `GPUI_VERNACULAR_LOOK`, for example
//! `GPUI_VERNACULAR_LOOK=adwaita cargo run --bin gallery` on a Mac.

use gpui::{
    App, Application, Bounds, Context, KeyBinding, Menu, MenuItem, Subscription, TitlebarOptions,
    Window, WindowBounds, WindowOptions, actions, div, prelude::*, px, size,
};
use gpui_vernacular::adwaita::{
    BarText, BottomBarExt as _, ButtonExt as _, ButtonShape, ButtonStyle,
};
use gpui_vernacular::breeze::{self, BottomBarExt as _, ButtonExt as _};
use gpui_vernacular::{BottomBar, Button, ControlSize, Theme};

actions!(gallery, [Quit]);

struct Gallery {
    center_button_visible: bool,
    bar_revealed: bool,
    breeze_footer: bool,
    _appearance: Subscription,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Gallery {
            center_button_visible: true,
            bar_revealed: true,
            breeze_footer: false,
            // Redraw when the system switches between light and dark.
            _appearance: cx.observe_window_appearance(window, |_, _, cx| cx.notify()),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        let visible = self.center_button_visible;
        let toggle = Button::new(if visible {
            "Hide Button"
        } else {
            "Show Button"
        })
        .id("toggle-center-button")
        .size(ControlSize::Small)
        .on_click(cx.listener(|this, _, _, cx| {
            this.center_button_visible = !this.center_button_visible;
            cx.notify();
        }));

        let bar_revealed = self.bar_revealed;
        let bar_toggle = Button::new(if bar_revealed { "Hide Bar" } else { "Show Bar" })
            .id("toggle-bottom-bar")
            .on_click(cx.listener(|this, _, _, cx| {
                this.bar_revealed = !this.bar_revealed;
                cx.notify();
            }));

        let row = || div().flex().flex_row().items_center().gap(px(12.));
        // The shared API.
        let shared = row()
            .child(Button::new("Flat").flat(true))
            .child(Button::new("Disabled").disabled(true))
            .child(Button::new("Flat disabled").flat(true).disabled(true));

        // Adwaita look options. Other looks ignore them and draw plain buttons.
        let adwaita_options = row()
            .child(Button::new("Opaque").adwaita_style(ButtonStyle::Opaque))
            .child(Button::new("OSD").adwaita_style(ButtonStyle::Osd))
            .child(Button::new("Pill").adwaita_shape(ButtonShape::Pill))
            .child(Button::new("A").adwaita_shape(ButtonShape::Circular));

        // Breeze look options. Other looks ignore them and draw plain buttons.
        let breeze_footer = self.breeze_footer;
        let breeze_options = row()
            .child(Button::new("Round").breeze_round(true))
            .child(Button::new("Update").breeze_neutral_highlight(true))
            .child(
                Button::new(if breeze_footer {
                    "Status Bar Style"
                } else {
                    "Footer Style"
                })
                .id("toggle-breeze-bar-style")
                .flat(true)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.breeze_footer = !this.breeze_footer;
                    cx.notify();
                })),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.colors.window_background)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .items_center()
                    .justify_center()
                    .when(visible, |content| content.child(Button::new("Advanced…")))
                    .child(shared)
                    .child(adwaita_options)
                    .child(breeze_options)
                    .child(bar_toggle),
            )
            .child(
                BottomBar::new()
                    .revealed(bar_revealed)
                    .start(toggle)
                    .end(if visible {
                        "Button shown"
                    } else {
                        "Button hidden"
                    })
                    .adwaita_text(BarText::Caption)
                    .breeze_style(if breeze_footer {
                        breeze::BarStyle::Footer
                    } else {
                        breeze::BarStyle::StatusBar
                    }),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        gpui_vernacular::init(cx);

        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("ctrl-q", Quit, None),
        ]);
        cx.set_menus(vec![Menu {
            name: "gpui-vernacular gallery".into(),
            items: vec![MenuItem::action("Quit", Quit)],
        }]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        // The size the window returns to when un-maximized.
        let restore_bounds = Bounds::centered(None, size(px(900.), px(600.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Maximized(restore_bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("gpui-vernacular gallery".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Gallery::new(window, cx)),
        )
        .expect("failed to open the gallery window");
        cx.activate(true);
    });
}
