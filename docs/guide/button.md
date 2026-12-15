# Button

`Button` is a push button with a text label, drawn in the active look.

```rust
use gpui_widgets::Button;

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
| `.size(ControlSize::Small)` | Draws a smaller button, for compact places such as a [bottom bar](bottom-bar.md). The default is `ControlSize::Regular`. |
| `.id(id)`            | Sets the element id. |

## Ids

A button's id defaults to its label. Set `.id(…)` yourself when:

- two buttons in the same parent have the same label, or
- the label changes between renders (for example "Hide" / "Show"), so GPUI
  keeps treating it as the same button.

## Not yet available

The default (accent-colored) style, keyboard focus, activation with
Space/Enter, and looks other than macOS.
