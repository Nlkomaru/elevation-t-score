import { defineConfig } from "vite-plus";

export default defineConfig({
  build: {
    target: "es2024",
    outDir: "dist",
    emptyOutDir: true,
    lib: {
      entry: "src/index.tsx",
      formats: ["es"],
      fileName: () => "index.js",
    },
    rolldownOptions: {
      external: ["./lyren_worker.wasm"],
    },
  },
  test: {
    include: ["app/**/*.test.{ts,tsx,mjs}"],
  },
  lint: {
    ignorePatterns: ["build/**", ".cloudflare/**", "dist/**"],
  },
  fmt: {
    ignorePatterns: ["build/**", ".cloudflare/**", "dist/**"],
  },
});
