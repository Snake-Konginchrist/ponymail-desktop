import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "tests",
  workers: 1,
  use: {
    baseURL: "http://127.0.0.1:14970",
    viewport: { width: 1230, height: 806 },
    // 测试按中文界面查找文字，不受运行环境的系统语言影响。
    locale: "zh-CN",
  },
  webServer: {
    command:
      "pnpm exec vite preview --host 127.0.0.1 --port 14970 --strictPort",
    url: "http://127.0.0.1:14970",
  },
});
