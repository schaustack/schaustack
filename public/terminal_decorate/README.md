# terminal_decorate

Chainable ANSI styling for terminal text in Rust.
Add color, emphasis, and background to any `Display` value with method chaining.
No styling framework or extra dependency is required.

## Basic Usage

Import the `Decorate` trait and call its methods on a string.
The trait covers `&str`, `String`, and `&String` with the same methods.
The example below uses effects, RGB color, and a background color.

```rust
use terminal_decorate::Decorate;

println!("{}", "ready".green().bold());
println!("{}", "warning".color_rgb(255, 170, 0).underline());
println!("{}", "note".bg_blue().white());
```

The trait is implemented for `&str`, `String`, and `&String`.
Each call returns a `Decorated<T>` that implements `Display`.
Because `Decorated<T>` also implements `Decorate`, calls chain in any order.

## Rendering Behavior

A `Decorated` value wraps its text in ANSI SGR sequences when displayed.
The closing sequence resets only the style that was opened.
Nested spans therefore do not clear unrelated attributes.

Embedded content can reset a style that the wrapper already opened.
When that happens, the wrapper writes the opening sequence again before the remaining text.
Owned, borrowed, and fragmented `Display` output are all scanned the same way.

## Style Reference

Effects apply text attributes rather than colors.
The available effects are `bold`, `dim`, `italic`, `underline`, `blink`, `reverse`,
`hidden`, and `strikethrough`.
Each effect can be chained with colors and with other effects.

Basic colors are `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, and `white`.
Bright variants add a `hi_` prefix, as in `hi_red`.
The prefix works with every basic color name.

Background colors use the `bg_` prefix, with bright variants such as `bg_hi_blue`.
The prefix applies to the same color names as the foreground set.
Combine a background with a foreground color when contrast matters.

Custom colors are available in three forms.
Each form accepts the same chaining behavior as the named colors.
Choose the form that matches the data you already have.

1. Indexed: `color_code(u8)` and `bg_color_code(u8)`.
2. Packed RGB: `color(0xRRGGBB)` and `bg_color(0xRRGGBB)`.
3. Component RGB: `color_rgb(r, g, b)` and `bg_color_rgb(r, g, b)`.

## Building and Testing

Run `cargo test -p terminal_decorate` from the workspace root.
Version and edition come from `[workspace.package]`.
The crate builds with the workspace resolver and edition settings.
