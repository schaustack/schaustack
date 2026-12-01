import { Command } from "commander"
import { decorate } from "terminal-decorate"
import { guides, sourceRoot } from "./guides.ts"
import { writeGuides } from "./write.ts"

const defaultOutDir = ".contrib/builtin"

/**
 * Writes the bundled guide set and reports each created file.
 *
 * The destination resolves from the current working directory, so a prepare
 * script at a workspace root can run the command without extra arguments.
 * The summary counts the written guides rather than the input entries.
 *
 * @param {string} outDir Directory that receives the guide files.
 */
async function run(outDir: string): Promise<void> {
  const written = await writeGuides({ guides, outDir, sourceRoot })
  for (const { name } of written) console.log(`${decorate("write").green} ${name}`)
  console.log(decorate(`wrote ${written.length} guides`).bold.green.toString())
}

/**
 * Prints a failure reason and marks the process as failed.
 *
 * The command reports errors instead of rethrowing them, so a prepare script
 * sees a non-zero exit code without a stack trace. Non-error values still
 * produce a readable message through `String`.
 *
 * @param {unknown} error Value thrown by the command.
 */
function report(error: unknown): void {
  const message = error instanceof Error ? error.message : String(error)
  console.error(decorate(message).red.toString())
  process.exitCode = 1
}

try {
  await new Command()
    .name("contrib")
    .description("Write the shared SchauStack guide system into a workspace.")
    .option("-o, --outdir <directory>", "directory for the guide files", defaultOutDir)
    .action((options: { outdir: string }) => run(options.outdir))
    .parseAsync(process.argv)
} catch (error) {
  report(error)
}
