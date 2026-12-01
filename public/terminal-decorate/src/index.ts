import { applyStyle, bg, byte, fg, rgbValue, type Style } from "./ansi.ts"

/**
 * ANSI styling for terminal text, built by chaining style properties.
 *
 * Each getter or method returns a new handle instead of mutating the current
 * one, so a base value can be reused for separate chains. Rendering happens
 * when the handle is coerced to a string through `toString()`, a template
 * literal, or `String()`.
 *
 * Wrapped text can reset a style that the handle already opened.
 * The handle then adds the opening sequence again after the reset.
 * Nested output therefore keeps its outer style without leaking it elsewhere.
 * The handle itself stays immutable, so replaying never changes the style list.
 */
export class Decorate {
  #text: string
  #styles: readonly Style[]

  constructor(text: string) {
    this.#text = text
    this.#styles = []
  }

  #add(style: Style): Decorate {
    const next = new Decorate(this.#text)
    next.#styles = [...this.#styles, style]
    return next
  }

  get bold(): Decorate {
    return this.#add({ open: "1", close: 22 })
  }

  get dim(): Decorate {
    return this.#add({ open: "2", close: 22 })
  }

  get italic(): Decorate {
    return this.#add({ open: "3", close: 23 })
  }

  get underline(): Decorate {
    return this.#add({ open: "4", close: 24 })
  }

  get blink(): Decorate {
    return this.#add({ open: "5", close: 25 })
  }

  get reverse(): Decorate {
    return this.#add({ open: "7", close: 27 })
  }

  get hidden(): Decorate {
    return this.#add({ open: "8", close: 28 })
  }

  get strikethrough(): Decorate {
    return this.#add({ open: "9", close: 29 })
  }

  get black(): Decorate {
    return this.#add(fg("30"))
  }

  get red(): Decorate {
    return this.#add(fg("31"))
  }

  get green(): Decorate {
    return this.#add(fg("32"))
  }

  get yellow(): Decorate {
    return this.#add(fg("33"))
  }

  get blue(): Decorate {
    return this.#add(fg("34"))
  }

  get magenta(): Decorate {
    return this.#add(fg("35"))
  }

  get cyan(): Decorate {
    return this.#add(fg("36"))
  }

  get white(): Decorate {
    return this.#add(fg("37"))
  }

  get hiBlack(): Decorate {
    return this.#add(fg("90"))
  }

  get hiRed(): Decorate {
    return this.#add(fg("91"))
  }

  get hiGreen(): Decorate {
    return this.#add(fg("92"))
  }

  get hiYellow(): Decorate {
    return this.#add(fg("93"))
  }

  get hiBlue(): Decorate {
    return this.#add(fg("94"))
  }

  get hiMagenta(): Decorate {
    return this.#add(fg("95"))
  }

  get hiCyan(): Decorate {
    return this.#add(fg("96"))
  }

  get hiWhite(): Decorate {
    return this.#add(fg("97"))
  }

  get bgBlack(): Decorate {
    return this.#add(bg("40"))
  }

  get bgRed(): Decorate {
    return this.#add(bg("41"))
  }

  get bgGreen(): Decorate {
    return this.#add(bg("42"))
  }

  get bgYellow(): Decorate {
    return this.#add(bg("43"))
  }

  get bgBlue(): Decorate {
    return this.#add(bg("44"))
  }

  get bgMagenta(): Decorate {
    return this.#add(bg("45"))
  }

  get bgCyan(): Decorate {
    return this.#add(bg("46"))
  }

  get bgWhite(): Decorate {
    return this.#add(bg("47"))
  }

  get bgHiBlack(): Decorate {
    return this.#add(bg("100"))
  }

  get bgHiRed(): Decorate {
    return this.#add(bg("101"))
  }

  get bgHiGreen(): Decorate {
    return this.#add(bg("102"))
  }

  get bgHiYellow(): Decorate {
    return this.#add(bg("103"))
  }

  get bgHiBlue(): Decorate {
    return this.#add(bg("104"))
  }

  get bgHiMagenta(): Decorate {
    return this.#add(bg("105"))
  }

  get bgHiCyan(): Decorate {
    return this.#add(bg("106"))
  }

  get bgHiWhite(): Decorate {
    return this.#add(bg("107"))
  }

  colorCode(code: number): Decorate {
    return this.#add(fg(`38;5;${byte(code, "code")}`))
  }

  color(rgb: number): Decorate {
    const value = rgbValue(rgb)
    return this.colorRgb((value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff)
  }

  colorRgb(red: number, green: number, blue: number): Decorate {
    byte(red, "red")
    byte(green, "green")
    byte(blue, "blue")
    return this.#add(fg(`38;2;${red};${green};${blue}`))
  }

  bgColorCode(code: number): Decorate {
    return this.#add(bg(`48;5;${byte(code, "code")}`))
  }

  bgColor(rgb: number): Decorate {
    const value = rgbValue(rgb)
    return this.bgColorRgb((value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff)
  }

  bgColorRgb(red: number, green: number, blue: number): Decorate {
    byte(red, "red")
    byte(green, "green")
    byte(blue, "blue")
    return this.#add(bg(`48;2;${red};${green};${blue}`))
  }

  toString(): string {
    let rendered = this.#text

    for (const style of this.#styles) rendered = applyStyle(rendered, style)

    return rendered
  }

  [Symbol.toPrimitive](): string {
    return this.toString()
  }
}

/**
 * Starts a style chain for a string without constructing `Decorate` directly.
 *
 * Styles apply in the order they were added, with later styles nested inside
 * earlier ones. Coercing the returned handle to a string applies the chain
 * from the inside out. The factory only wraps the text, so it does not inspect
 * or validate the string before styles are added.
 *
 * Invalid color arguments throw `RangeError` when the color method is called.
 * Text itself is not validated or escaped, so callers should pass content that
 * is already safe for the terminal. The factory exists to avoid repeating
 * `new Decorate(...)` at each call site.
 *
 * @param {string} text Text to style.
 * @returns {Decorate} Handle that renders when coerced to a string.
 */
export function decorate(text: string): Decorate {
  return new Decorate(text)
}
