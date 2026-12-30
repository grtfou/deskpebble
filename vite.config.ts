import { defineConfig } from "vite";
import { resolve } from "node:path";

const host = process.env.TAURI_DEV_HOST;
const root = resolve(import.meta.dirname, "src");

// Each desktop window is its own page, so each is a separate build entry.
export default defineConfig({
  root,
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    outDir: resolve(import.meta.dirname, "dist"),
    emptyOutDir: true,
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari15",
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    rollupOptions: {
      input: {
        calendar: resolve(root, "calendar/index.html"),
        note: resolve(root, "note/index.html"),
        editor: resolve(root, "editor/index.html"),
        overview: resolve(root, "overview/index.html"),
        transfer: resolve(root, "transfer/index.html"),
        tooltip: resolve(root, "tooltip/index.html"),
      },
    },
  },
});
