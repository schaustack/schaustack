import assert from "node:assert/strict"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { test } from "vitest"
import { isRelativeTarget, rewriteLinks } from "../src/links.ts"

const root = join(tmpdir(), "contrib-links")
const sourceRoot = "packages/contrib/contents"

test("rewrites outward links", () => {
  const content = "See [AGENTS](../../../AGENTS.md) and [node](node.md)."
  const rewritten = rewriteLinks({
    content,
    outPath: join(root, ".contrib", "ai.md"),
    root,
    sourceRoot,
  })

  assert.equal(rewritten, "See [AGENTS](../AGENTS.md) and [node](node.md).")
})

test("rewrites for a nested output", () => {
  const rewritten = rewriteLinks({
    content: "See [CONTRIBUTING](../../../CONTRIBUTING.md).",
    outPath: join(root, "docs", "guides", "tone.md"),
    root,
    sourceRoot,
  })

  assert.equal(rewritten, "See [CONTRIBUTING](../../CONTRIBUTING.md).")
})

test("rewrites for a builtin output", () => {
  const rewritten = rewriteLinks({
    content: "See [AGENTS](../../../AGENTS.md).",
    outPath: join(root, ".contrib", "builtin", "ai.md"),
    root,
    sourceRoot,
  })

  assert.equal(rewritten, "See [AGENTS](../../AGENTS.md).")
})

test("keeps external link targets", () => {
  const content = "See [site](https://example.com) and [top](#top)."
  const rewritten = rewriteLinks({
    content,
    outPath: join(root, ".contrib", "index.md"),
    root,
    sourceRoot,
  })

  assert.equal(rewritten, content)
})

test("detects relative targets", () => {
  assert.equal(isRelativeTarget("node.md"), true)
  assert.equal(isRelativeTarget("#top"), false)
  assert.equal(isRelativeTarget("/AGENTS.md"), false)
  assert.equal(isRelativeTarget("https://example.com"), false)
})
