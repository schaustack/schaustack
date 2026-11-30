# terminal-decorate

Chainable ANSI styling for terminal text in JavaScript and TypeScript.
Add color, emphasis, and background to any string with immutable method chains.
The package ships ESM, CommonJS, and type declarations.

## Basic Usage

```js
import { decorate } from "terminal-decorate"

console.log(decorate("ready").green.bold.toString())
console.log(`${decorate("warning").bgYellow.black}`)
```

Call `decorate(text)` to start a chain.
Coerce the result to a string with `.toString()`, a template literal, or `String()`.
The exported `Decorate` class supports the same chain when constructed directly.

## Rendering Behavior

Styles are applied with ANSI SGR sequences when the handle is converted to a string.
Each handle is immutable, so a base value can be reused for separate chains.
The handle stores styles until rendering, so coercion is the only step that writes escape codes.

Inner text can reset a style that the handle already opened.
When that happens, the handle re-applies the opening sequence before the remaining text.
This keeps nested spans consistent without leaking the outer style.

## Style Reference

Effects apply text attributes rather than colors.
The available effects are `bold`, `dim`, `italic`, `underline`, `blink`, `reverse`,
`hidden`, and `strikethrough`.
Each effect can be chained with colors and with other effects.

Foreground colors are `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`.
Bright variants use a `hi` prefix, such as `hiRed` and `hiYellow`.
The prefix works with every basic color name.

Background colors use a `bg` prefix, such as `bgBlue` and `bgHiCyan`.
The prefix applies to the same color names as the foreground set.
Combine a background with a foreground color when contrast matters.

Custom colors are available in three forms.
Each form accepts the same chaining behavior as the named colors.
Choose the form that matches the data you already have.

1. Indexed: `colorCode(code)` and `bgColorCode(code)`.
2. Packed RGB: `color(0xRRGGBB)` and `bgColor(0xRRGGBB)`.
3. Component RGB: `colorRgb(r, g, b)` and `bgColorRgb(r, g, b)`.

Every color input is validated before the style is added.
An out-of-range value throws `RangeError` at the call that receives it.
Indexed colors accept 0 to 255, and RGB colors accept 0 to 0xffffff.

## Building and Testing

Run `pnpm build` and `pnpm test` inside this package.
Builds emit ESM, CommonJS, and declarations into `out`.
Tests run against the source directly, but the test config loads the shared
`@schaustack/vitest` package, so generate shared output once before a package-local run.
`pnpm test` from the repository root builds shared packages before it runs Vitest.
