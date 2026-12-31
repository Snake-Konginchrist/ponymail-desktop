import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "tests",
  workers: 1,
  use: {
    baseURL: "http://127.0.0.1:14970",
    viewport: { width: 1230, height: 806 },
  },
  webServer: {
    command:
      "pnpm exec vite preview --host 127.0.0.1 --port 14970 --strictPort",
    url: "http://127.0.0.1:14970",
  },
});
