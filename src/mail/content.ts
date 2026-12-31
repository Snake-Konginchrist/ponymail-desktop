import DOMPurify from "dompurify";
import type { Palette } from "../theme";

// 远程邮件是非可信输入。仅保留静态排版和网页链接，禁止表单、脚本以及主窗口权限。
const rules = {
  USE_PROFILES: { html: true },
  FORBID_TAGS: [
    "style",
    "form",
    "input",
    "video",
    "audio",
    "source",
    "button",
    "template",
    "link",
    "meta",
  ],
  FORBID_ATTR: [
    "srcset",
    "background",
    "action",
    "formaction",
    "style",
    "id",
    "name",
  ],
  // DOMPurify 默认会去掉 cid 地址，保留它才能识别内嵌图片。最终地址仍由下面逐个核对。
  ALLOWED_URI_REGEXP: /^(?:https?:|mailto:|cid:|data:image\/|\/\/)/i,
};

function parse(value: string | null) {
  const text = (value ?? "").trim();
  try {
    return new URL(text.startsWith("//") ? "https:" + text : text);
  } catch {
    return null;
  }
}

/** 邮件没有自己的网址，相对地址无从解析，一律视为无效。 */
export function webLink(value: string | null) {
  const url = parse(value);
  return url && /^(https?|mailto):$/.test(url.protocol) ? url.href : "";
}

function picture(value: string | null, inline: Record<string, string>) {
  const url = parse(value);
  if (!url) return "";
  if (url.protocol === "cid:") {
    try {
      return inline[decodeURIComponent(url.pathname)] ?? "";
    } catch {
      return "";
    }
  }
  if (url.protocol === "data:") return url.href;
  // 应用只允许加密加载图片，旧邮件里的 http 地址改用 https 尝试。
  return url.protocol === "https:" || url.protocol === "http:"
    ? url.href.replace(/^http:/, "https:")
    : "";
}

/**
 * 净化时已去掉邮件自带的颜色，正文统一使用当前主题，深色下也不会出现看不清的文字。
 * inline 为空表示图片保持隐藏，此时生成的文档里没有任何图片地址。
 */
export function render(
  source: string,
  inline: Record<string, string> | null,
  { scheme, base, ink, link }: Palette,
) {
  // DOMParser 生成的文档不会加载资源，处理期间也不会触发追踪图片。
  const doc = new DOMParser().parseFromString(
    DOMPurify.sanitize(source, rules),
    "text/html",
  );
  for (const node of doc.querySelectorAll("[href]")) {
    const url = webLink(node.getAttribute("href"));
    node.removeAttribute("href");
    if (!url) continue;
    node.setAttribute("href", url);
    // 原生端拦截新窗口请求并交给系统浏览器。悬停时显示真实地址，便于识别伪装链接。
    node.setAttribute("target", "_blank");
    node.setAttribute("rel", "noopener noreferrer");
    node.setAttribute("title", url);
  }
  const images = [...doc.querySelectorAll("img")];
  const sources = images.map((node) => node.getAttribute("src") ?? "");
  for (const node of images) {
    const url = inline && picture(node.getAttribute("src"), inline);
    if (url) node.setAttribute("src", url);
    // 图片常是链接的唯一内容，保留替代文字才能看到并点击。
    else node.replaceWith(node.alt);
  }
  const policy = inline ? "img-src https: data:; " : "";
  return {
    images: sources.some((src) => parse(src)),
    embedded: sources.some((src) => /^\s*cid:/i.test(src)),
    html:
      `<!doctype html><meta http-equiv="Content-Security-Policy" content="default-src 'none'; ${policy}style-src 'unsafe-inline'">` +
      '<meta name="referrer" content="no-referrer">' +
      `<style>:root{color-scheme:${scheme};background:${base}}body{font:15px/1.85 -apple-system,"Segoe UI","PingFang SC","Microsoft YaHei",sans-serif;overflow-wrap:anywhere;color:${ink};margin:0}a{color:${link}}` +
      "table{max-width:100%}img{max-width:100%;height:auto}pre{white-space:pre-wrap}</style>" +
      doc.body.innerHTML,
  };
}

/** 把纯文本拆成普通文字和网址。句末标点通常不属于网址，成对的括号除外。 */
export function splitLinks(text: string) {
  const parts: { text: string; url?: string }[] = [];
  let position = 0;
  for (const match of text.matchAll(
    /https?:\/\/[^\s<>"'，。；：、！？（）《》【】「」]+/gi,
  )) {
    let raw = match[0].replace(/[.,;:!?*_]+$/, "");
    while (/[)\]]$/.test(raw)) {
      const [open, close] = raw.endsWith(")") ? ["(", ")"] : ["[", "]"];
      if (raw.split(open).length >= raw.split(close).length) break;
      raw = raw.slice(0, -1).replace(/[.,;:!?*_]+$/, "");
    }
    const url = webLink(raw);
    if (!url) continue;
    parts.push({ text: text.slice(position, match.index) });
    parts.push({ text: raw, url });
    position = match.index + raw.length;
  }
  parts.push({ text: text.slice(position) });
  return parts;
}
