import assert from "node:assert/strict"
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import type { ExternalOption, OutputOptions, RolldownOptions } from "rolldown"
import { afterAll } from "vitest"

const roots: string[] = []

afterAll(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true })
})

export function fixture(pkg: Record<string, unknown>, files: Record<string, string>): string {
  const root = mkdtempSync(join(tmpdir(), "rolldown-config-"))
  roots.push(root)
  writeFileSync(join(root, "package.json"), JSON.stringify(pkg))
  writeFileSync(join(root, "tsconfig.json"), "{}\n")
  for (const [file, content] of Object.entries(files)) {
    const target = join(root, file)
    mkdirSync(dirname(target), { recursive: true })
    writeFileSync(target, content)
  }
  return root
}

export function outputOf(config: RolldownOptions): OutputOptions {
  assert.ok(config.output && !Array.isArray(config.output))
  return config.output
}

export function patternsOf(config: RolldownOptions): readonly (string | RegExp)[] {
  assert.ok(Array.isArray(config.external))
  return config.external as ExternalOption as readonly (string | RegExp)[]
}

export function matches(patterns: readonly (string | RegExp)[], id: string): boolean {
  return patterns.some((pattern) => (pattern instanceof RegExp ? pattern.test(id) : pattern === id))
}
