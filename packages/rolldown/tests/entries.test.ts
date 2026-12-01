import assert from "node:assert/strict"
import { resolve } from "node:path"
import { test } from "vitest"
import { defineConfig } from "../src/index.ts"
import { fixture, outputOf } from "./support.ts"

/**
 * Builds library, declaration, and command outputs.
 *
 * The fixture declares two library entries and one command entry. The first
 * two configs are ESM and CJS library outputs, the third adds declarations,
 * and the fourth bundles the command.
 */
test("builds lib and bin entries", () => {
  const root = fixture(
    { type: "module" },
    {
      "src/cli.ts": "console.log('cli')\n",
      "src/index.ts": "export const index = 1\n",
      "src/utils/math.ts": "export const add = 1\n",
    },
  )
  const configs = defineConfig({ root, lib: ["index", "utils/math"], bin: ["cli"] })

  assert.equal(configs.length, 4)
  assert.deepEqual(configs[0].input, {
    index: resolve(root, "src/index.ts"),
    "utils/math": resolve(root, "src/utils/math.ts"),
  })
  assert.deepEqual(outputOf(configs[0]), {
    dir: "out",
    entryFileNames: "[name].js",
    format: "esm",
    minify: true,
    sourcemap: true,
  })
  assert.deepEqual(outputOf(configs[1]), {
    dir: "out",
    entryFileNames: "[name].cjs",
    format: "cjs",
    minify: true,
    sourcemap: true,
  })
  assert.deepEqual(configs[2].input, configs[0].input)
  assert.deepEqual(outputOf(configs[2]), {
    dir: "out",
    format: "esm",
    minify: true,
    sourcemap: true,
  })
  assert.deepEqual(configs[3].input, { cli: resolve(root, "src/cli.ts") })
  assert.deepEqual(outputOf(configs[3]), {
    dir: "out",
    entryFileNames: "[name].js",
    format: "esm",
    minify: true,
    sourcemap: true,
  })
})

/**
 * Package type drives entry extensions and command format.
 *
 * A CommonJS manifest yields `.mjs` for the library and `.js` for the
 * command, while the command bundle itself uses CommonJS output.
 */
test("follows package type", () => {
  const root = fixture(
    { type: "commonjs" },
    {
      "src/cli.ts": "console.log('cli')\n",
      "src/index.ts": "export {}\n",
    },
  )
  const configs = defineConfig({ root, lib: ["index"], bin: ["cli"] })

  assert.equal(outputOf(configs[0]).entryFileNames, "[name].mjs")
  assert.equal(outputOf(configs[1]).entryFileNames, "[name].js")
  assert.equal(outputOf(configs[3]).format, "cjs")
})

/**
 * Resolves absolute, relative, and root-relative entries.
 *
 * The three forms name the same fixture tree through different bases, and
 * the resulting input keys drop directories and extensions.
 */
test("resolves entry paths", () => {
  const root = fixture(
    { type: "module" },
    {
      "other.ts": "export {}\n",
      "src/index.ts": "export {}\n",
      "src/nested/entry.ts": "export {}\n",
    },
  )
  const [esm] = defineConfig({
    root,
    lib: [resolve(root, "src/index.ts"), "./src/nested/entry.ts", "other.ts"],
    dts: false,
  })

  assert.deepEqual(esm.input, {
    index: resolve(root, "src/index.ts"),
    "nested/entry": resolve(root, "src/nested/entry.ts"),
    other: resolve(root, "other.ts"),
  })
})

test("honors entry name", () => {
  const root = fixture({ type: "module" }, { "src/index.ts": "export {}\n" })
  const [esm] = defineConfig({ root, lib: [{ input: "index", name: "main" }], dts: false })

  assert.deepEqual(esm.input, { main: resolve(root, "src/index.ts") })
})

test("skips declarations", () => {
  const root = fixture(
    { type: "module" },
    { "src/cli.ts": "console.log('cli')\n", "src/index.ts": "export {}\n" },
  )
  const configs = defineConfig({ root, lib: ["index"], bin: ["cli"], dts: false })

  assert.equal(configs.length, 3)
})
