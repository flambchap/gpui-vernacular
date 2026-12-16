// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Every look the library knows about, compiled in or not.
//!
//! This file is shared: `build.rs` includes it with `#[path]` to decide which
//! looks to compile, and the library uses it for detection and for parsing
//! `GPUI_VERNACULAR_LOOK`. It must not depend on anything outside `core`.

/// Identifies a look. Unlike the public [`Look`](crate::Look), every look has
/// a variant here, even when it is not compiled into this build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LookId {
    MacOs,
    Windows11,
    Adwaita,
    Breeze,
    Cosmic,
    Elementary,
}

impl LookId {
    pub(crate) const ALL: [LookId; 6] = [
        LookId::MacOs,
        LookId::Windows11,
        LookId::Adwaita,
        LookId::Breeze,
        LookId::Cosmic,
        LookId::Elementary,
    ];

    /// Short name, as used by `GPUI_VERNACULAR_LOOK` and the `look_<name>` cfg.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            LookId::MacOs => "macos",
            LookId::Windows11 => "windows11",
            LookId::Adwaita => "adwaita",
            LookId::Breeze => "breeze",
            LookId::Cosmic => "cosmic",
            LookId::Elementary => "elementary",
        }
    }

    /// Case-insensitive lookup by [`LookId::name`].
    pub(crate) fn from_name(name: &str) -> Option<LookId> {
        let name = name.trim();
        LookId::ALL
            .into_iter()
            .find(|id| id.name().eq_ignore_ascii_case(name))
    }

    /// Whether the look has an implementation yet. Flip this when its module
    /// under `src/looks/` lands. Used by `build.rs` and tests.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) const fn is_implemented(self) -> bool {
        matches!(self, LookId::MacOs | LookId::Adwaita)
    }
}
