// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

use gpui::{AnyElement, App, ElementId, IntoElement, Length, RenderOnce, Window};

use crate::look::Look;
use crate::looks;
use crate::theme::Theme;

/// A thin strip along the bottom edge of a window, holding labels and
/// buttons, drawn in the active look.
///
/// It has three regions: [`start`](BottomBar::start),
/// [`center`](BottomBar::center) and [`end`](BottomBar::end). The center
/// region stays centered in the bar whatever the widths of the other two.
/// Plain strings get the look's bar font and text color.
///
/// The bar holds no state: build it in your view's `render` from your own
/// state, and put it last in a column under the window's content. See
/// `docs/guide/bottom-bar.md`.
///
/// ```ignore
/// div()
///     .size_full()
///     .flex()
///     .flex_col()
///     .child(div().flex_1().child(content))
///     .child(
///         BottomBar::new()
///             .start(Button::new("Add").size(ControlSize::Small))
///             .end("3 items"),
///     )
/// ```
#[derive(IntoElement)]
pub struct BottomBar {
    #[cfg_attr(not(look_adwaita), allow(dead_code))]
    pub(crate) id: ElementId,
    pub(crate) start: Vec<AnyElement>,
    pub(crate) center: Vec<AnyElement>,
    pub(crate) end: Vec<AnyElement>,
    pub(crate) height: Option<Length>,
    pub(crate) revealed: bool,
    /// Look options, see [`crate::adwaita::BottomBarExt`].
    #[cfg_attr(not(look_adwaita), allow(dead_code))]
    pub(crate) adwaita: crate::adwaita::BarOptions,
    /// Look options, see [`crate::breeze::BottomBarExt`].
    #[cfg_attr(not(look_breeze), allow(dead_code))]
    pub(crate) breeze: crate::breeze::BarOptions,
}

impl Default for BottomBar {
    fn default() -> Self {
        BottomBar {
            id: ElementId::Name("gpui-vernacular-bottom-bar".into()),
            start: Vec::new(),
            center: Vec::new(),
            end: Vec::new(),
            height: None,
            revealed: true,
            adwaita: Default::default(),
            breeze: Default::default(),
        }
    }
}

impl BottomBar {
    /// An empty bar of the look's native height.
    pub fn new() -> Self {
        BottomBar::default()
    }

    /// Sets the element id. Only needed when one parent holds two bars.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Whether the bar is shown. Defaults to `true`.
    ///
    /// Hide a bar with `.revealed(false)` rather than by leaving it out, so
    /// each look can hide it its own way: the Adwaita look slides it down
    /// like `GtkActionBar`, the macOS and Breeze looks remove it at once.
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    /// Adds an item to the start region (the left, in left-to-right
    /// languages). Items appear in the order they are added.
    pub fn start(mut self, item: impl IntoElement) -> Self {
        self.start.push(item.into_any_element());
        self
    }

    /// Adds an item to the center region.
    pub fn center(mut self, item: impl IntoElement) -> Self {
        self.center.push(item.into_any_element());
        self
    }

    /// Adds an item to the end region (the right, in left-to-right
    /// languages).
    pub fn end(mut self, item: impl IntoElement) -> Self {
        self.end.push(item.into_any_element());
        self
    }

    /// Sets an exact height, replacing the look's native one. Takes any GPUI
    /// length: `px(40.)` for a fixed height, `relative(0.05)` for a fraction
    /// of the parent's height.
    ///
    /// Without it the bar is the native height, and grows if an item is
    /// taller.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = Some(height.into());
        self
    }
}

impl RenderOnce for BottomBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        match theme.look {
            #[cfg(look_macos)]
            Look::MacOs => looks::macos::bottom_bar(self, &theme),
            #[cfg(look_adwaita)]
            Look::Adwaita => looks::adwaita::bottom_bar(self, &theme, window, cx),
            #[cfg(look_breeze)]
            Look::Breeze => looks::breeze::bottom_bar(self, &theme, cx),
        }
    }
}
