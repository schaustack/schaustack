import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"
import { afterAll, test } from "vitest"

const cli = resolve(import.meta.dirname, "../out/cli.js")
const roots: string[] = []

afterAll(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true })
})

test.runIf(existsSync(cli))("writes embedded guides", () => {
  const root = mkdtempSync(join(tmpdir(), "contrib-cli-"))
  roots.push(root)

  execFileSync(process.execPath, [cli], { cwd: root })

  const index = readFileSync(join(root, ".contrib", "index.md"), "utf8")
  const ai = readFileSync(join(root, ".contrib", "ai.md"), "utf8")
  assert.match(index, /^# Index/u)
  assert.match(ai, /\]\(\.\.\/AGENTS\.md\)/u)
})
