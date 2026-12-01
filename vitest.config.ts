import { execSync } from "node:child_process"
import { existsSync } from "node:fs"
import { join, relative, resolve } from "node:path"
import { defineConfig } from "vitest/config"

const root = import.meta.dirname
const configFile = "vitest.config.ts"
export default defineConfig({
  test: {
    projects: execSync("pnpm -r list --depth -1 --parseable", { cwd: root, encoding: "utf8" })
      .trim()
      .split(/\r?\n/u)
      .filter((pkg) => resolve(pkg) !== root && existsSync(join(pkg, configFile)))
      .map((pkg) => relative(root, join(pkg, configFile)).replaceAll("\\", "/")),
  },
})
