import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import wasm from "vite-plugin-wasm";
import topLevelAwait from "vite-plugin-top-level-await";
import path from "path";

// https://vitejs.dev/config/
export default defineConfig(({ mode }) => {
  const isTauri = mode === "tauri";

  return {
    plugins: [react(), wasm(), topLevelAwait()],

    resolve: {
      alias: {
        "@": path.resolve(__dirname, "./src"),
      },
    },

    // Tauri dev server listens on fixed port
    server: {
      port: 5173,
      strictPort: true,
      host: isTauri ? "localhost" : true,
    },

    build: {
      // For Tauri build: output to dist; for web build: same dir, different base
      outDir: "dist",
      // Tauri requires a relative base path
      ...(isTauri ? {} : { base: "./" }),
      // WASM bundle settings
      target: ["es2022", "chrome100", "safari15"],
      minify: !process.env.TAURI_DEBUG ? "esbuild" : false,
      sourcemap: !!process.env.TAURI_DEBUG,
    },

    // Prevent vite from obscuring rust errors
    clearScreen: false,

    envPrefix: ["VITE_", "TAURI_"],
  };
});
