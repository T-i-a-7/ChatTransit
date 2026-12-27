import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
export default defineConfig({
  base: "./",
  plugins: [svelte()],
  publicDir: "static",
  build: {
    outDir: "dist/app",
    assetsInlineLimit: 0,
    rollupOptions: { input: ["index.html", "popup.html"] },
  },
});
