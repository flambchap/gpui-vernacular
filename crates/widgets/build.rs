// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Decides which looks are compiled in. See docs/vision.md, "Which looks are
//! compiled in".
//!
//! For every look that is implemented *and* allowed for this build, this sets
//! a `look_<name>` cfg. The library gates each look's code on that cfg.

use std::env;

/// Every look the library knows about.
const ALL_LOOKS: &[&str] = &["macos", "windows11", "adwaita", "breeze", "cosmic"];

/// Looks that have an implementation so far. Add a name here when its module
/// under `src/looks/` lands.
const IMPLEMENTED: &[&str] = &["macos"];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    for look in ALL_LOOKS {
        println!("cargo::rustc-check-cfg=cfg(look_{look})");
    }

    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let unix = env::var("CARGO_CFG_TARGET_FAMILY")
        .unwrap_or_default()
        .split(',')
        .any(|family| family == "unix");
    let native: &[&str] = match os.as_str() {
        "macos" => &["macos"],
        "windows" => &["windows11"],
        _ if unix => &["adwaita", "breeze", "cosmic"],
        _ => &[],
    };

    let debug = env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_some();
    let all_looks = env::var_os("CARGO_FEATURE_ALL_LOOKS").is_some();

    for look in IMPLEMENTED {
        if debug || all_looks || native.contains(look) {
            println!("cargo::rustc-cfg=look_{look}");
        }
    }
}
