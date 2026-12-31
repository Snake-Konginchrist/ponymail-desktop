import { readdirSync, readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

const catalog: {
  name: string;
  domains: string[];
  servers: Record<string, string | number | boolean>;
}[] = readdirSync("config/providers", { recursive: true, encoding: "utf8" })
  .filter((file) => file.endsWith(".json"))
  .flatMap(
    (file) =>
      JSON.parse(readFileSync("config/providers/" + file, "utf8")).providers,
  );

// 配置文件可能由贡献者直接修改，提前发现重复项和不合理的服务器设置。
test("服务商配置完整且没有重复", () => {
  const names = catalog.map((p) => p.name);
  const domains = catalog.flatMap((p) => p.domains);
  expect(new Set(names).size).toBe(names.length);
  expect(new Set(domains).size).toBe(domains.length);
  for (const { servers } of catalog) {
    for (const protocol of ["imap", "smtp"]) {
      expect(servers[`${protocol}Host`]).toMatch(/^[a-z0-9-]+(\.[a-z0-9-]+)+$/);
      const tls = servers[`${protocol}Tls`];
      // 少数学校的发信服务器使用 994，同样是隐式 TLS。
      const implicit = protocol === "imap" ? [993] : [465, 994];
      const starttls = protocol === "imap" ? [143] : [587];
      expect(tls ? implicit : starttls).toContain(servers[`${protocol}Port`]);
    }
  }
});

test("手动配置优先，识别域名不应静默改动字段", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "添加邮箱" })).toBeVisible();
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
  // 服务器默认收起，展开后可以手动填写。
  await page.getByText("服务器和登录名").click();
  await page.locator("[name=smtpPort]").fill("587");
  await page.getByText("补全空白项").click();
  await expect(page.locator("[name=imapHost]")).toHaveValue(
    "imap.shanghaitech.edu.cn",
  );
  await expect(page.locator("[name=imapPort]")).toHaveValue("993");
  await expect(page.locator("[name=smtpPort]")).toHaveValue("587");
  await page.locator("[name=email]").fill("person@example.org");
  await expect(page.getByText("补全空白项")).toHaveCount(0);
  // 企业邮箱无法从域名判断，由用户选择服务商；之后仍可手动修改。
  const provider = page.getByLabel("邮箱服务商");
  await expect(provider).toHaveValue("");
  for (const { name, servers } of catalog) {
    await provider.selectOption(name);
    await expect(provider).toHaveValue(name);
    for (const [key, value] of Object.entries(servers))
      await expect(page.locator(`[name=${key}]`)).toHaveValue(String(value));
  }
  await page.locator("[name=imapHost]").fill("mail.example.org");
  await expect(provider).toHaveValue("");
  // 出错的字段在收起的分组里时，提交后自动展开并定位。
  await page.getByText("服务器和登录名").click();
  await page.locator("[name=imapHost]").evaluate((node) => {
    const field = node as HTMLInputElement;
    const { set } = Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    )!;
    set!.call(field, "");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await page.locator("[name=password]").fill("example");
  await page.getByText("验证并添加").click();
  await expect(page.locator("[name=imapHost]")).toBeFocused();
  await page.locator("[name=imapHost]").fill("mail.example.org");
  // 代理默认关闭；启用后必须填写地址和端口，关闭再打开不丢失内容。
  const proxy = page.getByRole("radiogroup", { name: "代理类型" });
  await expect(proxy.getByLabel("不使用")).toBeChecked();
  await expect(page.locator("[name=proxyHost]")).toBeVisible();
  await expect(page.locator("[name=proxyHost]")).toBeDisabled();
  await proxy.getByLabel("HTTP").check();
  await page.locator("[name=proxyHost]").fill("127.0.0.1");
  await expect(page.locator("[name=proxyPassword]")).toBeDisabled();
  await proxy.getByLabel("不使用").check();
  await proxy.getByLabel("SOCKS5").check();
  await expect(page.locator("[name=proxyHost]")).toHaveValue("127.0.0.1");
  await page.locator("[name=password]").fill("example");
  await page.getByText("验证并添加").click();
  await expect(page.getByRole("alert")).toContainText("代理端口");
  await expect(page.locator("[name=proxyPort]")).toBeFocused();
  await page.getByText("验证并添加").click();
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
  await expect(page.locator(".row .tile")).toHaveCount(2);
  await page.getByRole("button", { name: "多选" }).click();
  await page.getByLabel("全选").check();
  await expect(page.getByText("已选中 2 封邮件")).toBeVisible();
  await page.getByTitle("星标", { exact: true }).click();
  await expect(page.locator(".row svg")).toHaveCount(2);
  await expect(page.getByLabel("全选")).toHaveCount(0);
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

test("每个账户保存自己的代理，密码单独提交且不回显", async ({ page }) => {
  await page.addInitScript(() => {
    const calls: unknown[] = [];
    const account = (id: string, proxy: object) => ({
      id,
      email: id + "@example.org",
      login: id,
      name: "",
      color: "#147aff",
      signature: "",
      imapHost: "imap.example.org",
      imapPort: 993,
      imapTls: true,
      smtpHost: "smtp.example.org",
      smtpPort: 465,
      smtpTls: true,
      proxy,
    });
    const off = {
      enabled: false,
      kind: "socks5",
      host: "",
      port: 0,
      user: "",
      smtp: true,
    };
    const on = {
      enabled: true,
      kind: "http",
      host: "p",
      port: 80,
      user: "u",
      smtp: true,
    };
    Object.assign(window, {
      calls,
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (cmd: string, args: unknown) => {
          if (cmd === "accounts") return [account("a", on), account("b", off)];
          if (cmd === "save_account") calls.push(args);
          if (cmd === "watch_inbox") return new Promise(() => {});
          return cmd === "load_draft" ? null : [];
        },
      },
    });
  });
  await page.goto("/");
  await page.getByText("设置").click();
  await page.getByLabel("编辑 b@example.org").click();
  await expect(page.getByLabel("不使用")).toBeChecked();
  await page.getByLabel("SOCKS5").check();
  await page.locator("[name=proxyHost]").fill("127.0.0.1");
  await page.locator("[name=proxyPort]").fill("1080");
  await page.locator("[name=proxyUser]").fill("me");
  await expect(page.locator("[name=proxySmtp]")).toBeChecked();
  await page.getByText("发信也使用这个代理").click();
  await page.keyboard.press("Enter");
  await expect(page.getByText("请输入代理密码。")).toBeVisible();
  await page.locator("[name=proxyPassword]").fill("example");
  await page.keyboard.press("Enter");
  await expect
    .poll(() => page.evaluate(() => (window as any).calls))
    .toMatchObject([
      {
        account: {
          id: "b",
          proxy: {
            enabled: true,
            kind: "socks5",
            host: "127.0.0.1",
            port: 1080,
            user: "me",
            smtp: false,
          },
        },
        password: "",
        proxyPassword: "example",
      },
    ]);
});
