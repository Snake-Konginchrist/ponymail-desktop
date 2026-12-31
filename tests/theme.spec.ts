import { expect, test } from "@playwright/test";

// 读取元素最终显示的底色：自身透明时沿父元素向上找。
function painted(node: Element) {
  for (let at: Element | null = node; at; at = at.parentElement) {
    const color = getComputedStyle(at).backgroundColor;
    if (color !== "rgba(0, 0, 0, 0)") return color;
  }
  return "";
}

for (const theme of ["light", "dark"] as const)
  test(`主窗口各区域底色一致，${theme}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await page.addInitScript(() => {
      Object.assign(window, {
        isTauri: true,
        __TAURI_INTERNALS__: {
          invoke: async (cmd: string) => {
            if (cmd === "accounts")
              return [{ id: "a", email: "a@example.org", color: "#147aff" }];
            if (cmd === "watch_inbox") return new Promise(() => {});
            if (cmd === "sync")
              return [{ id: 1, accountId: "a", sender: "a", subject: "信件" }];
            if (cmd === "detail")
              return { files: [], text: "", html: "<p>正文</p>", replyTo: "" };
            return cmd === "load_draft" ? null : [];
          },
        },
      });
    });
    await page.goto("/");
    await page.getByText("信件").click();
    const body = page.frameLocator("iframe");
    await expect(body.getByText("正文")).toBeVisible();
    const colors = new Set<string>();
    for (const area of [".sidebar", ".messages", ".reading"])
      colors.add(await page.locator(area).evaluate(painted));
    colors.add(
      await body
        .locator("html")
        .evaluate((node) => getComputedStyle(node).backgroundColor),
    );
    expect([...colors]).toEqual([
      theme === "dark" ? "rgb(26, 32, 41)" : "rgb(255, 255, 255)",
    ]);
  });

test("当前账户有底色，窄窗口里地址完整，语言可以切换", async ({ page }) => {
  await page.setViewportSize({ width: 860, height: 580 });
  await page.addInitScript(() => {
    const account = (id: string) => ({
      id,
      email: `${id}@dearpony.me`,
      color: "#147aff",
      proxy: { enabled: true, kind: "http", host: "127.0.0.1", port: 1080 },
    });
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (cmd: string) => {
          if (cmd === "accounts")
            return [account("twilightsparkle"), account("princesscelestia")];
          if (cmd === "watch_inbox") return new Promise(() => {});
          return cmd === "load_draft" ? null : [];
        },
      },
    });
  });
  await page.goto("/");
  await page.locator(".account button").first().click();
  const rows = page.locator(".account");
  await page.mouse.move(700, 400);
  expect(await rows.nth(0).evaluate(painted)).not.toBe(
    await rows.nth(1).evaluate(painted),
  );
  for (const address of await page.locator(".address").all())
    expect(
      await address.evaluate(
        (node) =>
          node.scrollWidth <= node.clientWidth &&
          getComputedStyle(node).textOverflow !== "ellipsis",
      ),
    ).toBe(true);

  await page.getByRole("button", { name: "设置", exact: true }).click();
  await page.getByLabel("语言").selectOption("en");
  await expect(page.getByLabel("Language")).toBeVisible();
  await page.reload();
  await expect(page.getByRole("button", { name: "New message" })).toBeVisible();
});
