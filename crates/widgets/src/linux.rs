// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! What the library reads from a Linux (or other Unix) desktop: which desktop
//! is running, and GNOME's font settings. See `docs/vision.md`, "Choosing the
//! look at runtime", and `docs/design/fonts.md`.
//!
//! Everything here runs once, from `init` or `set_look`, never while drawing.

use std::path::Path;
use std::process::Command;

use crate::look_id::LookId;

/// The look of the running desktop, or `None` when no clue names a known
/// desktop.
///
/// Tries, in order: `XDG_CURRENT_DESKTOP` (each entry of the
/// colon-separated list in turn), `XDG_SESSION_DESKTOP`, `DESKTOP_SESSION`,
/// desktop-specific session variables, then the desktop's own processes in
/// `/proc`, for apps started with a reduced environment (`sudo`, `ssh`, some
/// launchers).
pub(crate) fn desktop_look() -> Option<LookId> {
    let var = |name: &str| std::env::var(name).ok();
    desktop_look_from(var, running_processes)
}

/// [`desktop_look`] with its sources passed in, for tests.
pub(crate) fn desktop_look_from(
    var: impl Fn(&str) -> Option<String>,
    processes: impl FnOnce() -> Vec<String>,
) -> Option<LookId> {
    let named = |value: Option<String>| -> Option<LookId> {
        value?
            .split(':')
            .find_map(|name| look_for_name(desktop_name(name)))
    };
    named(var("XDG_CURRENT_DESKTOP"))
        .or_else(|| named(var("XDG_SESSION_DESKTOP")))
        .or_else(|| named(var("DESKTOP_SESSION")))
        .or_else(|| session_variable_look(&var))
        .or_else(|| processes().iter().find_map(|name| look_for_process(name)))
}

/// `DESKTOP_SESSION` may be a path to a session file, such as
/// `/usr/share/xsessions/plasma`; keep only its name.
fn desktop_name(value: &str) -> &str {
    let value = value.trim();
    let name = value.rsplit('/').next().unwrap_or(value);
    name.strip_suffix(".desktop").unwrap_or(name)
}

/// The look for one desktop name, compared case-insensitively. Names of
/// desktops without a design system of their own (Xfce, Cinnamon, MATE, …)
/// map to Adwaita, so they stop the search too.
fn look_for_name(name: &str) -> Option<LookId> {
    let name = name.to_ascii_lowercase();
    let look = match name.as_str() {
        "cosmic" => LookId::Cosmic,
        "kde" | "plasma" | "plasmawayland" | "plasmax11" | "kde-plasma" | "lxqt" => LookId::Breeze,
        "gnome" | "gnome-classic" | "gnome-xorg" | "gnome-wayland" | "gnome-flashback"
        | "ubuntu" | "ubuntu-xorg" | "ubuntu-wayland" | "unity" | "pantheon" | "budgie"
        | "budgie-desktop" | "x-cinnamon" | "cinnamon" | "cinnamon2d" | "xfce" | "mate"
        | "deepin" | "lxde" | "enlightenment" | "phosh" | "sway" | "hyprland" | "niri" | "i3"
        | "openbox" => LookId::Adwaita,
        _ => return None,
    };
    Some(look)
}

/// Variables that only one desktop's session sets.
fn session_variable_look(var: &impl Fn(&str) -> Option<String>) -> Option<LookId> {
    if var("KDE_FULL_SESSION").is_some() || var("KDE_SESSION_VERSION").is_some() {
        Some(LookId::Breeze)
    } else if var("GNOME_DESKTOP_SESSION_ID").is_some() || var("MATE_DESKTOP_SESSION_ID").is_some()
    {
        Some(LookId::Adwaita)
    } else {
        None
    }
}

/// The look for a desktop's own shell or compositor process.
fn look_for_process(name: &str) -> Option<LookId> {
    match name {
        "cosmic-comp" | "cosmic-session" | "cosmic-panel" => Some(LookId::Cosmic),
        "plasmashell" | "kwin_wayland" | "kwin_x11" | "lxqt-session" => Some(LookId::Breeze),
        "gnome-shell" | "gala" | "cinnamon" | "xfce4-session" | "mate-session" | "budgie-wm" => {
            Some(LookId::Adwaita)
        }
        _ => None,
    }
}

/// The names (`/proc/<pid>/comm`) of the running processes. Empty where
/// there is no `/proc`.
fn running_processes() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
        })
        .filter_map(|entry| std::fs::read_to_string(entry.path().join("comm")).ok())
        .map(|name| name.trim().to_owned())
        .collect()
}

