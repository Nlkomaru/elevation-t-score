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
  },
  test: {
    include: ["app/**/*.test.{ts,tsx}"],
  },
  lint: {
    ignorePatterns: [".cloudflare/**", "dist/**"],
  },
  fmt: {
    ignorePatterns: [".cloudflare/**", "dist/**"],
  },
});
