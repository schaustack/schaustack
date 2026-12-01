import { cleanDir, defineConfig } from "../rolldown/src/index.ts"

cleanDir("out")
export default defineConfig({
  lib: ["index"],
})
