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
| `.size(ControlSize::Small)` | Draws a smaller button, for compact places such as a [bottom bar](bottom-bar.md). The default is `ControlSize::Regular`. GNOME has a single button size, so in the Adwaita look both sizes are the same. |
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

## Adwaita look options

GNOME has button styles and shapes that other platforms don't. They are
*look options* (see [Looks](looks.md#look-options)): the Adwaita look draws
them, other looks ignore them and draw a plain button. They need no `cfg`:

```rust
use gpui_vernacular::adwaita::{ButtonExt, ButtonShape, ButtonStyle};

Button::new("Edit").adwaita_style(ButtonStyle::Flat)
Button::new("Get Started").adwaita_shape(ButtonShape::Pill)
```

| Option | Values | libadwaita | Default |
|--------|--------|------------|---------|
| `.adwaita_style(…)` | `ButtonStyle::Raised` | the usual button | yes |
| | `ButtonStyle::Flat`: no fill until hovered, for buttons in toolbars and content | `.flat` | |
| | `ButtonStyle::Opaque`: a solid fill, for buttons over content of any color | `.opaque` | |
| | `ButtonStyle::OpaqueColors { background, text }`: a solid fill in your colors | `.opaque` with custom colors | |
| | `ButtonStyle::Osd`: white on dark translucent black, over images or video | `.osd` | |
| `.adwaita_shape(…)` | `ButtonShape::Rounded` | the usual button | yes |
| | `ButtonShape::Pill`: 44 px tall with round ends, for a page's main action | `.pill` | |
| | `ButtonShape::Circular`: a circle at least 34 px wide, for one character | `.circular` | |

Style and shape combine: `.adwaita_style(ButtonStyle::Osd).adwaita_shape(ButtonShape::Circular)`.

## Not yet available

The default (accent-colored) and destructive styles, keyboard focus,
activation with Space/Enter, the 200 ms fade between states that GNOME
buttons have, and looks other than macOS and Adwaita.
