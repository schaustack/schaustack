import { defineConfig } from "@schaustack/rolldown"
import { importGlobPlugin } from "rolldown/experimental"

export default defineConfig({
  plugins: [importGlobPlugin({ root: import.meta.dirname })],
  inputOptions: { moduleTypes: { ".md": "text" } },
  outputOptions: { banner: "#!/usr/bin/env node" },
  bin: ["cli"],
})
