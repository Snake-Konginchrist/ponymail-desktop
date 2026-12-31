import { expect, test } from "@playwright/test";

test("手动配置优先，识别域名不应静默改动字段", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText("连接你的邮箱")).toBeVisible();
  for (const width of [1230, 860]) {
    await page.setViewportSize({ width, height: width === 860 ? 580 : 806 });
    const form = page.locator("#connect");
    await expect(form.locator("[name=imapHost]")).toHaveValue("");
    expect(
      await form.evaluate((node) => node.scrollWidth - node.clientWidth),
    ).toBeLessThanOrEqual(1);
  }
  await page.locator("[name=email]").fill("student@shanghaitech.edu.cn");
  await expect(page.locator("[name=imapHost]")).toHaveValue("");
  await page.locator("[name=smtpPort]").fill("587");
  await page.getByText("补全空白项").click();
  await expect(page.locator("[name=imapHost]")).toHaveValue(
    "imap.shanghaitech.edu.cn",
  );
  await expect(page.locator("[name=imapPort]")).toHaveValue("993");
  await expect(page.locator("[name=smtpPort]")).toHaveValue("587");
  await page.locator("[name=email]").fill("person@example.org");
  await expect(page.getByText("补全空白项")).toBeDisabled();
  await page.getByText("验证并添加邮箱").click();
  await expect(page.getByRole("alert")).toBeVisible();
});

// 用测试进程内的 IPC 替身覆盖两账户、草稿恢复和批量操作，测试数据不打入应用。
test("跨账户阅读、星标、草稿和搜索", async ({ page }) => {
  await page.addInitScript(() => {
    const accounts = ["a", "b"].map((id) => ({
      id,
      email: id + "@example.org",
      signature: "",
      color: "#147aff",
    }));
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (cmd: string, args: Record<string, unknown>) => {
          if (cmd === "accounts") return accounts;
          if (cmd === "watch_inbox") return false;
          if (cmd === "save_draft") {
            localStorage.setItem("draft", JSON.stringify(args.draft));
            return;
          }
          if (cmd === "load_draft")
            return JSON.parse(localStorage.getItem("draft") || "null");
          if (cmd === "send") throw Error("服务器拒绝投递");
          if (cmd === "folders")
            return [
              { path: "INBOX", name: "INBOX", kind: "inbox", unread: 3 },
              { path: "Bin", name: "Bin", kind: "trash", unread: 0 },
            ];
          if (cmd === "cached" || cmd === "jobs") return [];
          if (cmd === "sync")
            return args.query
              ? []
              : [
                  {
                    id: args.id === "a" ? 1 : 2,
                    sender: String(args.id),
                    subject: "subject " + args.id,
                    accountId: args.id,
                    read: false,
                    starred: false,
                    attachments: 0,
                    date: 123,
                  },
                ];
          if (cmd === "detail")
            return {
              files: [],
              text: "letter",
              html: "<p>letter</p><script>alert(1)</script>",
              replyTo: "sender@example.org",
            };
          if (cmd === "apply") return null;
          throw new Error(cmd);
        },
      },
    });
  });
  await page.goto("/");
  await expect(page.locator(".row")).toHaveCount(2);
  await page.locator(".row button").first().click();
  const body = page.frameLocator("iframe");
  await expect(body.getByText("letter")).toBeVisible();
  await expect(body.locator("script")).toHaveCount(0);
  await page.getByLabel("全选").check();
  await expect(page.getByText("已选中 2 封邮件")).toBeVisible();
  await page.getByTitle("星标", { exact: true }).click();
  await expect(page.locator(".row svg")).toHaveCount(2);
  await page.getByRole("button", { name: "回复", exact: true }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(page.locator('input[value="sender@example.org"]')).toBeVisible();

  await page.getByLabel("邮件正文").fill("重要内容");
  await expect(page.getByText("草稿已保存")).toBeVisible();
  await page.getByRole("button", { name: "发送", exact: true }).click();
  await page.getByText("立即发送").click();
  await expect(page.getByText("服务器拒绝投递")).toBeVisible();
  await expect(page.getByLabel("邮件正文")).toHaveText("重要内容");
  await page.reload();
  await page.getByPlaceholder("搜索主题或发件人").fill("无命中");
  await expect(page.getByText("没有匹配的邮件")).toBeVisible();
  await page.getByText("继续写信").click();
  await expect(page.getByLabel("邮件正文")).toHaveText("重要内容");

  // 侧栏未读数随标记和移动变化，不需要手动刷新。
  await page.getByRole("button", { name: "关闭写信窗口" }).click();
  await page.getByRole("button", { name: "保存并关闭" }).click();
  await page.locator('button[title="a@example.org"]').click();
  const inbox = page.getByRole("button", { name: /^收件箱/ });
  const bin = page.getByRole("button", { name: /^废纸篓/ });
  await expect(inbox).toHaveText("收件箱3");
  await page.locator(".row button").first().click();
  await page.getByTitle("标为已读").click();
  await expect(inbox).toHaveText("收件箱2");
  await page.getByTitle("标为未读").click();
  await expect(inbox).toHaveText("收件箱3");
  await page.getByTitle("移到废纸篓").click();
  await page.getByRole("button", { name: "确认移动" }).click();
  await expect(inbox).toHaveText("收件箱2");
  await expect(bin).toHaveText("废纸篓1");
});
