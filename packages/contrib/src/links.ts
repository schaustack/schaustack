import { dirname, isAbsolute, relative, resolve, sep } from "node:path"

const linkPattern = /\]\(([^)\s]+)\)/gu
const schemePattern = /^[a-z][a-z\d+.-]*:/iu

export type RewriteOptions = {
  content: string
  outPath: string
  root: string
  sourceRoot: string
}

/**
 * Tests whether one path stays inside a parent directory.
 *
 * The check compares the relative path and rejects anything that starts
 * with a parent segment or resolves as an absolute path. An empty relative
 * path means the two paths are equal, which counts as inside.
 *
 * @param {string} parent Directory that should contain the child.
 * @param {string} child Path to test.
 * @returns {boolean} Whether the child stays inside the parent.
 */
export function isInside(parent: string, child: string): boolean {
  const path = relative(parent, child)
  return path === "" || (!path.startsWith("..") && !isAbsolute(path))
}

/**
 * Tests whether a link target should resolve as a relative file path.
 *
 * Anchors and absolute paths already work from any location, so they keep
 * their form. A scheme such as `https:` or `mailto:` also stays untouched.
 *
 * @param {string} target Link target to inspect.
 * @returns {boolean} Whether the target is a relative file path.
 */
export function isRelativeTarget(target: string): boolean {
  if (target === "" || target.startsWith("#") || target.startsWith("/")) return false
  return !schemePattern.test(target)
}

function splitSuffix(target: string): [string, string] {
  const index = target.search(/[#?]/u)
  return index === -1 ? [target, ""] : [target.slice(0, index), target.slice(index)]
}

/**
 * Rewrites links that leave the guide set so they point at the same target.
 *
 * A guide may link to a file outside the copied set, such as a repository
 * root document. Such a link resolves from the source guide directory, so
 * the rewritten target resolves from the output file instead. Links that
 * stay inside the set keep their relative form because the writer mirrors
 * the guide names in the output.
 *
 * @param {RewriteOptions} options Guide content, output path, and roots.
 * @returns {string} Content with outward links re-relativized.
 */
export function rewriteLinks({ content, outPath, root, sourceRoot }: RewriteOptions): string {
  const sourceDir = resolve(root, sourceRoot)
  const outDir = dirname(outPath)
  return content.replaceAll(linkPattern, (match, target: string) => {
    if (!isRelativeTarget(target)) return match
    const [path, suffix] = splitSuffix(target)
    if (path === "") return match
    const sourceTarget = resolve(sourceDir, path)
    if (isInside(sourceDir, sourceTarget)) return match
    const next = relative(outDir, sourceTarget).split(sep).join("/")
    return `](${next}${suffix})`
  })
}
