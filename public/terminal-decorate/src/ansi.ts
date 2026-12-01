export type Style = {
  readonly open: string
  readonly close: number
}

const byteMax = 0xff
const rgbMax = 0xff_ff_ff

export function fg(open: string): Style {
  return { open, close: 39 }
}

export function bg(open: string): Style {
  return { open, close: 49 }
}

function parseCode(part: string | undefined): number | undefined {
  if (part === undefined || !/^\d+$/u.test(part)) return undefined
  const code = Number(part)
  return code <= 0xffff ? code : undefined
}

/**
 * Reports whether an SGR parameter string cancels the given closing code.
 *
 * A reset is any empty parameter list, code `0`, or the exact closing code.
 * Plain parameters are compared directly against those cases.
 * Malformed parameters are ignored rather than treated as resets.
 * Parameters containing a colon configure a sub-style and are skipped too.
 *
 * Extended color parameters are skipped together with their trailing values.
 * Those values would otherwise look like ordinary SGR codes.
 * The parameter after `38`, `48`, or `58` decides the skip length.
 * A form of `2` uses four values, `5` uses two, and anything else scans normally.
 *
 * @param {string} params SGR parameters without the escape and final byte.
 * @param {number} close Closing code for the active style.
 * @returns {boolean} Whether the sequence cancels the active style.
 */
function sgrCancels(params: string, close: number): boolean {
  if (params.length === 0) return true

  const parts = params.split(";")
  for (let index = 0; index < parts.length; index += 1) {
    const part = parts[index]
    if (part.length === 0) return true
    if (part.includes(":")) continue

    const code = parseCode(part)
    if (code === undefined) continue
    if (code === 0 || code === close) return true
    if (code === 38 || code === 48 || code === 58) {
      const next = parseCode(parts[index + 1])
      const skip = next === 2 ? 4 : next === 5 ? 2 : 0
      index += skip
    }
  }
  return false
}

/**
 * Replays a style after any reset that cancels it inside the content.
 *
 * The scan copies text and complete escape sequences in order.
 * An incomplete sequence at the end is copied as-is, so nothing is dropped.
 * Text without an escape is copied in one slice.
 * That keeps the common path cheap and avoids per-character work.
 *
 * A cancelling SGR sequence is followed by the opening sequence for the style.
 * Wrapped text therefore stays styled after embedded resets.
 * Non-cancelling sequences pass through unchanged.
 * Nested colors and effects from the content keep working inside the wrapper.
 *
 * @param {string} content Text that may contain escape sequences.
 * @param {Style} style Style to replay after a cancelling reset.
 * @returns {string} Content with the style replayed where needed.
 */
function reapply(content: string, style: Style): string {
  let output = ""
  let cursor = 0

  while (cursor < content.length) {
    const escape = content.indexOf("\u001B", cursor)
    if (escape === -1) {
      output += content.slice(cursor)
      break
    }

    output += content.slice(cursor, escape)
    if (content[escape + 1] === "[") {
      let end = escape + 2
      while (end < content.length) {
        const code = content.codePointAt(end) ?? 0
        if (code >= 0x40 && code <= 0x7e) break
        end += 1
      }

      if (end < content.length) {
        const sequence = content.slice(escape, end + 1)
        output += sequence
        if (sequence.endsWith("m") && sgrCancels(sequence.slice(2, -1), style.close)) {
          output += `\u001B[${style.open}m`
        }
        cursor = end + 1
        continue
      }
    }

    output += "\u001B"
    cursor = escape + 1
  }

  return output
}

export function applyStyle(content: string, style: Style): string {
  return `\u001B[${style.open}m${reapply(content, style)}\u001B[${style.close}m`
}

export function byte(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value > byteMax) {
    throw new RangeError(`${name} must be an integer from 0 to 255`)
  }
  return value
}

export function rgbValue(value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > rgbMax) {
    throw new RangeError("rgb must be an integer from 0x000000 to 0xffffff")
  }
  return value
}
