import { defineConfig } from "vite"
import htmlMinifier from "vite-plugin-html-minifier"

export default defineConfig({
  plugins: [htmlMinifier()],
  build: {
    rolldownOptions: {
      output: {
        assetFileNames: "[hash][extname]",
        chunkFileNames: "[hash].js",
        entryFileNames: "[hash].js",
      },
    },
  },
})
