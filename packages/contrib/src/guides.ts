const sourceRoot = "packages/contrib/contents"

/**
 * Builds a guide name from a glob key.
 *
 * The glob key includes the guide directory, which differs between build
 * layouts. Stripping through the last `contents/` segment leaves the path
 * relative to the guide set and keeps nested guides intact.
 *
 * @param {string} path Glob key for one guide file.
 * @returns {string} Guide name relative to the guide set.
 */
function guideName(path: string): string {
  return path.replace(/^.*contents\//u, "")
}

const modules = import.meta.glob<string>("../contents/*.md", { eager: true, import: "default" })

export const guides = Object.fromEntries(
  Object.entries(modules).map(([path, content]) => [guideName(path), content]),
)
export { sourceRoot }
