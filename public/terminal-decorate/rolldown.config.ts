import { defineConfig } from "rolldown"
import { dts } from "rolldown-plugin-dts"

const input = "src/index.ts"

export default defineConfig([
  {
    input,
    output: {
      dir: "out",
      format: "esm",
      entryFileNames: "index.js",
      sourcemap: true,
      minify: true,
    },
  },
  {
    input,
    output: {
      dir: "out",
      format: "cjs",
      entryFileNames: "index.cjs",
      sourcemap: true,
      minify: true,
    },
  },
  {
    input,
    plugins: [dts({ dtsOnly: true, sourcemap: true })],
    output: {
      dir: "out",
      format: "esm",
      sourcemap: true,
    },
  },
])
