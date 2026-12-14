// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Which look is active, and how it is chosen.

use gpui::{App, Global};

/// Environment variable a user can set to override the detected look.
pub const LOOK_ENV_VAR: &str = "GPUI_WIDGETS_LOOK";

/// Names of every look the library knows, compiled in or not.
const KNOWN_NAMES: &[&str] = &["macos", "windows11", "adwaita", "breeze", "cosmic"];

/// The platform style widgets are drawn in.
///
/// Only looks compiled into this build exist: release builds contain just the
/// target platform's looks (see `docs/vision.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Look {
    /// macOS 26 (Tahoe).
    #[cfg(look_macos)]
    MacOs,
}

impl Look {
    /// Every look compiled into this build.
    pub const ALL: &[Look] = &[
        #[cfg(look_macos)]
        Look::MacOs,
    ];

    /// The look's short name, as used by `GPUI_WIDGETS_LOOK`.
    pub fn name(self) -> &'static str {
        match self {
            #[cfg(look_macos)]
            Look::MacOs => "macos",
        }
    }

    /// The compiled-in look with this name, if any. Case-insensitive.
    pub fn from_name(name: &str) -> Option<Look> {
        let name = name.trim().to_ascii_lowercase();
        Look::ALL.iter().copied().find(|look| look.name() == name)
    }
}

/// App-wide look state, stored as a GPUI global by [`init`].
struct LookState {
    detected: Look,
    env: Option<Look>,
    app: Option<Look>,
}

impl Global for LookState {}

impl LookState {
    fn current(&self) -> Look {
        self.app.or(self.env).unwrap_or(self.detected)
    }
}

/// Sets up the library. Call once at startup, before opening windows.
///
/// Detects the platform's look and reads `GPUI_WIDGETS_LOOK`.
pub fn init(cx: &mut App) {
    let detected = detect();
    let env = env_look(std::env::var(LOOK_ENV_VAR).ok().as_deref());
    cx.set_global(LookState { detected, env, app: None });
}

/// Forces a look for the whole app, overriding `GPUI_WIDGETS_LOOK` and
/// detection, and redraws every window.
pub fn set_look(cx: &mut App, look: Look) {
    state_mut(cx).app = Some(look);
    cx.refresh_windows();
}

/// The active look: the app's choice, else `GPUI_WIDGETS_LOOK`, else the
/// detected one.
pub fn look(cx: &App) -> Look {
    cx.try_global::<LookState>()
        .expect("call gpui_widgets::init(cx) before using gpui-widgets")
        .current()
}

fn state_mut(cx: &mut App) -> &mut LookState {
    assert!(
        cx.has_global::<LookState>(),
        "call gpui_widgets::init(cx) before using gpui-widgets"
    );
    cx.global_mut::<LookState>()
}

/// The look for the platform this app runs on.
fn detect() -> Look {
    let wanted = native_look_name(std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref());
    Look::from_name(wanted).unwrap_or_else(|| {
        let fallback = Look::ALL[0];
        log::warn!(
            "gpui-widgets: the `{wanted}` look is not implemented yet; using `{}`",
            fallback.name()
        );
        fallback
    })
}

/// Name of the platform's native look. `xdg_desktop` is the value of
/// `XDG_CURRENT_DESKTOP`, used on Linux and other Unix systems.
#[cfg_attr(target_os = "macos", allow(unused_variables))]
fn native_look_name(xdg_desktop: Option<&str>) -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows11"
    } else {
        desktop_look_name(xdg_desktop)
    }
}

/// Picks a Linux look from `XDG_CURRENT_DESKTOP` (a colon-separated list).
fn desktop_look_name(xdg_desktop: Option<&str>) -> &'static str {
    let desktops: Vec<String> = xdg_desktop
        .unwrap_or_default()
        .split(':')
        .map(|desktop| desktop.trim().to_ascii_uppercase())
        .collect();
    let has = |name: &str| desktops.iter().any(|desktop| desktop == name);
    if has("COSMIC") {
        "cosmic"
    } else if has("KDE") {
        "breeze"
    } else {
        "adwaita"
    }
}

/// Parses `GPUI_WIDGETS_LOOK`. Unknown or not-compiled-in values are ignored
/// with a warning.
fn env_look(value: Option<&str>) -> Option<Look> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    let look = Look::from_name(value);
    if look.is_none() {
        if KNOWN_NAMES.contains(&value.to_ascii_lowercase().as_str()) {
            log::warn!("gpui-widgets: {LOOK_ENV_VAR}={value} is not compiled into this build; ignoring it");
        } else {
            log::warn!(
                "gpui-widgets: unknown {LOOK_ENV_VAR}={value}; expected one of {}",
                KNOWN_NAMES.join(", ")
            );
        }
    }
    look
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_desktops_map_to_looks() {
        assert_eq!(desktop_look_name(Some("GNOME")), "adwaita");
        assert_eq!(desktop_look_name(Some("ubuntu:GNOME")), "adwaita");
        assert_eq!(desktop_look_name(Some("KDE")), "breeze");
        assert_eq!(desktop_look_name(Some("COSMIC")), "cosmic");
        assert_eq!(desktop_look_name(Some("pop:COSMIC")), "cosmic");
        assert_eq!(desktop_look_name(Some("XFCE")), "adwaita");
        assert_eq!(desktop_look_name(None), "adwaita");
    }

    #[test]
    fn env_value_parsing() {
        assert_eq!(env_look(None), None);
        assert_eq!(env_look(Some("")), None);
        assert_eq!(env_look(Some("nonsense")), None);
        #[cfg(look_macos)]
        assert_eq!(env_look(Some(" MacOS ")), Some(Look::MacOs));
    }

    #[test]
    fn app_beats_env_beats_detection() {
        let look = Look::ALL[0];
        let state = |env, app| LookState { detected: look, env, app };
        assert_eq!(state(None, None).current(), look);
        assert_eq!(state(Some(look), None).current(), look);
        assert_eq!(state(None, Some(look)).current(), look);
    }
}
