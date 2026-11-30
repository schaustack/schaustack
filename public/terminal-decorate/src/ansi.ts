export interface Style {
  readonly open: string
  readonly close: number
}

const BYTE_MAX = 0xff
const RGB_MAX = 0xff_ff_ff

export function fg(open: string): Style {
  return { open, close: 39 }
}

export function bg(open: string): Style {
  return { open, close: 49 }
}

function parseCode(part: string | undefined): number | undefined {
  if (part === undefined || !/^\d+$/u.test(part)) {
    return undefined
  }

  const code = Number(part)
  return code <= 0xffff ? code : undefined
}

function sgrCancels(params: string, close: number): boolean {
  if (params.length === 0) {
    return true
  }

  const parts = params.split(";")

  for (let index = 0; index < parts.length; index += 1) {
    const part = parts[index]

    if (part.length === 0) {
      return true
    }

    if (part.includes(":")) {
      continue
    }

    const code = parseCode(part)

    if (code === undefined) {
      continue
    }

    if (code === 0 || code === close) {
      return true
    }

    if (code === 38 || code === 48 || code === 58) {
      const next = parseCode(parts[index + 1])
      const skip = next === 2 ? 4 : next === 5 ? 2 : 0
      index += skip
    }
  }

  return false
}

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

        if (code >= 0x40 && code <= 0x7e) {
          break
        }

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
  if (!Number.isInteger(value) || value < 0 || value > BYTE_MAX) {
    throw new RangeError(`${name} must be an integer from 0 to 255`)
  }

  return value
}

export function rgbValue(value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > RGB_MAX) {
    throw new RangeError("rgb must be an integer from 0x000000 to 0xffffff")
  }

  return value
}
