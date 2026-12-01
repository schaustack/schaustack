import assert from "node:assert/strict"
import { test } from "vitest"
import { defineConfig } from "../src/index.ts"
import { fixture, matches, outputOf, patternsOf } from "./support.ts"

/**
 * Advanced options override the generated defaults.
 *
 * Output, platform, treeshake, external, and banner options all flow
 * through, while declarations remain on unless explicitly disabled.
 */
test("merges advanced options", () => {
  const root = fixture({ type: "module" }, { "src/index.ts": "export {}\n" })
  const [esm] = defineConfig({
    root,
    lib: ["index"],
    dts: false,
    outDir: "dist",
    minify: false,
    sourcemap: false,
    platform: "neutral",
    external: [/^virtual:/u],
    inputOptions: { treeshake: false },
    outputOptions: { banner: "#!/usr/bin/env node" },
  })

  assert.equal(esm.platform, "neutral")
  assert.equal(esm.treeshake, false)
  assert.equal(esm.tsconfig, true)
  assert.ok(matches(patternsOf(esm), "virtual:module"))
  assert.deepEqual(outputOf(esm), {
    assetFileNames: "assets/[hash][extname]",
    banner: "#!/usr/bin/env node",
    chunkFileNames: "chunks/[hash].js",
    dir: "dist",
    entryFileNames: "[name].js",
    format: "esm",
    minify: false,
    sourcemap: false,
  })
})

test("accepts tsconfig", () => {
  const root = fixture({ type: "module" }, { "src/index.ts": "export {}\n" })
  const [esm] = defineConfig({
    root,
    lib: ["index"],
    dts: false,
    tsconfig: "tsconfig.build.json",
  })

  assert.equal(esm.tsconfig, "tsconfig.build.json")
})

test("customizes chunk and asset names", () => {
  const root = fixture({ type: "module" }, { "src/index.ts": "export {}\n" })
  const [esm] = defineConfig({
    root,
    lib: ["index"],
    dts: false,
    chunkFileNames: "chunks/[name]-[hash].js",
    assetFileNames: "media/[name]-[hash][extname]",
  })

  assert.equal(outputOf(esm).chunkFileNames, "chunks/[name]-[hash].js")
  assert.equal(outputOf(esm).assetFileNames, "media/[name]-[hash][extname]")
})

test("rejects missing entries", () => {
  const root = fixture({ type: "module" }, {})
  assert.throws(() => defineConfig({ root, lib: ["missing"] }), /Cannot resolve entry/u)
})

test("rejects empty config", () => {
  const root = fixture({ type: "module" }, {})
  assert.throws(() => defineConfig({ root }), /at least one lib or bin entry/u)
})
