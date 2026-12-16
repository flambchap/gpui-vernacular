# Button

`Button` is a push button with a text label, drawn in the active look.

```rust
use gpui_vernacular::Button;

div().child(
    Button::new("Advanced…").on_click(|_event, _window, _cx| {
        println!("clicked");
    }),
)
```

## Options

| Method               | What it does |
|----------------------|--------------|
| `.on_click(handler)` | Runs `handler` when the button is clicked. |
| `.disabled(true)`    | Dims the button and ignores clicks. |
| `.flat(true)`        | No fill or frame until the pointer is over it, for buttons in toolbars, bars and among content. Each look draws its own flat button: libadwaita's `.flat`, a flat `QPushButton` in Breeze, a borderless button on macOS. |
| `.size(ControlSize::Small)` | Draws a smaller button, for compact places such as a [bottom bar](bottom-bar.md). The default is `ControlSize::Regular`. GNOME and KDE have a single button size, so in the Adwaita and Breeze looks both sizes are the same. |
| `.id(id)`            | Sets the element id. |

## Ids

A button's id defaults to its label. Set `.id(…)` yourself when:

- two buttons in the same parent have the same label, or
- the label changes between renders (for example "Hide" / "Show"), so GPUI
  keeps treating it as the same button.

## How it looks

| Look | Notes |
|------|-------|
| macOS | No hover effect, as in AppKit. |
| Adwaita | Bold label, darker on hover. One size for every `ControlSize`. The label uses the user's GNOME font (see [Looks](looks.md#fonts)). |
| Breeze | A light frame that turns the accent color on hover, and an accent-tinted fill while pressed, as in Qt apps on KDE Plasma. One size for every `ControlSize`; at least 84 px wide. Colors and font come from the user's KDE settings (see [Looks](looks.md#colors)). |

## Adwaita look options

GNOME has button styles and shapes that other platforms don't. They are
*look options* (see [Looks](looks.md#look-options)): the Adwaita look draws
them, other looks ignore them and draw a plain button. They need no `cfg`:

```rust
use gpui_vernacular::adwaita::{ButtonExt, ButtonShape, ButtonStyle};

Button::new("Play").adwaita_style(ButtonStyle::Osd)
Button::new("Get Started").adwaita_shape(ButtonShape::Pill)
```

| Option | Values | libadwaita | Default |
|--------|--------|------------|---------|
| `.adwaita_style(…)` | `ButtonStyle::Raised` | the usual button | yes |
| | `ButtonStyle::Opaque`: a solid fill, for buttons over content of any color | `.opaque` | |
| | `ButtonStyle::OpaqueColors { background, text }`: a solid fill in your colors | `.opaque` with custom colors | |
| | `ButtonStyle::Osd`: white on dark translucent black, over images or video | `.osd` | |
| `.adwaita_shape(…)` | `ButtonShape::Rounded` | the usual button | yes |
| | `ButtonShape::Pill`: 44 px tall with round ends, for a page's main action | `.pill` | |
| | `ButtonShape::Circular`: a circle at least 34 px wide, for one character | `.circular` | |

Style and shape combine: `.adwaita_style(ButtonStyle::Osd).adwaita_shape(ButtonShape::Circular)`.

libadwaita's `.flat` is the shared `.flat(true)`. A style other than
`Raised` wins over it: `.flat(true).adwaita_style(ButtonStyle::Opaque)` is
opaque in the Adwaita look and flat in the others.

## Breeze look options

KDE has button properties that other platforms don't. The Breeze look draws
them, other looks ignore them:

```rust
use gpui_vernacular::breeze::ButtonExt;

Button::new("Update").breeze_neutral_highlight(true)
Button::new("Play").breeze_round(true)
```

| Option | What it does | Qt | Default |
|--------|--------------|----|---------|
| `.breeze_round(true)` | Fully rounded ends instead of 5 px corners | `_kde_round_button` property | `false` |
| `.breeze_neutral_highlight(true)` | An orange frame (the color scheme's neutral color) that draws attention to the button, for an action the user should notice | `_kde_highlight_neutral` property | `false` |

Both combine with each other and with `.flat(true)`. The Adwaita and Breeze
modules both have a `ButtonExt` trait; to use both, import them as
`use gpui_vernacular::{adwaita::ButtonExt as _, breeze::ButtonExt as _};`.

## Not yet available

The default (accent-colored) and destructive styles, keyboard focus,
activation with Space/Enter, the fade between states that GNOME and KDE
buttons have, and the COSMIC and Windows 11 looks. The macOS flat button is
an estimate until it is checked against macOS 26.
