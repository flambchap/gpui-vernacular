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
  darker one. Breeze changes the frame, not the fill, so its `fill_hover` is
  the normal fill too.
- **Flat is shared API** (`Button::flat`). libadwaita (`.flat`), Breeze
  (`QPushButton::setFlat`), AppKit (`isBordered = false`) and Windows 11
  (subtle buttons) all have one, so it isn't a look option. It started as
  Adwaita's `ButtonStyle::Flat`, which went away when Breeze arrived. A look
  option that sets a fill of its own wins over it: in the Adwaita look,
  `.flat(true)` applies only while the style is `Raised`, so an `Opaque` or
  `Osd` button stays what the app asked for there.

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
| Borderless button | `isBordered = false` | Shared API: `Button::flat`. Drawn with no fill, and the regular pressed fill while pressed. **Estimated**, not measured: to verify on macOS 26. |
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
| Flat button | `.flat` | Shared API: `Button::flat` (Breeze, macOS and Windows have one too) |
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
| Flat (shared `.flat`, with `Raised`) | none | label color 7 % | 16 % | as raised | `button.flat` |
| Opaque | `color-mix(window-bg 85 %, window-fg)`: rgba(219 219 221 / 97 %) light, #434347 dark | fill under label color 10 % | fill under `rgb(0 0 6 / 20%)` | `--window-fg-color` | `button.opaque` |
| Opaque, custom | the app's | fill under the app's label color 10 % | fill under `rgb(0 0 6 / 20%)` | the app's | as above |
| OSD | `rgb(0 0 0 / 65%)` | black and 15 % white, at 65 % | 25 % white, at 65 % | white 90 %, white when hovered or pressed | `button.osd` |

| Shape | Height | Horizontal padding | Corners | Source |
|-------|--------|--------------------|---------|--------|
| Rounded | 34 px | 17 px | 9 px | `button`, `button.text-button` |
| Pill | 44 px (`min-height: 24px` + 10 px padding) | 32 px | fully round | `button.pill` |
| Circular | 34 px, at least 34 px wide | 0 | fully round | `button.circular`, which comes after `.text-button` in the stylesheet and so wins |

`.osd` also sets a 32 px minimum size, which a text button already exceeds.

## Breeze look

From Breeze 6.8.4 (`kstyle/breezemetrics.h`, `Helper::renderButtonFrame`,
`Style::pushButtonSizeFromContents`, `drawPushButtonLabelControl`) and real
`QPushButton`s drawn by `breeze6.so` with Qt 6.11 and the stock Breeze
Light and Breeze Dark schemes, at scale 1, pixels sampled; then compared
with a live Qt window on Plasma 6.8 (Wayland, scale 1.6).

| Property | Value | Source |
|----------|-------|--------|
| Height | 34 px with Noto Sans 10 pt: the font's line height (18 px) + 2 × 6 px margin + 2 × 2 px frame. It follows the font, as Qt does: we read the font's ascent and descent once in `prepare` and round each, like `QFontMetrics::height()`. Every `ControlSize`: Breeze has one push button size; its smaller buttons are tool buttons, another widget. | `Button_MarginWidth`, `Frame_FrameWidth`; measured |
| Width | text + 16 px, at least 84 px | `Button_MinWidth` 80 + frame; measured 84 px for "OK", 88 px for "Advanced…" |
| Frame | drawn 1 px inside the button (`shadowedRect`): a 1 px outline around the fill, corners 5 px | `PenWidth::Frame`, `Frame_FrameRadius`; measured |
| Shadow | 1 px below the frame, black at 12.5 %, only while enabled, not pressed and not flat (`renderRoundedRectShadow`) | measured #d1d2d3 on #eff0f1 |
| Font | The user's KDE font, by default Noto Sans 10 pt (13.33 px), regular weight | `kdeglobals` `[General] font` (see [fonts.md](fonts.md)) |
| Label | `ButtonText`; a flat button's is `WindowText` | `drawPushButtonLabelControl` |

