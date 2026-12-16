// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

use std::rc::Rc;

use gpui::{App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window};

use crate::control_size::ControlSize;
use crate::look::Look;
use crate::looks;
use crate::theme::Theme;

pub(crate) type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A push button with a text label, drawn in the active look.
///
/// See `docs/guide/button.md`.
///
/// ```ignore
/// Button::new("Advanced…").on_click(|_, _, _| println!("clicked"))
/// ```
#[derive(IntoElement)]
pub struct Button {
    pub(crate) id: ElementId,
    pub(crate) label: SharedString,
    pub(crate) disabled: bool,
    // Looks with a single button size (Adwaita, Breeze) don't read it.
    #[cfg_attr(not(look_macos), allow(dead_code))]
    pub(crate) size: ControlSize,
    pub(crate) flat: bool,
    pub(crate) on_click: Option<ClickHandler>,
    /// Look options, see [`crate::adwaita::ButtonExt`].
    pub(crate) adwaita: crate::adwaita::ButtonOptions,
    /// Look options, see [`crate::breeze::ButtonExt`].
    pub(crate) breeze: crate::breeze::ButtonOptions,
}

impl Button {
    /// A button showing `label`. Its element id defaults to the label; set
    /// [`Button::id`] when two buttons in the same parent share a label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Button {
            id: ElementId::Name(label.clone()),
            label,
            disabled: false,
            size: ControlSize::Regular,
            flat: false,
            on_click: None,
            adwaita: Default::default(),
            breeze: Default::default(),
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// A disabled button is dimmed and ignores clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// How big the button is drawn. Defaults to [`ControlSize::Regular`].
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// A flat button has no fill or frame until the pointer is over it, for
    /// buttons in toolbars and bars, or among content. Each look draws its
    /// own flat button: libadwaita's `.flat`, Breeze's flat `QPushButton`, a
    /// borderless `NSButton` on macOS. Defaults to `false`.
    pub fn flat(mut self, flat: bool) -> Self {
        self.flat = flat;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(window, cx);
        match theme.look {
            #[cfg(look_macos)]
            Look::MacOs => looks::macos::button(self, &theme, window, cx),
            #[cfg(look_adwaita)]
            Look::Adwaita => looks::adwaita::button(self, &theme),
            #[cfg(look_breeze)]
            Look::Breeze => looks::breeze::button(self, &theme, window, cx),
        }
    }
}