/// The text of every `kdeglobals` in KConfig's cascade, least important
/// first: each directory of `XDG_CONFIG_DIRS` from last to first (Plasma puts
/// its look-and-feel defaults, `~/.config/kdedefaults`, at the front), then
/// the user's own `$XDG_CONFIG_HOME/kdeglobals`. Files that are missing or
/// unreadable are skipped; with none, the result is empty.
#[cfg(look_breeze)]
pub(crate) fn kdeglobals() -> Vec<String> {
    let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    let mut dirs: Vec<std::path::PathBuf> = match var("XDG_CONFIG_DIRS") {
        Some(dirs) => std::env::split_paths(&dirs).collect(),
        None => vec!["/etc/xdg".into()],
    };
    dirs.reverse();
    if let Some(home) = var("XDG_CONFIG_HOME")
        .map(Into::into)
        .or_else(|| var("HOME").map(|home| Path::new(&home).join(".config")))
    {
        dirs.push(home);
    }
    dirs.iter()
        .filter_map(|dir| std::fs::read_to_string(dir.join("kdeglobals")).ok())
        .collect()
}

/// GNOME's UI font as the user set it: a family and a size in points, with
/// GNOME's text scaling factor already applied.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UiFont {
    pub(crate) family: String,
    pub(crate) size_pt: f32,
}

/// Reads the UI font GTK apps use: GNOME's `org.gnome.desktop.interface`
/// settings (`font-name`, `text-scaling-factor`), else `gtk-font-name` in
/// GTK 4's `settings.ini`. `None` when neither is there or readable.
pub(crate) fn ui_font() -> Option<UiFont> {
    gsettings_font().or_else(settings_ini_font)
}

fn gsettings_font() -> Option<UiFont> {
    // One process for both keys.
    let output = Command::new("gsettings")
        .args(["list-recursively", "org.gnome.desktop.interface"])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    parse_gsettings(&String::from_utf8_lossy(&output.stdout))
}

/// Parses `gsettings list-recursively org.gnome.desktop.interface`.
fn parse_gsettings(listing: &str) -> Option<UiFont> {
    let value = |key: &str| {
        listing.lines().find_map(|line| {
            let mut parts = line.splitn(3, ' ');
            let (_schema, name, value) = (parts.next()?, parts.next()?, parts.next()?);
            (name == key).then(|| value.trim())
        })
    };
    let mut font = parse_font_description(value("font-name")?.trim_matches('\''))?;
    if let Some(factor) = value("text-scaling-factor").and_then(|value| value.parse::<f32>().ok())
        && factor.is_finite()
        && factor > 0.
    {
        font.size_pt *= factor;
    }
    Some(font)
}

fn settings_ini_font() -> Option<UiFont> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(Into::into)
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".config")))?;
    let ini = std::fs::read_to_string(config.join("gtk-4.0/settings.ini")).ok()?;
    parse_settings_ini(&ini)
}

fn parse_settings_ini(ini: &str) -> Option<UiFont> {
    ini.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "gtk-font-name")
            .then(|| parse_font_description(value.trim().trim_matches('"')))
            .flatten()
    })
}

/// Words a Pango font description may put after the family name.
const PANGO_STYLE_WORDS: &[&str] = &[
    "normal",
    "roman",
    "oblique",
    "italic",
    "small-caps",
    "all-small-caps",
    "petite-caps",
    "all-petite-caps",
    "unicase",
    "title-caps",
    "ultra-condensed",
    "extra-condensed",
    "condensed",
    "semi-condensed",
    "semi-expanded",
    "expanded",
    "extra-expanded",
    "ultra-expanded",
    "thin",
    "ultra-light",
    "extra-light",
    "light",
    "semi-light",
    "demi-light",
    "book",
    "regular",
    "medium",
    "semi-bold",
    "demi-bold",
    "bold",
    "ultra-bold",
    "extra-bold",
    "heavy",
    "black",
    "ultra-heavy",
    "extra-heavy",
];

