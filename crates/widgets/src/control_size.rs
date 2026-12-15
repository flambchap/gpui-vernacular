// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception

/// How big a control is drawn. Each look maps a size to its own dimensions:
/// on macOS these are AppKit's `NSControl.ControlSize` values.
///
/// ```ignore
/// Button::new("Hide").size(ControlSize::Small)
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ControlSize {
    /// The size for most controls in a window or dialog.
    #[default]
    Regular,
    /// For compact places such as a [`BottomBar`](crate::BottomBar) or an
    /// inspector panel.
    Small,
}
