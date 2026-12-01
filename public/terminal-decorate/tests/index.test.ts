import assert from "node:assert/strict"
import { test } from "vitest"
import { Decorate, decorate } from "@/index.ts"

test("foreground styles", () => {
  assert.equal(decorate("x").red.toString(), "\u001B[31mx\u001B[39m")
  assert.equal(decorate("x").hiYellow.toString(), "\u001B[93mx\u001B[39m")
})

test("background styles", () => {
  assert.equal(decorate("x").bgBlue.toString(), "\u001B[44mx\u001B[49m")
  assert.equal(decorate("x").bgHiCyan.toString(), "\u001B[106mx\u001B[49m")
})

test("effect styles", () => {
  assert.equal(decorate("x").bold.toString(), "\u001B[1mx\u001B[22m")
  assert.equal(decorate("x").dim.toString(), "\u001B[2mx\u001B[22m")
  assert.equal(decorate("x").underline.toString(), "\u001B[4mx\u001B[24m")
  assert.equal(decorate("x").strikethrough.toString(), "\u001B[9mx\u001B[29m")
})

test("indexed and rgb colors", () => {
  assert.equal(decorate("x").colorCode(196).toString(), "\u001B[38;5;196mx\u001B[39m")
  assert.equal(decorate("x").color(0x123abc).toString(), "\u001B[38;2;18;58;188mx\u001B[39m")
  assert.equal(decorate("x").colorRgb(18, 58, 188).toString(), "\u001B[38;2;18;58;188mx\u001B[39m")
})

test("background colors", () => {
  assert.equal(decorate("x").bgColorCode(22).toString(), "\u001B[48;5;22mx\u001B[49m")
  assert.equal(decorate("x").bgColor(0x123abc).toString(), "\u001B[48;2;18;58;188mx\u001B[49m")
  assert.equal(
    decorate("x").bgColorRgb(18, 58, 188).toString(),
    "\u001B[48;2;18;58;188mx\u001B[49m",
  )
})

test("chained styles nest", () => {
  assert.equal(decorate("x").red.dim.toString(), "\u001B[2m\u001B[31mx\u001B[39m\u001B[22m")
})

/**
 * A shared reset reapplies the outer style.
 *
 * Bold and dim both reset with `22`, so dim's closing reset also ends bold.
 * The wrapper must reopen bold to keep nested output correct.
 */
test("reapplies shared reset", () => {
  assert.equal(
    decorate("x").bold.dim.toString(),
    "\u001B[2m\u001B[1mx\u001B[22m\u001B[2m\u001B[22m",
  )
  assert.equal(
    decorate("x").blue.red.toString(),
    "\u001B[31m\u001B[34mx\u001B[39m\u001B[31m\u001B[39m",
  )
})

test("keeps distinct reset", () => {
  assert.equal(decorate("x").red.dim.toString(), "\u001B[2m\u001B[31mx\u001B[39m\u001B[22m")
})

/**
 * Resets inside the wrapped content restore the outer style.
 *
 * The literal `\u001B[0m` ends the current red run, so the wrapper must emit
 * red again for the remaining text before applying its own reset.
 */
test("reapplies after content reset", () => {
  assert.equal(decorate("a\u001B[0mb").red.toString(), "\u001B[31ma\u001B[0m\u001B[31mb\u001B[39m")
})

/**
 * Extended color sequences are not mistaken for a reset.
 *
 * `38;5;22` selects a 256-color foreground, and its digits must not be read
 * as a reset that reopens the outer style.
 */
test("ignores extended color reset", () => {
  assert.equal(
    decorate("\u001B[38;5;22mX\u001B[39m").bold.toString(),
    "\u001B[1m\u001B[38;5;22mX\u001B[39m\u001B[22m",
  )
})

test("styles are immutable", () => {
  const base = decorate("x")
  assert.equal(base.red.toString(), "\u001B[31mx\u001B[39m")
  assert.equal(base.toString(), "x")
})

test("coerces to a string", () => {
  assert.equal(`${decorate("x").green}`, "\u001B[32mx\u001B[39m")
  assert.equal(String(decorate("x").dim), "\u001B[2mx\u001B[22m")
})

test("constructs directly", () => {
  assert.equal(new Decorate("x").cyan.toString(), "\u001B[36mx\u001B[39m")
})

test("rejects invalid color values", () => {
  assert.throws(() => decorate("x").colorCode(256), RangeError)
  assert.throws(() => decorate("x").color(-1), RangeError)
  assert.throws(() => decorate("x").colorRgb(0, 0, 256), RangeError)
  assert.throws(() => decorate("x").bgColorCode(1.5), RangeError)
  assert.throws(() => decorate("x").bgColor(0x1000000), RangeError)
  assert.throws(() => decorate("x").bgColorRgb(0, -1, 0), RangeError)
})
