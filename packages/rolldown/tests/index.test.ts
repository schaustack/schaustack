import assert from "node:assert/strict"
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join, resolve } from "node:path"
import type { ExternalOption, OutputOptions, RolldownOptions } from "rolldown"
import { afterAll, test } from "vitest"
import { defineConfig } from "../src/index.ts"

const roots: string[] = []

afterAll(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true })
})

function fixture(pkg: Record<string, unknown>, files: Record<string, string>): string {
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

function outputOf(config: RolldownOptions): OutputOptions {
  assert.ok(config.output && !Array.isArray(config.output))
  return config.output
}

function patternsOf(config: RolldownOptions): readonly (string | RegExp)[] {
  assert.ok(Array.isArray(config.external))
  return config.external as ExternalOption as readonly (string | RegExp)[]
}

function matches(patterns: readonly (string | RegExp)[], id: string): boolean {
  return patterns.some((pattern) => (pattern instanceof RegExp ? pattern.test(id) : pattern === id))
}

test("builds library and command entries", () => {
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

test("externalizes package dependencies and node builtins", () => {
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

test("reads package json from the root by default", () => {
  const root = fixture(
    { type: "module", dependencies: { dep: "1.0.0" } },
    {
      "src/index.ts": "export {}\n",
    },
  )
  const [esm] = defineConfig({ root, lib: ["index"], dts: false })

  assert.ok(matches(patternsOf(esm), "dep"))
})

test("loads the manifest from the working directory", () => {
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

test("accepts an imported manifest object", () => {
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

test("accepts a manifest path", () => {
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

test("follows the package type for extensions and command format", () => {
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

test("resolves absolute, relative, and root-relative entries", () => {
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

test("honors an explicit entry name", () => {
  const root = fixture({ type: "module" }, { "src/index.ts": "export {}\n" })
  const [esm] = defineConfig({ root, lib: [{ input: "index", name: "main" }], dts: false })

  assert.deepEqual(esm.input, { main: resolve(root, "src/index.ts") })
})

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
    banner: "#!/usr/bin/env node",
    dir: "dist",
    entryFileNames: "[name].js",
    format: "esm",
    minify: false,
    sourcemap: false,
  })
})

test("accepts a tsconfig override", () => {
  const root = fixture({ type: "module" }, { "src/index.ts": "export {}\n" })
  const [esm] = defineConfig({
    root,
    lib: ["index"],
    dts: false,
    tsconfig: "tsconfig.build.json",
  })

  assert.equal(esm.tsconfig, "tsconfig.build.json")
})

test("skips declarations when disabled", () => {
  const root = fixture(
    { type: "module" },
    { "src/cli.ts": "console.log('cli')\n", "src/index.ts": "export {}\n" },
  )
  const configs = defineConfig({ root, lib: ["index"], bin: ["cli"], dts: false })

  assert.equal(configs.length, 3)
})

test("rejects missing entries", () => {
  const root = fixture({ type: "module" }, {})
  assert.throws(() => defineConfig({ root, lib: ["missing"] }), /Cannot resolve entry/u)
})

test("rejects an empty configuration", () => {
  const root = fixture({ type: "module" }, {})
  assert.throws(() => defineConfig({ root }), /at least one lib or bin entry/u)
})
