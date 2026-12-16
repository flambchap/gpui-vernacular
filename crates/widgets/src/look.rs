// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Which look is active, and how it is chosen.

use gpui::{App, Global};

use crate::look_id::LookId;

/// Environment variable a user can set to override the detected look.
pub const LOOK_ENV_VAR: &str = "GPUI_VERNACULAR_LOOK";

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
    /// GNOME's libadwaita.
    #[cfg(look_adwaita)]
    Adwaita,
    /// KDE Plasma's Breeze.
    #[cfg(look_breeze)]
    Breeze,
}

impl Look {
    /// Every look compiled into this build.
    pub const ALL: &[Look] = &[
        #[cfg(look_macos)]
        Look::MacOs,
        #[cfg(look_adwaita)]
        Look::Adwaita,
        #[cfg(look_breeze)]
        Look::Breeze,
    ];

    /// The look's short name, as used by `GPUI_VERNACULAR_LOOK`.
    pub fn name(self) -> &'static str {
        self.id().name()
    }

    /// The compiled-in look with this name, if any. Case-insensitive.
    pub fn from_name(name: &str) -> Option<Look> {
        LookId::from_name(name).and_then(Look::from_id)
    }

    pub(crate) fn id(self) -> LookId {
        match self {
            #[cfg(look_macos)]
            Look::MacOs => LookId::MacOs,
            #[cfg(look_adwaita)]
            Look::Adwaita => LookId::Adwaita,
            #[cfg(look_breeze)]
            Look::Breeze => LookId::Breeze,
        }
    }

    /// The look for `id`, if it is compiled into this build.
    pub(crate) fn from_id(id: LookId) -> Option<Look> {
        Look::ALL.iter().copied().find(|look| look.id() == id)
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
/// Detects the platform's look and reads `GPUI_VERNACULAR_LOOK`.
pub fn init(cx: &mut App) {
    let detected = detect();
    let env = env_look(std::env::var(LOOK_ENV_VAR).ok().as_deref());
    cx.set_global(LookState {
        detected,
        env,
        app: None,
    });
    prepare(look(cx), cx);
}

/// Forces a look for the whole app, overriding `GPUI_VERNACULAR_LOOK` and
/// detection, and redraws every window.
pub fn set_look(cx: &mut App, look: Look) {
    state_mut(cx).app = Some(look);
    prepare(look, cx);
    cx.refresh_windows();
}

/// Reads what `look` needs from the system before anything is drawn in it,
/// so drawing never makes system calls. Does nothing when it was done.
fn prepare(look: Look, cx: &mut App) {
    match look {
        #[cfg(look_macos)]
        Look::MacOs => {}
        #[cfg(look_adwaita)]
        Look::Adwaita => crate::looks::adwaita::prepare(cx),
        #[cfg(look_breeze)]
        Look::Breeze => crate::looks::breeze::prepare(cx),
    }
}

/// The active look: the app's choice, else `GPUI_VERNACULAR_LOOK`, else the
/// detected one.
pub fn look(cx: &App) -> Look {
    cx.try_global::<LookState>()
        .expect("call gpui_vernacular::init(cx) before using gpui-vernacular")
        .current()
}

fn state_mut(cx: &mut App) -> &mut LookState {
    assert!(
        cx.has_global::<LookState>(),
        "call gpui_vernacular::init(cx) before using gpui-vernacular"
    );
    cx.global_mut::<LookState>()
}

/// The look for the platform this app runs on. macOS always gets `MacOs`.
#[cfg(target_os = "macos")]
fn detect() -> Look {
    Look::MacOs
}

/// The look for the platform this app runs on. On Linux and other Unix
/// systems that is the running desktop's look; when the desktop is unknown,
/// or its look is not implemented or not compiled in, it is `Adwaita`.
#[cfg(all(unix, not(target_os = "macos")))]
fn detect() -> Look {
    let wanted = crate::linux::desktop_look();
    match wanted.and_then(Look::from_id) {
        Some(look) => look,
        None => {
            if let Some(wanted) = wanted {
                log::info!(
                    "gpui-vernacular: the `{}` look is not available yet; using `adwaita`",
                    wanted.name()
                );
            }
            Look::Adwaita
        }
    }
}

/// Windows always gets `Windows11`, which does not exist yet, so `lib.rs`
/// stops the build before this is ever compiled into an app.
#[cfg(not(unix))]
fn detect() -> Look {
    unreachable!("gpui-vernacular has no look for this platform")
}

/// Parses `GPUI_VERNACULAR_LOOK`. Unknown or not-compiled-in values are ignored
/// with a warning.
fn env_look(value: Option<&str>) -> Option<Look> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    let Some(id) = LookId::from_name(value) else {
        let names: Vec<&str> = LookId::ALL.iter().map(|id| id.name()).collect();
        log::warn!(
            "gpui-vernacular: unknown {LOOK_ENV_VAR}={value}; expected one of {}",
            names.join(", ")
        );
        return None;
    };
    let look = Look::from_id(id);
    if look.is_none() {
        log::warn!(
            "gpui-vernacular: {LOOK_ENV_VAR}={value} is not compiled into this build; ignoring it"
        );
    }
    look
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_ids_round_trip_through_names() {
        for id in LookId::ALL {
            assert_eq!(LookId::from_name(id.name()), Some(id));
            assert_eq!(LookId::from_name(&id.name().to_uppercase()), Some(id));
        }
        assert_eq!(LookId::from_name("nonsense"), None);
    }

    #[test]
    fn every_compiled_look_is_implemented() {
        for look in Look::ALL {
            assert!(look.id().is_implemented());
            assert_eq!(Look::from_id(look.id()), Some(*look));
        }
    }

    #[test]
    fn env_value_parsing() {
        assert_eq!(env_look(None), None);
        assert_eq!(env_look(Some("")), None);
        assert_eq!(env_look(Some("nonsense")), None);
        // Known, but not implemented, so never compiled in.
        assert_eq!(env_look(Some("cosmic")), None);
        #[cfg(look_macos)]
        assert_eq!(env_look(Some(" MacOS ")), Some(Look::MacOs));
        #[cfg(look_adwaita)]
        assert_eq!(env_look(Some("Adwaita")), Some(Look::Adwaita));
        #[cfg(look_breeze)]
        assert_eq!(env_look(Some("breeze")), Some(Look::Breeze));
    }

    #[test]
    fn app_beats_env_beats_detection() {
        let look = Look::ALL[0];
        let state = |env, app| LookState {
            detected: look,
            env,
            app,
        };
        assert_eq!(state(None, None).current(), look);
        assert_eq!(state(Some(look), None).current(), look);
        assert_eq!(state(None, Some(look)).current(), look);
    }
}
