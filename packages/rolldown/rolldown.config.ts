import { cleanDir, defineConfig } from "./src/index.ts"

cleanDir("out")
export default defineConfig({
  lib: ["index"],
})
