// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

//! One module per look. Each is compiled only when `build.rs` enables its
//! `look_<name>` cfg.

#[cfg(look_adwaita)]
pub(crate) mod adwaita;
#[cfg(look_macos)]
pub(crate) mod macos;

use gpui::{AnyElement, Div, Pixels, div, prelude::*};

/// Adds a bottom bar's three regions to `bar`, a flex row. The start and end
/// regions share the space left by the center one equally (`flex_1` with a
/// zero basis), so the center stays centered whatever their contents.
pub(crate) fn bar_regions(
    bar: Div,
    start: Vec<AnyElement>,
    center: Vec<AnyElement>,
    end: Vec<AnyElement>,
    gap: Pixels,
) -> Div {
    let side = |items: Vec<AnyElement>| -> Div {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(gap)
            .flex_1()
            .flex_basis(Pixels::ZERO)
            .min_w_0()
            .overflow_hidden()
            .children(items)
    };
    bar.child(side(start).justify_start())
        .child(
            div()
                .flex()
                .flex_row()
                .flex_none()
                .items_center()
                .gap(gap)
                .children(center),
        )
        .child(side(end).justify_end())
}
