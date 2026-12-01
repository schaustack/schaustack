import { existsSync, readFileSync } from "node:fs"
import { join, resolve } from "node:path"
import type { InputOptions, OutputOptions, RolldownOptions } from "rolldown"
import { dts } from "rolldown-plugin-dts"
import { assertUniqueNames, resolveEntries, type ResolvedEntry } from "./entries.ts"
import { externalize } from "./external.ts"
import type { PackageJson, RolldownConfig } from "./types.ts"

export { cleanDir } from "./clean.ts"
export type { Entry, PackageJson, RolldownConfig } from "./types.ts"

const defaultAssetFileNames = "assets/[hash][extname]"
const defaultChunkFileNames = "chunks/[hash].js"
const defaultOutDir = "out"

type SharedConfig = {
  baseInput: InputOptions
  baseOutput: OutputOptions
  plugins: RolldownConfig["plugins"]
  root: string
  sourcemap: boolean
}

function readPackageJson(packageJson: PackageJson | string | undefined, root: string): PackageJson {
  if (packageJson && typeof packageJson !== "string") return packageJson
  const file = packageJson ? resolve(root, packageJson) : join(root, "package.json")
  if (!existsSync(file)) throw new Error(`Cannot find package manifest at "${file}"`)
  return JSON.parse(readFileSync(file, "utf8")) as PackageJson
}

function inputOf(entries: readonly ResolvedEntry[]): Record<string, string> {
  return Object.fromEntries(entries.map(({ input, name }) => [name, input]))
}

function moduleType(pkg: PackageJson): "module" | "commonjs" {
  return pkg.type === "module" ? "module" : "commonjs"
}

function libConfigs(
  entries: readonly ResolvedEntry[],
  type: "module" | "commonjs",
  shared: SharedConfig,
  dtsOption: RolldownConfig["dts"],
): RolldownOptions[] {
  if (entries.length === 0) return []
  const input = inputOf(entries)
  const [esmExtension, cjsExtension] = type === "module" ? [".js", ".cjs"] : [".mjs", ".js"]
  const jsConfigs: RolldownOptions[] = [
    {
      ...shared.baseInput,
      input,
      plugins: shared.plugins,
      output: { ...shared.baseOutput, entryFileNames: `[name]${esmExtension}`, format: "esm" },
    },
    {
      ...shared.baseInput,
      input,
      plugins: shared.plugins,
      output: { ...shared.baseOutput, entryFileNames: `[name]${cjsExtension}`, format: "cjs" },
    },
  ]
  if (dtsOption === false) return jsConfigs
  const dtsOptions = typeof dtsOption === "object" ? dtsOption : {}
  return [
    ...jsConfigs,
    {
      ...shared.baseInput,
      input,
      plugins: [
        dts({
          cwd: shared.root,
          ...dtsOptions,
          dtsOnly: true,
          sourcemap: dtsOptions.sourcemap ?? shared.sourcemap,
        }),
      ],
      output: { ...shared.baseOutput, format: "esm" },
    },
  ]
}

function binConfigs(
  entries: readonly ResolvedEntry[],
  type: "module" | "commonjs",
  shared: SharedConfig,
): RolldownOptions[] {
  if (entries.length === 0) return []
  return [
    {
      ...shared.baseInput,
      input: inputOf(entries),
      plugins: shared.plugins,
      output: {
        ...shared.baseOutput,
        entryFileNames: "[name].js",
        format: type === "module" ? "esm" : "cjs",
      },
    },
  ]
}

/**
 * Builds the Rolldown config array for a publishable package.
 *
 * Library entries emit ESM, CommonJS, and declarations.
 * Command entries emit only the format that matches the package `type`.
 * Package dependencies and Node builtins are externalized automatically,
 * so the generated builds never bundle a package that the manifest declares.
 *
 * The returned array is ready to export from `rolldown.config.ts`.
 * Entry paths resolve from `root`, which defaults to the current working directory.
 *
 * @param {RolldownConfig} config Package configuration to expand.
 * @returns {RolldownOptions[]} Rolldown builds for the requested entries.
 */
export function defineConfig(config: RolldownConfig): RolldownOptions[] {
  const root = resolve(config.root ?? process.cwd())
  const pkg = readPackageJson(config.packageJson, root)
  const lib = resolveEntries(root, config.lib ?? [])
  const bin = resolveEntries(root, config.bin ?? [])
  assertUniqueNames([...lib, ...bin])
  if (lib.length === 0 && bin.length === 0) {
    throw new Error("defineConfig requires at least one lib or bin entry")
  }
  const sourcemap = config.sourcemap ?? true
  const shared: SharedConfig = {
    baseInput: {
      ...config.inputOptions,
      cwd: root,
      external: externalize(pkg, config.external),
      platform: config.platform ?? "node",
      tsconfig: config.tsconfig ?? true,
    },
    baseOutput: {
      ...config.outputOptions,
      assetFileNames: config.assetFileNames ?? defaultAssetFileNames,
      chunkFileNames: config.chunkFileNames ?? defaultChunkFileNames,
      dir: config.outDir ?? defaultOutDir,
      minify: config.minify ?? true,
      sourcemap,
    },
    plugins: config.plugins,
    root,
    sourcemap,
  }
  const type = moduleType(pkg)
  return [...libConfigs(lib, type, shared, config.dts), ...binConfigs(bin, type, shared)]
}
