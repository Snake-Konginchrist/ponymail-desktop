import DOMPurify from "dompurify";
import type { Draft } from "../models";

// 邮件中的链接必须能独立于 WebView 的页面地址解析。禁止本地协议、
// 相对地址和伪装成链接的脚本；编辑器内也不直接打开这些链接。
export function safeLink(raw: string) {
  const value = raw.trim();
  if (!/^(https?:\/\/|mailto:)[^\s]+$/i.test(value)) return "";
  try {
    return new URL(value).href;
  } catch {
    return "";
  }
}

function cleanContainer(source: string) {
  // 白名单同时用于初始草稿、剪贴板及写出边界。禁止样式、远程图片、
  // 任意 data 属性和表单，避免跟踪像素及外部网页样式进入编辑区。
  const fragment = DOMPurify.sanitize(source, {
    RETURN_DOM_FRAGMENT: true,
    ALLOWED_TAGS: [
      "div",
      "p",
      "br",
      "strong",
      "b",
      "i",
      "em",
      "u",
      "s",
      "ul",
      "ol",
      "li",
      "blockquote",
      "a",
      "pre",
      "code",
    ],
    ALLOWED_ATTR: ["href"],
    ALLOW_DATA_ATTR: false,
    ALLOW_ARIA_ATTR: false,
  });
  const box = document.createElement("div");
  if (!fragment) return box;
  fragment.querySelectorAll("a").forEach((link) => {
    const href = safeLink(link.getAttribute("href") ?? "");
    if (href) link.href = href;
    else link.replaceWith(...Array.from(link.childNodes));
  });
  box.append(fragment);
  return box;
}

export function cleanHtml(source: string) {
  const box = cleanContainer(source);
  return box.innerHTML;
}

// 纯文本粘贴、旧草稿与账号签名都按文本转义，不能被误当作标签。
export function textHtml(text: string) {
  const box = document.createElement("div");
  box.textContent = text;
  return box.innerHTML.replace(/\r\n?|\n/g, "<br>");
}

// 不依赖离屏元素的 innerText（它会丢掉段落边界）。同时为纯文本邮件
// 展开链接目标，保留列表的层次顺序以及引用中的换行。
function asText(node: Node): string {
  if (node.nodeType === Node.TEXT_NODE) return node.textContent ?? "";
  if (node.nodeName === "BR") return "\n";
  let result = "";
  let number = 0;
  node.childNodes.forEach((child) => {
    const block = /^(DIV|P|UL|OL|LI|BLOCKQUOTE|PRE)$/.test(child.nodeName);
    if (block && result && !result.endsWith("\n")) result += "\n";
    if (child.nodeName === "LI") {
      result += node.nodeName === "OL" ? String(++number) + ". " : "- ";
    }
    result += asText(child);
    if (block && !result.endsWith("\n")) result += "\n";
  });
  if (node instanceof HTMLAnchorElement && result !== node.href) {
    result += " <" + node.href + ">";
  }
  return result;
}

export function bodyFromHtml(source: string): Pick<Draft, "html" | "text"> {
  // 一次清理生成两个 MIME 正文，不再把刚序列化的 HTML 重新交给浏览器解析。
  const box = cleanContainer(source);
  const text = asText(box)
    .replace(/\u00a0/g, " ")
    .replace(/\n$/, "");
  return text.trim() ? { html: box.innerHTML, text } : { html: "", text: "" };
}

// 签名单独预览，只在发送时拼入正文。草稿字段固定，关闭签名的偏好
// 放在本地 HTML 尾注里；恢复时取出，清理器会移除注释，绝不发给收件人。
const signatureOff = "<!--ponymail:signature-off-->";

export function restore(initial: Draft) {
  const body = bodyFromHtml(initial.html);
  return {
    draft: {
      ...initial,
      ...(body.html
        ? body
        : { text: initial.text, html: textHtml(initial.text) }),
    },
    signed: !initial.html.endsWith(signatureOff),
  };
}

export function forStorage(draft: Draft, signed: boolean): Draft {
  return signed ? draft : { ...draft, html: draft.html + signatureOff };
}

export function withSignature(draft: Draft, signature: string): Draft {
  const { html, text } = draft;
  if (!signature) return draft;
  return {
    ...draft,
    text: (text ? text + "\n\n" : "") + signature,
    html:
      html +
      (html ? "<div><br></div>" : "") +
      "<div>" +
      textHtml(signature) +
      "</div>",
  };
}
