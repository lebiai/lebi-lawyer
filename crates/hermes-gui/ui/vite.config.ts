import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

/**
 * Tauri asset protocol: strip `crossorigin` (CORS-like failures → blank webview).
 * Keep mermaid in a separate async chunk so the first paint only loads a small app.js.
 */
function stripCrossorigin() {
  return {
    name: "strip-crossorigin-for-tauri",
    transformIndexHtml(html: string) {
      return html.replace(/\s+crossorigin(?:="[^"]*")?/gi, "");
    },
  };
}

export default defineConfig({
  base: "./",
  plugins: [react(), tailwindcss(), stripCrossorigin()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    target: ["es2021", "safari14"],
    minify: !process.env.TAURI_DEBUG ? "esbuild" : false,
    sourcemap: !!process.env.TAURI_DEBUG,
    modulePreload: false,
    cssCodeSplit: false,
    assetsInlineLimit: 4096,
    rollupOptions: {
      output: {
        entryFileNames: "assets/app.js",
        chunkFileNames: "assets/[name].js",
        assetFileNames: "assets/[name][extname]",
        manualChunks(id) {
          if (
            id.includes("node_modules/mermaid") ||
            id.includes("node_modules/cytoscape") ||
            id.includes("node_modules/katex") ||
            id.includes("node_modules/dayjs") ||
            id.includes("node_modules/khroma") ||
            id.includes("node_modules/uuid") ||
            id.includes("node_modules/stylis") ||
            id.includes("node_modules/roughjs") ||
            id.includes("node_modules/lodash-es") ||
            id.includes("node_modules/d3")
          ) {
            return "mermaid";
          }
        },
      },
    },
  },
});