Colors are computed from the palette, as Breeze does, so they follow the
user's color scheme (see [platform-palette.md](platform-palette.md)).
`frame contrast` is `[KDE] frameContrast`, 0.2 by default. Values below
are for Breeze Light and Breeze Dark.

| State | Fill | Outline | Light | Dark |
|-------|------|---------|-------|------|
| Normal | `Button` | `mix(Button, ButtonText, frame contrast)` | #fcfcfc, #d1d1d2 | #292c30, #535659 |
| Hover | as normal | `Highlight` (the accent) | outline #3daee9 | outline #3daee9 |
| Pressed | `mix(Button, Highlight, 0.3)` | `Highlight` | #c3e5f6 | #2f5368 |
| Disabled | the disabled palette's `Button` | its `mix(Button, ButtonText, …)` | #f0f0f0, #e2e2e2, label #a8a9aa | #272a2e, #35383b, label #6d6f72 |
| Flat | none | none | | |
| Flat, hover | none | `Highlight` | | |
| Flat, pressed | `Highlight` at 30 % | `Highlight` | #b9dcee on the window | #284c61 on the window |

Disabled colors aren't faded with opacity: KDE computes a disabled palette
from the scheme's `[ColorEffects:Disabled]`, which we port (see
[platform-palette.md](platform-palette.md)).

Behavior: as in Qt, a button shows pressed only while the pointer is over
it; dragging off releases it, dragging back presses it again, and the click
happens on release over the button. Implemented like the macOS look's,
with the shared `looks::set_pressed`. Breeze fades the hover outline and
pressed fill (`AnimationHover`, `AnimationFocus`, Plasma's default
duration); we switch instantly for now, as in the Adwaita look.

Not done yet: the keyboard focus frame (`visualFocus`: the outline in
`Highlight`, as when hovered), the default button, which is shared API
(the macOS table above): fill `mix(Button, Highlight, 0.2)`, #d6ecf8 in
Breeze Light, outline halfway between the accent and the normal outline,
#87c0dd. Checkable buttons (`checked`), menu buttons (an arrow), icons.

### What KDE has beyond the shared API

From Breeze 6.8.4's `breezestyle.cpp`, `breezehelper.cpp` and
`breezepropertynames.cpp`.

| Feature | Breeze | Becomes |
|---------|--------|---------|
| Flat button | `QPushButton::setFlat`, `QStyleOptionButton::Flat` | Shared API: `Button::flat` |
| Round button | `_kde_round_button` property: radius half the larger side | Look option: `breeze::ButtonExt::breeze_round`. Close to libadwaita's `.pill` and `.circular` and macOS 26's capsule; if they all get one, move it to the shared API. |
| Neutral highlight | `_kde_highlight_neutral` property: outline in the view's `ForegroundNeutral` (#f67400), replaced by the accent while hovered or pressed | Look option: `breeze::ButtonExt::breeze_neutral_highlight` |
| Default button | `QStyleOptionButton::DefaultButton` | Shared API, not done yet |
| Checkable (toggle) button | `QPushButton::setCheckable`: fill `mix(Button, ButtonText, 0.125)` | A widget of its own, not done yet (as GNOME's toggle buttons) |
| Menu button | `QPushButton::setMenu`: 20 px arrow area | Not done; needs menus |

`roundButton` and the neutral highlight combine with each other and with
flat, as in Breeze, so they are two options rather than one enum.

Breeze 6.8 also ships a new style engine, Union (`plasma-union`), which
draws both Qt Widgets and Qt Quick. It is installed but not the default:
every Plasma 6.8 look-and-feel package sets `widgetStyle=Breeze`. If Union
becomes the default, measure it again.

## Planned

The default (accent-colored) style, the keyboard focus ring, and activation
with Space/Enter, in every look; animated state changes in Adwaita and
Breeze.
