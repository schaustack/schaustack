import { existsSync } from "node:fs"
import { lstat, mkdir, readFile, realpath, rm, writeFile } from "node:fs/promises"
import { basename, dirname, isAbsolute, join, resolve } from "node:path"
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

async function readManifest(dir: string): Promise<unknown> {
  try {
    return JSON.parse(await readFile(join(dir, manifestName), "utf8")) as unknown
  } catch {
    return undefined
  }
}

function manifestNames(value: unknown): string[] {
  if (!Array.isArray(value)) return []
  return value.filter((name): name is string => typeof name === "string")
}

async function realRoot(root: string): Promise<string | undefined> {
  try {
    return await realpath(root)
  } catch {
    return undefined
  }
}

async function isSafeFile(root: string, path: string): Promise<boolean> {
  try {
    const stats = await lstat(path)
    if (!stats.isFile()) return false
    const parent = await realpath(dirname(path))
    return isInside(root, parent)
  } catch {
    return false
  }
}

async function removeGuides(root: string, names: readonly string[]): Promise<void> {
  const real = await realRoot(root)
  if (!real) return
  await Promise.all(
    names.map(async (name) => {
      const path = guidePath(root, name)
      if (path && (await isSafeFile(real, path))) await rm(path, { force: true })
    }),
  )
}

async function removeStale(root: string, names: readonly string[]): Promise<void> {
  const current = new Set(names)
  const previous = manifestNames(await readManifest(root))
  await removeGuides(
    root,
    previous.filter((name) => !current.has(name)),
  )
}

/**
 * Removes unchanged files from a flat guide set written by an older version.
 *
 * The old manifest lives beside the new target and lists files the package
 * generated. A file is removed only when it still matches the content the
 * current set would write at that location, so an edited or outdated guide
 * stays for the workspace owner to review. Paths that leave the real
 * workspace guide directory through a symlink are ignored.
 *
 * @param {string} target New generated directory, such as `.contrib/builtin`.
 * @param {GuideMap} guides Current guide set.
 * @param {string} root Workspace root used for link rewriting.
 * @param {string | undefined} sourceRoot Source layout for outward links.
 */
async function removeFlatSet(
  target: string,
  guides: GuideMap,
  root: string,
  sourceRoot: string | undefined,
): Promise<void> {
  const parent = dirname(target)
  if (basename(target) !== "builtin" || basename(parent) !== ".contrib") return
  const previous = await readManifest(parent)
  if (previous === undefined) return
  const real = await realRoot(parent)
  if (real) {
    await Promise.all(
      manifestNames(previous).map(async (name) => {
        const path = guidePath(parent, name)
        const source = guides[name]
        if (!path || source === undefined || !(await isSafeFile(real, path))) return
        const expected = sourceRoot
          ? rewriteLinks({ content: source, outPath: path, root, sourceRoot })
          : source
        const current = await readFile(path, "utf8").catch(() => null)
        if (current === expected) await rm(path, { force: true })
      }),
    )
  }
  const manifest = join(parent, manifestName)
  if (real && (await isSafeFile(real, manifest))) await rm(manifest, { force: true })
}

/**
 * Writes every guide in a map into the target directory.
 *
 * Names come from the embedded map, and a name with a path separator keeps
 * its nested directories, so the output mirrors the guide set. A manifest
 * records the written names so a later run removes guides that the current
 * map no longer contains. When a source root is given, outward links are
 * rewritten to resolve from the new location. A first run that replaces a
 * flat `.contrib` set also retires the files the old manifest listed.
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
  const fresh = !existsSync(target)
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
  await writeFile(join(target, manifestName), `${JSON.stringify(names, null, 2)}\n`)
  if (fresh) await removeFlatSet(target, guides, root, sourceRoot)
  return entries.map(([name]) => ({ name, path: join(target, name) }))
}
