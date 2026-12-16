// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! Decides which looks are compiled in. See docs/vision.md, "Which looks are
//! compiled in".
//!
//! For every look that is implemented *and* allowed for this build, this sets
//! a `look_<name>` cfg. The library gates each look's code on that cfg.

use std::env;

#[allow(dead_code)]
#[path = "src/look_id.rs"]
mod look_id;

use look_id::LookId;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/look_id.rs");
    for id in LookId::ALL {
        println!("cargo::rustc-check-cfg=cfg(look_{})", id.name());
    }
    println!("cargo::rustc-check-cfg=cfg(no_native_look)");

    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let unix = env::var("CARGO_CFG_TARGET_FAMILY")
        .unwrap_or_default()
        .split(',')
        .any(|family| family == "unix");
    // The looks this platform can use. The first is its own look, which every
    // build for it needs: there is no fallback on macOS or Windows, and on
    // Linux and other Unix systems Adwaita is the fallback.
    let native: &[LookId] = match os.as_str() {
        "macos" => &[LookId::MacOs],
        "windows" => &[LookId::Windows11],
        _ if unix => &[
            LookId::Adwaita,
            LookId::Breeze,
            LookId::Cosmic,
            LookId::Elementary,
        ],
        _ => &[],
    };

    let debug = env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_some();
    let all_looks = env::var_os("CARGO_FEATURE_ALL_LOOKS").is_some();

    for id in LookId::ALL {
        if id.is_implemented() && (debug || all_looks || native.contains(&id)) {
            println!("cargo::rustc-cfg=look_{}", id.name());
        }
    }

    if !native.first().is_some_and(|id| id.is_implemented()) {
        println!("cargo::rustc-cfg=no_native_look");
    }
}
