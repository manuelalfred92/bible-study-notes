// vitest/config erweitert Vites defineConfig um den test-Abschnitt.
import { defineConfig } from "vitest/config";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri expects a fixed dev server port and no clear screen on reload.
export default defineConfig({
  plugins: [svelte()],
  resolve: {
    // jsdom-Tests: Svelte-Client-Build erzwingen. Ohne "browser"-Condition
    // löst `svelte` über das "default"-Export auf den Server-Build auf
    // (mount() wirft dann "lifecycle_function_unavailable").
    conditions: ["browser"],
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  build: {
    target: "es2022",
    chunkSizeWarningLimit: 1500,
  },
  test: {
    environment: "jsdom",
    setupFiles: ["./src/test-setup.ts"],
    include: ["src/**/*.test.ts"],
  },
});