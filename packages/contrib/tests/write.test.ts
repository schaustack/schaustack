import assert from "node:assert/strict"
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { afterAll, test } from "vitest"
import { writeGuides } from "../src/write.ts"

const roots: string[] = []
const symlinkType = process.platform === "win32" ? "junction" : "dir"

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

test("keeps workspace files beside builtin", async () => {
  const root = workspace()
  const local = join(root, ".contrib")
  mkdirSync(local, { recursive: true })
  writeFileSync(join(local, "custom.md"), "custom\n")
  await writeGuides({ guides: { "index.md": "index\n" }, outDir: join(local, "builtin") })

  assert.equal(readFileSync(join(local, "custom.md"), "utf8"), "custom\n")
})

test("removes an unchanged flat guide on the first builtin run", async () => {
  const root = workspace()
  const local = join(root, ".contrib")
  mkdirSync(local, { recursive: true })
  writeFileSync(join(local, "index.md"), "index\n")
  writeFileSync(join(local, ".contrib.json"), `${JSON.stringify(["index.md"])}\n`)
  await writeGuides({ guides: { "index.md": "index\n" }, outDir: join(local, "builtin") })

  assert.equal(existsSync(join(local, "index.md")), false)
  assert.equal(existsSync(join(local, ".contrib.json")), false)
  assert.ok(existsSync(join(local, "builtin", "index.md")))
})

test("keeps an edited flat guide on the first builtin run", async () => {
  const root = workspace()
  const local = join(root, ".contrib")
  mkdirSync(local, { recursive: true })
  writeFileSync(join(local, "index.md"), "custom\n")
  writeFileSync(join(local, ".contrib.json"), `${JSON.stringify(["index.md"])}\n`)
  await writeGuides({ guides: { "index.md": "index\n" }, outDir: join(local, "builtin") })

  assert.equal(readFileSync(join(local, "index.md"), "utf8"), "custom\n")
  assert.equal(existsSync(join(local, ".contrib.json")), false)
})

test("keeps a flat guide missing from the shared set", async () => {
  const root = workspace()
  const local = join(root, ".contrib")
  mkdirSync(local, { recursive: true })
  writeFileSync(join(local, "old.md"), "old\n")
  writeFileSync(join(local, ".contrib.json"), `${JSON.stringify(["old.md"])}\n`)
  await writeGuides({ guides: { "index.md": "index\n" }, outDir: join(local, "builtin") })

  assert.equal(readFileSync(join(local, "old.md"), "utf8"), "old\n")
  assert.equal(existsSync(join(local, ".contrib.json")), false)
})

test("does not delete through a symlinked directory", async (context) => {
  const root = workspace()
  const local = join(root, ".contrib")
  const outside = join(root, "outside")
  mkdirSync(local, { recursive: true })
  mkdirSync(outside, { recursive: true })
  writeFileSync(join(outside, "index.md"), "index\n")
  try {
    symlinkSync(outside, join(local, "link"), symlinkType)
  } catch {
    context.skip()
    return
  }
  writeFileSync(join(local, ".contrib.json"), `${JSON.stringify(["link/index.md"])}\n`)
  await writeGuides({
    guides: { "link/index.md": "index\n" },
    outDir: join(local, "builtin"),
  })

  assert.equal(readFileSync(join(outside, "index.md"), "utf8"), "index\n")
})
