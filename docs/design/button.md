# Button: design

User guide: [../guide/button.md](../guide/button.md).
Code: `crates/widgets/src/button.rs`, drawing in `looks/<look>.rs`.

## Decisions

- **Stateless builder** (`RenderOnce`). Pressed state comes from GPUI's
  `.active()` style; there is no other state yet.
- **The id defaults to the label**, so most buttons need no id. Apps set one
  when labels repeat or change.
- **Sizes are a `ControlSize`** (`Regular`, `Small`), named after AppKit's
  `NSControl.ControlSize`. Each look maps them to its own dimensions. Only
  the two sizes in use exist; AppKit's mini and large can be added when
  needed.

## macOS 26 look

Measured on macOS 26.7 from `NSButton`, bezel style `.push`, with
`sizeToFit()` and `NSFont.systemFontSize(for:)`.

| Property | Regular | Small |
|----------|---------|-------|
| Height | 24 pt | 20 pt |
| Font | `.SystemUIFont` 13 pt | `.SystemUIFont` 11 pt |
| Horizontal padding | 13 pt | 10 pt (button width minus text width, halved) |
| Corner radius | about 6 pt | about 5 pt (estimated, scaled from regular) |

Colors, the same for both sizes:

- Fill: black at 7.8 % opacity (light) or white at 7.8 % (dark).
  Pressed: 16.9 %. Disabled: 3.9 %.
- Label: `controlTextColor` (85 % opacity); disabled 25 % opacity.
- No hover effect, as in AppKit.

## Planned

The default (accent-colored) style, the keyboard focus ring, and activation
with Space/Enter.
