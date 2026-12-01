import assert from "node:assert/strict"
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { afterAll, test } from "vitest"
import { writeGuides } from "../src/write.ts"

const roots: string[] = []

afterAll(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true })
})

function workspace(): string {
  const root = mkdtempSync(join(tmpdir(), "contrib-"))
  roots.push(root)
  return root
}

test("writes guides in name order", async () => {
  const root = workspace()
  const written = await writeGuides({
    guides: { "node.md": "node\n", "index.md": "index\n" },
    outDir: join(root, ".contrib"),
  })

  assert.deepEqual(
    written.map(({ name }) => name),
    ["index.md", "node.md"],
  )
  assert.equal(readFileSync(join(root, ".contrib", "index.md"), "utf8"), "index\n")
})

test("creates nested directories", async () => {
  const root = workspace()
  await writeGuides({ guides: { "tests/node.md": "node\n" }, outDir: join(root, "out") })

  assert.ok(existsSync(join(root, "out", "tests", "node.md")))
})

test("replaces existing content", async () => {
  const root = workspace()
  const outDir = join(root, ".contrib")
  await writeGuides({ guides: { "index.md": "first\n" }, outDir })
  await writeGuides({ guides: { "index.md": "second\n" }, outDir })

  assert.equal(readFileSync(join(outDir, "index.md"), "utf8"), "second\n")
})

test("removes guides dropped from the map", async () => {
  const root = workspace()
  const outDir = join(root, ".contrib")
  await writeGuides({ guides: { "index.md": "index\n", "old.md": "old\n" }, outDir })
  await writeGuides({ guides: { "index.md": "index\n" }, outDir })

  assert.equal(existsSync(join(outDir, "old.md")), false)
  assert.ok(existsSync(join(outDir, "index.md")))
})

test("keeps files outside the manifest", async () => {
  const root = workspace()
  const outDir = join(root, ".contrib")
  await writeGuides({ guides: { "index.md": "index\n" }, outDir })
  writeFileSync(join(outDir, "notes.txt"), "keep\n")
  await writeGuides({ guides: { "index.md": "index\n" }, outDir })

  assert.equal(readFileSync(join(outDir, "notes.txt"), "utf8"), "keep\n")
})

test("rewrites outward links", async () => {
  const root = workspace()
  const outDir = join(root, ".contrib")
  await writeGuides({
    guides: { "ai.md": "See [AGENTS](../../../AGENTS.md).\n" },
    outDir,
    root,
    sourceRoot: "packages/contrib/contents",
  })

  assert.equal(readFileSync(join(outDir, "ai.md"), "utf8"), "See [AGENTS](../AGENTS.md).\n")
})
