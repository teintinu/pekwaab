import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  testMatch: "**/*.e2e.ts",
  timeout: 30_000,
  use: { baseURL: "http://127.0.0.1:4176", viewport: { width: 390, height: 780 } },
  webServer: {
    command:
      "VITE_FLAG_MAP=1 bun run build && bun run preview -- --host 127.0.0.1 --port 4176 --strictPort",
    url: "http://127.0.0.1:4176",
    reuseExistingServer: true,
  },
});
