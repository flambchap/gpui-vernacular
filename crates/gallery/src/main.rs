// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Opens one maximized window that follows the system theme, with a button in
//! the middle and a bottom bar whose small button hides and shows it.

use gpui::{
    App, Application, Bounds, Context, KeyBinding, Menu, MenuItem, Subscription, TitlebarOptions,
    Window, WindowBounds, WindowOptions, actions, div, prelude::*, px, size,
};
use gpui_widgets::{BottomBar, Button, ControlSize, Theme};

actions!(gallery, [Quit]);

struct Gallery {
    center_button_visible: bool,
    _appearance: Subscription,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Gallery {
            center_button_visible: true,
            // Redraw when the system switches between light and dark.
            _appearance: cx.observe_window_appearance(window, |_, _, cx| cx.notify()),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        let visible = self.center_button_visible;
        let toggle = Button::new(if visible { "Hide Button" } else { "Show Button" })
            .id("toggle-center-button")
            .size(ControlSize::Small)
            .on_click(cx.listener(|this, _, _, cx| {
                this.center_button_visible = !this.center_button_visible;
                cx.notify();
            }));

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
                    .when(visible, |content| content.child(Button::new("Advanced…"))),
            )
            .child(
                BottomBar::new()
                    .start(toggle)
                    .end(if visible { "Button shown" } else { "Button hidden" }),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        gpui_widgets::init(cx);

        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        cx.set_menus(vec![Menu {
            name: "gpui-widgets gallery".into(),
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
                    title: Some("gpui-widgets gallery".into()),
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
