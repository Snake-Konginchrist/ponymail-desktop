import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

const pixel =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGMQqfoPAAIzAY42gqhVAAAAAElFTkSuQmCC";
const csp = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")).app
  .security.csp;
const html = `
  <a href="https://example.org/verify?a=1&amp;b=2">验证邮箱</a>
  <a href="javascript:alert(1)">脚本</a><a href="file:///etc/passwd">文件</a>
  <a href="/relative">相对</a><a href="https://example.org/pic"><img alt="图片链接"
  src="http://images.example.org/remote.png" onerror="alert(1)"></a>
  <img alt="内嵌" src="cid:logo%40x"><img alt="缺失" src="cid:none@x">
  <img alt="本机" src="file:///etc/passwd">
  <p style="background:url(https://images.example.org/style.png)">段落</p>`;

test("链接交给新窗口打开，图片只在用户选择后加载", async ({
  page,
  context,
}) => {
  const requests: { url: string; referer?: string }[] = [];
  await context.route(/^https:/, (route) => {
    const request = route.request();
    requests.push({ url: request.url(), referer: request.headers().referer });
    return request.url().includes("remote.png")
      ? route.fulfill({
          contentType: "image/png",
          body: Buffer.from(pixel, "base64"),
        })
      : route.fulfill({ contentType: "text/html", body: "opened" });
  });
  // 预览服务器没有应用的内容安全策略，这里补上，正文文档会继承它。
  await page.route("http://127.0.0.1:14970/", async (route) => {
    const response = await route.fetch();
    await route.fulfill({
      response,
      headers: { ...response.headers(), "content-security-policy": csp },
    });
  });
  await page.addInitScript(
    ({ html, pixel }) => {
      const mail = { sender: "a", accountId: "a", attachments: 0, date: 1 };
      Object.assign(window, {
        isTauri: true,
        __TAURI_INTERNALS__: {
          invoke: async (cmd: string, args: Record<string, unknown>) => {
            if (cmd === "accounts")
              return [{ id: "a", email: "a@example.org", color: "#147aff" }];
            if (cmd === "watch_inbox") return false;
            if (cmd === "load_draft") return null;
            if (cmd === "images")
              return { "logo@x": "data:image/png;base64," + pixel };
            if (cmd === "sync")
              return [
                { ...mail, id: 1, subject: "网页信" },
                { ...mail, id: 2, subject: "文字信" },
              ];
            if (cmd === "detail")
              return args.id === 1
                ? { files: [], text: "plain", html, replyTo: "" }
                : {
                    files: [],
                    text: "打开 https://example.org/a_(b)。或(https://example.org/c), 完",
                    html: "",
                    replyTo: "",
                  };
            return [];
          },
        },
      });
    },
    { html, pixel },
  );
  await page.goto("/");
  await page.getByText("网页信").click();
  const body = page.frameLocator("iframe");
  await expect(body.getByText("段落")).toBeVisible();

  // 默认隐藏图片：既没有图片元素，也没有任何网络请求，替代文字仍可点击。
  await expect(body.locator("img")).toHaveCount(0);
  await expect(body.getByRole("link")).toHaveText(["验证邮箱", "图片链接"]);
  expect(requests).toEqual([]);
  const link = body.getByRole("link", { name: "验证邮箱" });
  await expect(link).toHaveAttribute(
    "title",
    "https://example.org/verify?a=1&b=2",
  );
  const popup = context.waitForEvent("page");
  await link.click();
  await expect(await popup).toHaveURL("https://example.org/verify?a=1&b=2");
  await (await popup).close();
  await expect(page).toHaveURL("http://127.0.0.1:14970/");

  requests.length = 0;
  await page.getByRole("button", { name: "显示图片" }).click();
  const images = body.locator("img");
  await expect(images).toHaveCount(2);
  for (const image of await images.all())
    await expect
      .poll(() => image.evaluate((node: HTMLImageElement) => node.naturalWidth))
      .toBe(1);
  expect(requests).toEqual([
    { url: "https://images.example.org/remote.png", referer: undefined },
  ]);
  await page.getByRole("button", { name: "隐藏图片" }).click();
  await expect(images).toHaveCount(0);

  // 换一封再回来，图片恢复隐藏。纯文本里的网址同样可以点击。
  await page.getByRole("button", { name: "显示图片" }).click();
  await expect(images).toHaveCount(2);
  await page.getByText("文字信").click();
  const links = page.locator(".plain a");
  await expect(links).toHaveText([
    "https://example.org/a_(b)",
    "https://example.org/c",
  ]);
  await expect(page.locator(".plain")).toHaveText(
    "打开 https://example.org/a_(b)。或(https://example.org/c), 完",
  );
  await page.getByText("网页信").click();
  await expect(body.getByText("段落")).toBeVisible();
  await expect(images).toHaveCount(0);
});
