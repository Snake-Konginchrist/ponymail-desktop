import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { Bold, Italic, Link2, ListOrdered, Signature } from "lucide-react";
import type { Draft } from "../models";
import { bodyFromHtml, cleanHtml, textHtml } from "./content";
import LinkDialog from "./LinkDialog";
import BulletList from "./BulletList";
import { t } from "../i18n";

interface Props {
  html: string;
  signature: string;
  signed: boolean;
  edit: (patch: Partial<Draft>, signed?: boolean) => void;
}

// i18n: "加粗", "斜体", "项目列表", "编号列表"
const tools = [
  ["bold", "加粗", Bold],
  ["italic", "斜体", Italic],
  ["insertUnorderedList", "项目列表", BulletList],
  ["insertOrderedList", "编号列表", ListOrdered],
] as const;

export default function Editor({ html, signature, signed, edit }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const original = useRef(html);
  const previous = useRef(html);
  const cursor = useRef<Range | null>(null);
  const [active, setActive] = useState<string[]>([]);
  const [link, setLink] = useState<string | null>(null);

  useLayoutEffect(() => {
    // 仅挂载时装载已净化的草稿，不让 React 在每次输入后重写 DOM，
    // 否则中文合成输入、光标与系统撤销栈都会被打断。
    box.current!.innerHTML = original.current;
  }, []);

  function remember() {
    const selection = window.getSelection();
    if (!selection?.rangeCount) return;
    const range = selection.getRangeAt(0);
    if (!box.current?.contains(range.commonAncestorContainer)) return;
    cursor.current = range.cloneRange();
    setActive(
      tools
        .map(([name]) => name)
        .filter((name) => document.queryCommandState(name)),
    );
  }

  useEffect(() => {
    document.addEventListener("selectionchange", remember);
    return () => document.removeEventListener("selectionchange", remember);
  }, []);

  function focusRange() {
    const editor = box.current!;
    let range = cursor.current;
    if (!range || !editor.contains(range.commonAncestorContainer)) {
      range = document.createRange();
      range.selectNodeContents(editor);
      range.collapse(false);
    }
    editor.focus();
    const selection = window.getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
    return range;
  }

  function sync() {
    // 部分 WebView 在 execCommand 内同步触发 input，避免同一份长正文清理两次。
    const markup = box.current!.innerHTML;
    if (markup !== previous.current) {
      previous.current = markup;
      edit(bodyFromHtml(markup));
    }
    remember();
  }

  // 使用 WebView 内建编辑命令，让格式化与粘贴也能用系统撤销。
  // 光标处的“下一字加粗”可能不触发 input，命令完成后主动刷新按钮状态。
  function command(name: string, value?: string) {
    focusRange();
    document.execCommand("styleWithCSS", false, "false");
    document.execCommand(name, false, value);
    sync();
  }

  function openLink() {
    remember();
    const range = focusRange();
    const node = range.commonAncestorContainer;
    const anchor = (
      node instanceof Element ? node : node.parentElement
    )?.closest("a");
    if (anchor) range.selectNodeContents(anchor);
    cursor.current = range.cloneRange();
    setLink(anchor?.href ?? "");
  }

  function finishLink(href?: string) {
    // 先卸掉上层模态的焦点约束，才能在下层恢复原选区。
    flushSync(() => setLink(null));
    const range = focusRange();
    if (href === undefined) return;
    if (!href) command("unlink");
    // 自动显示网址时同步更新可见文字；用户自己选中的链接标题则保持不变。
    else if (range.collapsed || (link && range.toString() === link)) {
      const anchor = document.createElement("a");
      anchor.href = href;
      anchor.textContent = href;
      command("insertHTML", anchor.outerHTML);
    } else command("createLink", href);
  }

  return (
    <section className="compose-body" aria-label={t("正文编辑器")}>
      <div
        className="compose-format"
        role="group"
        aria-label={t("正文格式")}
        onMouseDown={(event) => event.preventDefault()}
      >
        {tools.map(([name, label, Icon]) => (
          <button
            key={name}
            type="button"
            title={t(label)}
            aria-label={t(label)}
            aria-pressed={active.includes(name)}
            onClick={() => command(name)}
          >
            <Icon size={17} />
          </button>
        ))}
        <button
          type="button"
          title={t("插入链接")}
          aria-label={t("插入链接")}
          onClick={openLink}
        >
          <Link2 size={17} />
        </button>
        {signature && (
          <button
            type="button"
            className="compose-sign-toggle"
            aria-pressed={signed}
            title={signed ? t("移除账号签名") : t("添加账号签名")}
            onClick={() => edit({}, !signed)}
          >
            <Signature size={16} />
            {t("签名")}
          </button>
        )}
      </div>
      <div
        ref={box}
        role="textbox"
        aria-label={t("邮件正文")}
        data-placeholder={t("撰写邮件正文…")}
        aria-multiline="true"
        className="compose-editor"
        contentEditable
        onInput={sync}
        onClick={(event) => event.preventDefault()}
        onDragOver={(event) => event.preventDefault()}
        onDrop={(event) => event.preventDefault()}
        onKeyDown={(event) => {
          if (
            (event.metaKey || event.ctrlKey) &&
            event.key.toLowerCase() === "k"
          ) {
            event.preventDefault();
            openLink();
          }
        }}
        onPaste={(event) => {
          event.preventDefault();
          remember();
          const data = event.clipboardData;
          const safe =
            cleanHtml(data.getData("text/html")) ||
            textHtml(data.getData("text/plain"));
          if (safe) command("insertHTML", safe);
        }}
      />
      {signed && signature && (
        <div className="compose-signature">{signature}</div>
      )}
      {link !== null && (
        <LinkDialog
          url={link}
          onApply={finishLink}
          onCancel={() => finishLink()}
        />
      )}
    </section>
  );
}
