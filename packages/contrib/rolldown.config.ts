import { cleanDir, defineConfig } from "@schaustack/rolldown"
import { importGlobPlugin } from "rolldown/experimental"

cleanDir("out")
export default defineConfig({
  plugins: [importGlobPlugin({ root: import.meta.dirname })],
  inputOptions: { moduleTypes: { ".md": "text" } },
  outputOptions: { banner: "#!/usr/bin/env node" },
  bin: ["cli"],
})
