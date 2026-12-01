import { cleanDir, defineConfig } from "@schaustack/rolldown"

cleanDir("out")
export default defineConfig({
  lib: ["index"],
})
