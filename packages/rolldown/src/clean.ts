import { readdirSync, rmSync, statSync } from "node:fs"
import { join } from "node:path"

/**
 * Removes every child of a directory while keeping the directory itself.
 *
 * A missing path is ignored, so a config can call this before the first build.
 * A path that exists but is not a directory throws, because removing it would
 * destroy something the caller did not ask to clean.
 *
 * @param {string} dir Directory whose contents should be removed.
 * @returns {void}
 */
export function cleanDir(dir: string): void {
  const stat = statSync(dir, { throwIfNoEntry: false })
  if (!stat) return
  if (!stat.isDirectory()) throw new Error(`Cannot clean "${dir}": not a directory`)
  for (const entry of readdirSync(dir)) {
    rmSync(join(dir, entry), { recursive: true, force: true })
  }
}
