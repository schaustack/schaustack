import assert from "node:assert/strict"
import { existsSync, readdirSync, writeFileSync } from "node:fs"
import { join } from "node:path"
import { test } from "vitest"
import { cleanDir } from "../src/index.ts"
import { fixture } from "./support.ts"

test("removes directory contents but keeps the directory", () => {
  const root = fixture({}, { "out/file.txt": "file\n", "out/nested/deep.txt": "deep\n" })
  const out = join(root, "out")

  cleanDir(out)

  assert.ok(existsSync(out))
  assert.deepEqual(readdirSync(out), [])
})

test("ignores a missing path", () => {
  const root = fixture({}, {})

  assert.doesNotThrow(() => {
    cleanDir(join(root, "out"))
  })
})

test("rejects a path that is not a directory", () => {
  const root = fixture({}, {})
  const file = join(root, "out")
  writeFileSync(file, "file\n")

  assert.throws(() => {
    cleanDir(file)
  }, /not a directory/u)
})
