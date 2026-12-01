import { mkdir, readFile, rm, writeFile } from "node:fs/promises"
import { dirname, isAbsolute, join, resolve } from "node:path"
import { isInside, rewriteLinks } from "./links.ts"

export type GuideMap = Record<string, string>

export type WriteOptions = {
  guides: GuideMap
  outDir: string
  root?: string
  sourceRoot?: string
}

export type WrittenGuide = {
  name: string
  path: string
}

const manifestName = ".contrib.json"

function guidePath(root: string, name: string): string | undefined {
  if (!name.endsWith(".md") || isAbsolute(name)) return
  const path = resolve(root, name)
  return isInside(root, path) ? path : undefined
}

async function removeStale(root: string, names: readonly string[]): Promise<void> {
  let previous: unknown
  try {
    previous = JSON.parse(await readFile(join(root, manifestName), "utf8"))
  } catch {
    return
  }
  if (!Array.isArray(previous)) return
  const current = new Set(names)
  const stale = previous.filter((name): name is string => {
    return typeof name === "string" && !current.has(name)
  })
  await Promise.all(
    stale.map(async (name) => {
      const path = guidePath(root, name)
      if (path) await rm(path, { force: true })
    }),
  )
}

/**
 * Writes every guide in a map into the target directory.
 *
 * Names come from the embedded map, and a name with a path separator keeps
 * its nested directories, so the output mirrors the guide set. A manifest
 * records the written names so a later run removes guides that the current
 * map no longer contains. When a source root is given, outward links are
 * rewritten to resolve from the new location.
 *
 * @param {WriteOptions} options Guide contents, destination, and optional roots.
 * @returns {Promise<WrittenGuide[]>} Written guides in name order.
 */
export async function writeGuides({
  guides,
  outDir,
  root = process.cwd(),
  sourceRoot,
}: WriteOptions): Promise<WrittenGuide[]> {
  const target = resolve(root, outDir)
  const entries = Object.entries(guides).toSorted(([left], [right]) => left.localeCompare(right))
  const names = entries.map(([name]) => name)
  await mkdir(target, { recursive: true })
  await removeStale(target, names)
  await Promise.all(
    entries.map(async ([name, source]) => {
      const path = join(target, name)
      const content = sourceRoot
        ? rewriteLinks({ content: source, outPath: path, root, sourceRoot })
        : source
      await mkdir(dirname(path), { recursive: true })
      await writeFile(path, content, "utf8")
    }),
  )
  await writeFile(join(target, manifestName), `${JSON.stringify(names, undefined, 2)}\n`)
  return entries.map(([name]) => ({ name, path: join(target, name) }))
}
