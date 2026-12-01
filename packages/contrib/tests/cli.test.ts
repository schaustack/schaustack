import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"
import { afterAll, test } from "vitest"

const cli = resolve(import.meta.dirname, "../out/cli.js")
const roots: string[] = []

afterAll(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true })
})

test.runIf(existsSync(cli))("writes embedded guides beside workspace files", () => {
  const root = mkdtempSync(join(tmpdir(), "contrib-cli-"))
  roots.push(root)
  mkdirSync(join(root, ".contrib"))
  writeFileSync(join(root, ".contrib", "custom.md"), "custom\n")

  execFileSync(process.execPath, [cli], { cwd: root })

  const builtin = join(root, ".contrib", "builtin")
  const index = readFileSync(join(builtin, "index.md"), "utf8")
  const ai = readFileSync(join(builtin, "ai.md"), "utf8")
  assert.match(index, /^# Index/u)
  assert.match(ai, /\]\(\.\.\/\.\.\/AGENTS\.md\)/u)
  assert.equal(readFileSync(join(root, ".contrib", "custom.md"), "utf8"), "custom\n")
})
