// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! GPUI widgets that look and feel like the native controls of the desktop
//! they run on. See `docs/guide/` for how to use each widget and
//! `docs/vision.md` for the design.
//!
//! ```ignore
//! gpui_vernacular::init(cx);
//! // …
//! div().child(gpui_vernacular::Button::new("Advanced…"))
//! ```

#[cfg(not(any(look_macos, look_adwaita)))]
compile_error!(
    "gpui-vernacular has no look for this target platform yet. \
     Build in debug or enable the `all-looks` feature to use another platform's look."
);

mod bottom_bar;
mod button;
mod control_size;
mod look;
mod look_id;
mod looks;
mod theme;

#[cfg(look_adwaita)]
pub mod adwaita;

pub use bottom_bar::BottomBar;
pub use button::Button;
pub use control_size::ControlSize;
pub use look::{Look, init, look, set_look};
pub use theme::{Appearance, BottomBarColors, ButtonColors, Colors, Theme};
