import assert from "node:assert/strict"
import { test } from "vitest"
import { defineConfig } from "../src/index.ts"
import { fixture, matches, outputOf, patternsOf } from "./support.ts"

/**
 * Externalizes package dependencies and Node builtins.
 *
 * Runtime, peer, and optional dependencies are external, including deep
 * imports. Node builtins stay external with and without the `node:` prefix,
 * while a dev dependency is bundled.
 */
test("externalizes deps and builtins", () => {
  const root = fixture(
    {
      type: "module",
      dependencies: { dep: "1.0.0", "@scope/pkg": "1.0.0" },
      peerDependencies: { peer: "1.0.0" },
      optionalDependencies: { optional: "1.0.0" },
      devDependencies: { "dev-dep": "1.0.0" },
    },
    { "src/index.ts": "export {}\n" },
  )
  const [esm] = defineConfig({ root, lib: ["index"], dts: false })
  const patterns = patternsOf(esm)

  assert.ok(matches(patterns, "dep"))
  assert.ok(matches(patterns, "dep/sub"))
  assert.ok(matches(patterns, "@scope/pkg"))
  assert.ok(matches(patterns, "@scope/pkg/sub"))
  assert.ok(matches(patterns, "peer"))
  assert.ok(matches(patterns, "optional"))
  assert.ok(matches(patterns, "node:fs"))
  assert.ok(matches(patterns, "fs/promises"))
  assert.ok(!matches(patterns, "dev-dep"))
})

test("reads root manifest", () => {
  const root = fixture(
    { type: "module", dependencies: { dep: "1.0.0" } },
    {
      "src/index.ts": "export {}\n",
    },
  )
  const [esm] = defineConfig({ root, lib: ["index"], dts: false })

  assert.ok(matches(patternsOf(esm), "dep"))
})

test("loads cwd manifest", () => {
  const root = fixture(
    { type: "module", dependencies: { "cwd-dep": "1.0.0" } },
    {
      "src/index.ts": "export {}\n",
    },
  )
  const cwd = process.cwd()

  try {
    process.chdir(root)
    const [esm] = defineConfig({ lib: ["index"], dts: false })
    assert.ok(matches(patternsOf(esm), "cwd-dep"))
  } finally {
    process.chdir(cwd)
  }
})

test("accepts manifest object", () => {
  const root = fixture(
    { type: "module", dependencies: { "root-dep": "1.0.0" } },
    {
      "src/index.ts": "export {}\n",
    },
  )
  const [esm] = defineConfig({
    root,
    packageJson: { type: "module", dependencies: { imported: "1.0.0" } },
    lib: ["index"],
    dts: false,
  })
  const patterns = patternsOf(esm)

  assert.ok(matches(patterns, "imported"))
  assert.ok(!matches(patterns, "root-dep"))
})

test("accepts manifest path", () => {
  const root = fixture(
    { type: "module", dependencies: { "root-dep": "1.0.0" } },
    {
      "config/package.json": JSON.stringify({
        type: "commonjs",
        dependencies: { "path-dep": "1.0.0" },
      }),
      "src/index.ts": "export {}\n",
    },
  )
  const [esm] = defineConfig({
    root,
    packageJson: "./config/package.json",
    lib: ["index"],
    dts: false,
  })
  const patterns = patternsOf(esm)

  assert.ok(matches(patterns, "path-dep"))
  assert.ok(!matches(patterns, "root-dep"))
  assert.equal(outputOf(esm).entryFileNames, "[name].mjs")
})
