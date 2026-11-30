import { resolve } from "node:path"
import type { ViteUserConfig } from "vitest/config"

export type VitestConfig = ViteUserConfig & {
  /** Package root used to resolve the shared `@` source alias. */
  root: string
}

type ResolveAlias = NonNullable<NonNullable<ViteUserConfig["resolve"]>["alias"]>

const sharedTest = {
  environment: "node",
} satisfies NonNullable<ViteUserConfig["test"]>

function mergeAlias(root: string, alias: ResolveAlias | undefined): ResolveAlias {
  const source = { find: "@", replacement: resolve(root, "src") }
  if (Array.isArray(alias)) {
    if (alias.some((entry) => entry.find === "@")) return alias
    return [source, ...alias]
  }
  return { "@": source.replacement, ...alias }
}

/**
 * Builds a Vitest config with the shared SchauStack defaults.
 *
 * The package root is required so tests can import source through `@/`.
 * Pass `root: import.meta.dirname` from a package config file.
 * Any Vitest option in `config` overrides the matching shared default.
 *
 * @param {VitestConfig} config Package configuration with an explicit root.
 * @returns {ViteUserConfig} Vitest configuration with shared defaults applied.
 */
export function defineConfig(config: VitestConfig): ViteUserConfig {
  const { resolve: resolveOptions, test, ...rest } = config
  return {
    ...rest,
    resolve: { ...resolveOptions, alias: mergeAlias(config.root, resolveOptions?.alias) },
    test: { ...sharedTest, ...test },
  }
}