/// Parses a Pango font description such as `Adwaita Sans 11` or
/// `Noto Sans Bold Italic 10`: the first family, and the size in points.
/// Style words are dropped: each look sets its own weights.
fn parse_font_description(description: &str) -> Option<UiFont> {
    let mut words: Vec<&str> = description.split_whitespace().collect();
    let size_pt = match words.last().copied() {
        Some(last) => match last.strip_suffix("px") {
            Some(pixels) => pixels.parse::<f32>().ok().map(|px| px * 72. / 96.),
            None => last.parse::<f32>().ok(),
        },
        None => None,
    };
    let size_pt = size_pt.filter(|size| size.is_finite() && *size > 0.);
    if size_pt.is_some() {
        words.pop();
    }
    while words
        .last()
        .is_some_and(|word| PANGO_STYLE_WORDS.contains(&word.to_ascii_lowercase().as_str()))
    {
        words.pop();
    }
    let family = words.join(" ");
    let family = family.split(',').next().unwrap_or_default().trim();
    if family.is_empty() {
        return None;
    }
    Some(UiFont {
        family: family.to_owned(),
        size_pt: size_pt.unwrap_or(11.),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(vars: &[(&str, &str)], processes: &[&str]) -> Option<LookId> {
        desktop_look_from(
            |name| {
                vars.iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| value.to_string())
            },
            || processes.iter().map(|name| name.to_string()).collect(),
        )
    }

    #[test]
    fn xdg_current_desktop_entries_are_tried_in_order() {
        let cases = [
            ("GNOME", Some(LookId::Adwaita)),
            ("ubuntu:GNOME", Some(LookId::Adwaita)),
            ("Budgie:GNOME", Some(LookId::Adwaita)),
            ("X-Cinnamon", Some(LookId::Adwaita)),
            ("XFCE", Some(LookId::Adwaita)),
            ("MATE", Some(LookId::Adwaita)),
            ("KDE", Some(LookId::Breeze)),
            ("LXQt", Some(LookId::Breeze)),
            ("COSMIC", Some(LookId::Cosmic)),
            ("pop:COSMIC", Some(LookId::Cosmic)),
            ("pop:GNOME", Some(LookId::Adwaita)),
            ("Pantheon", Some(LookId::Adwaita)),
            ("nonsense", None),
        ];
        for (desktop, expected) in cases {
            assert_eq!(
                detect(&[("XDG_CURRENT_DESKTOP", desktop)], &[]),
                expected,
                "{desktop}"
            );
        }
    }

    #[test]
    fn other_clues_are_used_when_xdg_current_desktop_is_missing() {
        assert_eq!(
            detect(&[("XDG_SESSION_DESKTOP", "plasma")], &[]),
            Some(LookId::Breeze)
        );
        assert_eq!(
            detect(&[("DESKTOP_SESSION", "/usr/share/xsessions/plasma")], &[]),
            Some(LookId::Breeze)
        );
        assert_eq!(
            detect(&[("DESKTOP_SESSION", "gnome")], &[]),
            Some(LookId::Adwaita)
        );
        assert_eq!(
            detect(&[("KDE_FULL_SESSION", "true")], &[]),
            Some(LookId::Breeze)
        );
        assert_eq!(
            detect(&[("GNOME_DESKTOP_SESSION_ID", "this-is-deprecated")], &[]),
            Some(LookId::Adwaita)
        );
        assert_eq!(
            detect(&[], &["systemd", "cosmic-comp"]),
            Some(LookId::Cosmic)
        );
        assert_eq!(detect(&[], &["plasmashell"]), Some(LookId::Breeze));
        assert_eq!(detect(&[], &["gala"]), Some(LookId::Adwaita));
        assert_eq!(detect(&[], &["gnome-shell"]), Some(LookId::Adwaita));
        assert_eq!(detect(&[], &["bash"]), None);
    }

    #[test]
    fn environment_beats_processes() {
        assert_eq!(
            detect(&[("XDG_CURRENT_DESKTOP", "GNOME")], &["plasmashell"]),
            Some(LookId::Adwaita)
        );
    }

    #[test]
    fn font_descriptions() {
        let font = |family: &str, size_pt: f32| {
            Some(UiFont {
                family: family.into(),
                size_pt,
            })
        };
        assert_eq!(
            parse_font_description("Adwaita Sans 11"),
            font("Adwaita Sans", 11.)
        );
        assert_eq!(
            parse_font_description("Noto Sans Bold Italic 10"),
            font("Noto Sans", 10.)
        );
        assert_eq!(
            parse_font_description("Cantarell 10.5"),
            font("Cantarell", 10.5)
        );
        assert_eq!(parse_font_description("Inter 16px"), font("Inter", 12.));
        assert_eq!(
            parse_font_description("Cantarell, Sans 11"),
            font("Cantarell", 11.)
        );
        assert_eq!(parse_font_description("Inter"), font("Inter", 11.));
        assert_eq!(parse_font_description(""), None);
        assert_eq!(parse_font_description("Bold 11"), None);
    }

    #[test]
    fn gsettings_listing() {
        let listing = "org.gnome.desktop.interface accent-color 'blue'\n\
                       org.gnome.desktop.interface font-name 'Cantarell 12'\n\
                       org.gnome.desktop.interface text-scaling-factor 1.25\n";
        assert_eq!(
            parse_gsettings(listing),
            Some(UiFont {
                family: "Cantarell".into(),
                size_pt: 15.
            })
        );
        assert_eq!(
            parse_gsettings("org.gnome.desktop.interface clock-format '24h'\n"),
            None
        );
    }

    #[test]
    fn settings_ini() {
        let ini = "[Settings]\ngtk-theme-name=Breeze\ngtk-font-name=Noto Sans,  10\n";
        assert_eq!(
            parse_settings_ini(ini),
            Some(UiFont {
                family: "Noto Sans".into(),
                size_pt: 10.
            })
        );
    }
}
