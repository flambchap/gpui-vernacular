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

// Every platform gets its own look and nothing else: macOS always draws
// `MacOs`, Windows always `Windows11`. Until a platform's look exists, the
// library does not build for it.
#[cfg(no_native_look)]
compile_error!(
    "gpui-vernacular has no look for this target platform yet: \
     macOS uses `MacOs`, Windows `Windows11`, Linux and other Unix `Adwaita`."
);

mod bottom_bar;
mod button;
mod control_size;
#[cfg(look_breeze)]
mod kde;
#[cfg(all(unix, not(target_os = "macos")))]
mod linux;
mod look;
mod look_id;
mod looks;
mod theme;

pub mod adwaita;
pub mod breeze;

pub use bottom_bar::BottomBar;
pub use button::Button;
pub use control_size::ControlSize;
pub use look::{Look, init, look, set_look};
pub use theme::{Appearance, BottomBarColors, ButtonColors, Colors, Theme};
