import { expect, test, type Page } from "@playwright/test";

async function open(
  page: Page,
  version: string | null,
  failure = "",
  installError = "正在发送邮件，请稍后再更新",
) {
  await page.addInitScript(
    ([version, failure, installError]) => {
      const calls: string[] = [];
      Object.assign(window, {
        calls,
        isTauri: true,
        __TAURI_INTERNALS__: {
          invoke: async (cmd: string) => {
            calls.push(cmd);
            if (cmd === "accounts")
              return [{ id: "a", email: "a@example.org", color: "#147aff" }];
            if (cmd === "watch_inbox") return new Promise(() => {});
            if (cmd === "plugin:app|version") return "0.1.0";
            if (cmd === "check_update") {
              if (failure) throw failure;
              return version;
            }
            if (cmd === "install_update") {
              if (installError) throw installError;
              return;
            }
            return cmd === "load_draft" ? null : [];
          },
        },
      });
    },
    [version, failure, installError] as const,
  );
  await page.goto("/");
}

test("有新版本时提示用户，由用户决定是否安装", async ({ page }) => {
  await open(page, "0.2.0");
  const notice = page.locator(".update");
  await expect(notice).toContainText("Pony Mail 0.2.0 可以更新了");
  const calls = await page.evaluate(() => (window as any).calls);
  expect(calls).not.toContain("install_update");
  await notice.getByRole("button", { name: "更新并重启" }).click();
  await expect(notice).toContainText("正在发送邮件，请稍后再更新");
  await notice.getByRole("button", { name: "稍后" }).click();
  await expect(notice).toHaveCount(0);

  // 点过“稍后”，仍可从设置里更新。
  await page.getByRole("button", { name: "设置", exact: true }).click();
  await expect(page.getByText("版本 0.1.0")).toBeVisible();
  await page.getByRole("button", { name: "检查更新" }).click();
  await expect(
    page
      .locator(".pm-settings-row")
      .getByRole("button", { name: "更新并重启" }),
  ).toBeVisible();
});

test("自动检查失败时不打扰，手动检查才显示原因", async ({ page }) => {
  await open(page, null, "无法检查更新，请稍后再试");
  await page.getByRole("button", { name: "设置", exact: true }).click();
  await expect(page.getByText("无法检查更新")).toHaveCount(0);
  await page.getByRole("button", { name: "检查更新" }).click();
  await expect(page.getByText("无法检查更新，请稍后再试")).toBeVisible();
});

test("验签失败后必须重新检查", async ({ page }) => {
  const error = "更新包签名或版本校验失败，已取消安装";
  await open(page, "0.2.0", "", error);
  const notice = page.locator(".update");
  await notice.getByText("更新并重启").click();
  await expect(notice).toContainText(error);
  await expect(notice.getByText("更新并重启")).toHaveCount(0);
  await notice.getByText("检查更新").click();
  await expect(notice.getByText("更新并重启")).toBeEnabled();
  expect(
    await page.evaluate(() =>
      (window as any).calls.filter((c: string) => c.endsWith("_update")),
    ),
  ).toEqual(["check_update", "install_update", "check_update"]);
});

test("安装成功但没有退出时提示手动重启，不重复安装", async ({ page }) => {
  await page.clock.install();
  await open(page, "0.2.0", "", "");
  const notice = page.locator(".update");
  const button = notice.getByText("更新并重启");
  await button.click();
  await expect(button).toBeDisabled();
  await page.clock.fastForward(11000);
  await expect(notice).toContainText("更新已安装，请手动重启应用");
  await expect(button).toHaveCount(0);
});
