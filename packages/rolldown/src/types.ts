import type { InputOptions, OutputOptions, RolldownPluginOption } from "rolldown"
import type { Options as DtsOptions } from "rolldown-plugin-dts"

/**
 * Fields of `package.json` that shape the generated configuration.
 *
 * Import the manifest in a config file and pass it through `packageJson`.
 * Only the fields the configuration reads are typed,
 * so a parsed manifest with extra fields still assigns without a cast.
 */
export type PackageJson = {
  name?: string
  type?: string
  dependencies?: Record<string, string>
  devDependencies?: Record<string, string>
  optionalDependencies?: Record<string, string>
  peerDependencies?: Record<string, string>
}

/**
 * A source entry, written as a bare name, a path, or an object with an explicit name.
 *
 * A bare name such as `"index"` resolves to `src/index.ts`.
 * A path that starts with `.`, has an extension, or is absolute resolves from the package root.
 * Use the object form when the output name should differ from the derived source name.
 */
export type Entry =
  | string
  | {
      input: string
      name?: string
    }

export type RolldownConfig = {
  /** Asset file name pattern. Defaults to `assets/[hash][extname]`. */
  assetFileNames?: string
  /** Command entries. Each entry emits only the format selected by the package type. */
  bin?: readonly Entry[]
  /** Chunk file name pattern. Defaults to `chunks/[hash].js`. */
  chunkFileNames?: string
  /** Declaration options, or `false` to skip declaration output for library entries. */
  dts?: boolean | Omit<DtsOptions, "dtsOnly">
  /**
   * Extra external matchers. Strings follow Rolldown's exact match;
   * regular expressions match freely.
   */
  external?: readonly (string | RegExp)[]
  /** Advanced input options merged into every generated build. */
  inputOptions?: Omit<InputOptions, "cwd" | "external" | "input" | "plugins" | "tsconfig">
  /** Library entries. Each entry emits ESM, CommonJS, and declarations. */
  lib?: readonly Entry[]
  /** Minify JavaScript output. Defaults to `true`. */
  minify?: boolean
  /** Output directory. Defaults to `out`. */
  outDir?: string
  /** Advanced output options merged into every generated build. */
  outputOptions?: Omit<
    OutputOptions,
    | "assetFileNames"
    | "chunkFileNames"
    | "dir"
    | "entryFileNames"
    | "format"
    | "minify"
    | "sourcemap"
  >
  /** Parsed manifest, or a path to one. Defaults to `<root>/package.json`. */
  packageJson?: PackageJson | string
  /** Expected runtime platform. Defaults to `node`. */
  platform?: InputOptions["platform"]
  /** Custom plugins for the JavaScript builds. */
  plugins?: RolldownPluginOption
  /** Package root used for entry and manifest resolution. Defaults to `process.cwd()`. */
  root?: string
  /** Emit source maps. Defaults to `true`. */
  sourcemap?: boolean
  /** Read the package tsconfig for source resolution. Defaults to `true`. */
  tsconfig?: boolean | string
}
