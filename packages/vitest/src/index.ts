import type { ViteUserConfig } from "vitest/config"

export type VitestConfig = ViteUserConfig

const sharedTest = {
  environment: "node",
} satisfies NonNullable<ViteUserConfig["test"]>

const sharedResolve = {
  tsconfigPaths: true,
} satisfies NonNullable<ViteUserConfig["resolve"]>

/**
 * Builds a Vitest config with the shared SchauStack defaults.
 *
 * Vite resolves TypeScript `paths` from the project tsconfig, so tests can
 * import source through `@/` without a hand-maintained alias. The node test
 * environment is the other shared default. Any Vitest or resolve option in
 * `config` overrides the matching shared default.
 *
 * @param {VitestConfig} config Package configuration.
 * @returns {ViteUserConfig} Vitest configuration with shared defaults applied.
 */
export function defineConfig(config: VitestConfig = {}): ViteUserConfig {
  const { resolve, test, ...rest } = config
  return {
    ...rest,
    resolve: { ...sharedResolve, ...resolve },
    test: { ...sharedTest, ...test },
  }
}
