import { statSync } from "node:fs"
import { basename, extname, isAbsolute, relative, resolve, sep } from "node:path"
import type { Entry } from "./types.ts"

export type ResolvedEntry = {
  input: string
  name: string
}

function isFile(file: string): boolean {
  try {
    return statSync(file).isFile()
  } catch {
    return false
  }
}

function candidates(root: string, spec: string): string[] {
  if (isAbsolute(spec)) return extname(spec) ? [spec] : [spec, `${spec}.ts`]
  const rooted = resolve(root, spec)
  if (spec.startsWith(".")) return extname(spec) ? [rooted] : [rooted, `${rooted}.ts`]
  if (extname(spec)) return [rooted]
  return [resolve(root, "src", `${spec}.ts`), rooted, `${rooted}.ts`]
}

function resolveInput(root: string, spec: string): string {
  const paths = candidates(root, spec)
  const input = paths.find((file) => isFile(file))
  if (input) return input
  throw new Error(`Cannot resolve entry "${spec}" from "${root}". Tried ${paths.join(", ")}`)
}

function stripExtension(file: string): string {
  const extension = extname(file)
  return extension ? file.slice(0, -extension.length) : file
}

function deriveName(root: string, input: string): string {
  const insideSource = relative(resolve(root, "src"), input)
  const relativeFile =
    insideSource && !insideSource.startsWith("..") && !isAbsolute(insideSource)
      ? insideSource
      : basename(input)
  return stripExtension(relativeFile).split(sep).join("/")
}

export function resolveEntries(root: string, entries: readonly Entry[]): ResolvedEntry[] {
  return entries.map((entry) => {
    const spec = typeof entry === "string" ? entry : entry.input
    const input = resolveInput(root, spec)
    return {
      input,
      name:
        typeof entry === "string"
          ? deriveName(root, input)
          : (entry.name ?? deriveName(root, input)),
    }
  })
}

export function assertUniqueNames(entries: readonly ResolvedEntry[]): void {
  const names = new Set<string>()
  for (const { name } of entries) {
    if (names.has(name)) throw new Error(`Duplicate entry name "${name}"`)
    names.add(name)
  }
}
