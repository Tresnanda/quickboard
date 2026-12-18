import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "path";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [react()],

  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },

  // two entries: the main app + the lightweight always-available "summon" panel
  build: {
    rollupOptions: {
      input: {
        main: path.resolve(__dirname, "index.html"),
        panel: path.resolve(__dirname, "panel.html"),
        tray: path.resolve(__dirname, "tray.html"),
      },
    },
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching the Rust side: `src-tauri`, the core
      //    crate and the workspace's shared `target/` dir
      ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"],
    },
  },
}));
