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
  needed. A look whose platform has a single size (Adwaita) draws every
  size the same rather than inventing a smaller button.
- **Hover is per look.** `ButtonColors::fill_hover` is the fill under the
  pointer; macOS sets it to the normal fill (no hover effect), Adwaita to a
  darker one.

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

Behavior: pressing shows the pressed fill. Dragging the pointer off the
button while the mouse button is down removes it, and dragging back shows it
again, as in AppKit. The click happens only if the mouse button is released
over the button, and only for the left mouse button.

### What macOS has beyond the shared API

From the macOS 26 SDK (`NSButton.h`, `NSButtonCell.h`, `NSCell.h`). None
is implemented yet. "Shared API" marks extras that other platforms have
too, so they belong in the shared API rather than in a look option.

| Feature | AppKit | Becomes |
|---------|--------|---------|
| Default button (accent fill, Return) | `keyEquivalent = "\r"` | Shared API: libadwaita, Breeze and Windows all have one |
| Cancel button (Escape) | `keyEquivalent = "\u{1b}"` | Shared API |
| Destructive action (red label) | `hasDestructiveAction` | Shared API: libadwaita has `.destructive-action` |
| Mini, large and extra large sizes | `NSControlSize.mini`, `.large`, `.extraLarge` (26) | Shared API: more `ControlSize` variants, which other looks map to their own sizes |
| Bezel styles: toolbar, accessory bar, small square, circular, help, disclosure, push disclosure, badge, flexible push | `NSBezelStyle` | macOS look option, for example `macos::ButtonExt::macos_bezel(…)`. Help and disclosure buttons may be widgets of their own instead. |
| Glass bezel | `NSBezelStyle.glass` (26) | macOS look option |
| Border shape: capsule, rounded rectangle, circle | `borderShape` (26) | macOS look option. Capsule and circle are close to libadwaita's `.pill` and `.circular`; if both looks get them, move them to the shared API. |
| Tint prominence: none, primary, secondary | `tintProminence` (26) | macOS look option |
| Custom bezel color | `bezelColor` | macOS look option |

## Adwaita look

From libadwaita 1.10 (GTK 4.24): its stylesheet, and a real `GtkButton`
rendered in the light and dark styles (pixels sampled at 1x, 96 dpi).

| Property | Value | Source |
|----------|-------|--------|
| Height | 34 px, every `ControlSize` | `min-height: 24px` + `padding: 5px`; measured. libadwaita has no smaller button, not even in header bars or action bars. |
| Horizontal padding | 17 px | `button.text-button`; measured |
| Corner radius | 9 px | CSS |
| Border | none | CSS (high contrast adds one; not done yet) |
| Font | The user's UI font, by default Adwaita Sans 11 pt (14.667 px); bold | `gsettings` `font-name` (see [fonts.md](fonts.md)); `button { font-weight: bold }` |
| Label | `--window-fg-color`: `rgb(0 0 6 / 80%)` (light), white (dark) | CSS; measured |

Fills are `color-mix(currentColor N%, transparent)`, so they are the label
color at N %:

| State | N | Light, on #fafafb | Dark, on #222226 |
|-------|---|-------------------|------------------|
| Normal | 10 % | #e6e6e7 | #38383b |
| Hover | 15 % | #dddddd | #434346 |
| Pressed | 30 % | #bebec0 | #646467 |
| Disabled | whole button at `--disabled-opacity` 50 % | fill #f0f0f1 | fill #2d2d31 |

We draw the disabled state with GPUI's `opacity` on the whole button, as
libadwaita's `filter: opacity()` does, so it works for every style.
libadwaita animates hover over 200 ms
(`cubic-bezier(0.25, 0.46, 0.45, 0.94)`); we switch instantly for now.

Not done yet: `.suggested-action` (accent fill) and `.destructive-action`,
which belong in the shared API (see the macOS table), the focus ring (2 px,
inset 2 px, accent at 50 %), high contrast.

### What GNOME has beyond the shared API

From libadwaita 1.10's stylesheet (extracted from `libadwaita-1.so`).

| Feature | libadwaita | Becomes |
|---------|------------|---------|
| Flat button | `.flat` | Look option: `adwaita::ButtonExt::adwaita_style(ButtonStyle::Flat)` |
| Opaque button | `.opaque` | Look option: `ButtonStyle::Opaque` |
| Opaque button in custom colors | `.opaque` plus app CSS | Look option: `ButtonStyle::OpaqueColors { background, text }` |
| On-screen-display button | `.osd` | Look option: `ButtonStyle::Osd` |
| Pill button | `.pill` | Look option: `adwaita_shape(ButtonShape::Pill)` |
| Circular button | `.circular` | Look option: `ButtonShape::Circular`. Close to macOS 26's circle border shape; if both looks get it, move it to the shared API. |
| Suggested and destructive actions | `.suggested-action`, `.destructive-action` | Shared API, not done yet |
| Toggle buttons | `GtkToggleButton`, `:checked` | A widget of its own, not done yet |

Style and shape are two options because libadwaita combines them
(`.osd.circular` is the usual video player button).

| Style | Fill | Hover | Pressed | Label | Source |
|-------|------|-------|---------|-------|--------|
| Flat | none | label color 7 % | 16 % | as raised | `button.flat` |
| Opaque | `color-mix(window-bg 85 %, window-fg)`: rgba(219 219 221 / 97 %) light, #434347 dark | fill under label color 10 % | fill under `rgb(0 0 6 / 20%)` | `--window-fg-color` | `button.opaque` |
| Opaque, custom | the app's | fill under the app's label color 10 % | fill under `rgb(0 0 6 / 20%)` | the app's | as above |
| OSD | `rgb(0 0 0 / 65%)` | black and 15 % white, at 65 % | 25 % white, at 65 % | white 90 %, white when hovered or pressed | `button.osd` |

| Shape | Height | Horizontal padding | Corners | Source |
|-------|--------|--------------------|---------|--------|
| Rounded | 34 px | 17 px | 9 px | `button`, `button.text-button` |
| Pill | 44 px (`min-height: 24px` + 10 px padding) | 32 px | fully round | `button.pill` |
| Circular | 34 px, at least 34 px wide | 0 | fully round | `button.circular`, which comes after `.text-button` in the stylesheet and so wins |

`.osd` also sets a 32 px minimum size, which a text button already exceeds.

## Planned

The default (accent-colored) style, the keyboard focus ring, and activation
with Space/Enter.
