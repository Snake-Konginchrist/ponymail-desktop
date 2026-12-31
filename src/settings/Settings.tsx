import { useId, useLayoutEffect, useRef, useState } from "react";
import { ChevronLeft, CircleAlert, LoaderCircle, X } from "lucide-react";
import type { Account } from "../models";
import AccountForm from "./AccountForm";
import Preferences from "./Preferences";
import "./settings.css";
import "./preferences.css";
import "./form.css";

export interface SettingsProps {
  accounts: Account[];
  firstRun: boolean;
  onClose: () => void;
  onSave: (
    account: Account,
    password: string,
    proxyPassword: string,
  ) => Promise<void>;
  onRemove: (account: Account) => Promise<void>;
  onClear: () => Promise<void>;
  theme: string;
  onTheme: (theme: string) => void;
  notifications: boolean;
  onNotifications: (enabled: boolean) => void;
}

// 一个原生模态窗口承载所有页面，避免在 WebView 中叠加浏览器确认框。
// 编辑期间保留打开时的账户快照，后台刷新列表不会重置草稿或密码。
type Page =
  | { kind: "main" }
  | { kind: "form"; original?: Account }
  | { kind: "remove"; account: Account }
  | { kind: "clear" };

export default function Settings(props: SettingsProps) {
  const { firstRun, onClose } = props;
  const [page, setPage] = useState<Page>({ kind: firstRun ? "form" : "main" });
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  const formId = useId();
  const isForm = page.kind === "form";
  const confirming = page.kind === "remove" || page.kind === "clear";
  const title = isForm
    ? page.original
      ? "编辑账户"
      : "添加账户"
    : page.kind === "remove"
      ? "移除账户"
      : page.kind === "clear"
        ? "清除本地缓存"
        : "设置";

  // showModal 原生处理焦点范围、背景不可交互及关闭后的焦点恢复。
  // 清理时同步 close，兼容开发模式下 React 重复挂载副作用。
  useLayoutEffect(() => {
    const node = dialog.current!;
    node.showModal();
    return () => node.close();
  }, []);

  useLayoutEffect(() => {
    const node = dialog.current!;
    node.querySelector<HTMLElement>("[data-initial]")?.focus();
    node.querySelector(".pm-settings-body")?.scrollTo(0, 0);
  }, [page]);

  function navigate(next: Page, message = "") {
    setError("");
    setNotice(message);
    setPage(next);
  }

  function back() {
    if (busy) return;
    if (page.kind === "main" || firstRun) onClose();
    else navigate({ kind: "main" });
  }

  // 成功才切页。Tauri 的拒绝值通常是字符串，也兼容 JS 层抛出的 Error。
  async function run(action: () => Promise<void>, message: string) {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      await action();
      if (firstRun) onClose();
      else navigate({ kind: "main" }, message);
    } catch (reason) {
      const detail = reason instanceof Error ? reason.message : reason;
      setError(
        typeof detail === "string" && detail.trim()
          ? detail
          : "操作失败，请稍后重试。",
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <dialog
      className="pm-settings"
      ref={dialog}
      aria-labelledby={titleId}
      aria-busy={busy}
      onCancel={(event) => {
        event.preventDefault();
        back();
      }}
      onKeyDown={(event) => {
        event.stopPropagation();
        // 部分 WebView 在未获得用户激活时发出不可取消的 cancel。
        // 在默认关闭动作前接管 Esc，但保留输入法取消候选的键盘操作。
        if (event.key === "Escape" && !event.nativeEvent.isComposing) {
          event.preventDefault();
          if (!event.repeat) back();
        }
      }}
    >
      <header className="pm-settings-header">
        {!firstRun && page.kind !== "main" && (
          <button
            className="pm-settings-icon"
            aria-label="返回设置"
            onClick={back}
            disabled={busy}
          >
            <ChevronLeft />
          </button>
        )}
        <h2 id={titleId}>{title}</h2>
        <button
          className="pm-settings-icon"
          aria-label="关闭设置"
          disabled={busy}
          onClick={onClose}
        >
          <X />
        </button>
      </header>

      <div className="pm-settings-body" key={page.kind}>
        {page.kind === "main" && (
          <Preferences
            {...props}
            edit={(original) => navigate({ kind: "form", original })}
            remove={(account) => navigate({ kind: "remove", account })}
            clear={() => navigate({ kind: "clear" })}
          />
        )}
        {isForm && (
          <AccountForm
            id={formId}
            original={page.original}
            accounts={props.accounts}
            busy={busy}
            setError={setError}
            save={(account, password, proxyPassword) =>
              run(
                () => props.onSave(account, password, proxyPassword),
                page.original ? "账户已保存" : "账户已添加",
              )
            }
          />
        )}
        {confirming && (
          <p className="pm-settings-confirm">
            {page.kind === "remove" ? (
              <>
                确认从此设备移除 <strong>{page.account.email}</strong>
                ？移除后需要重新添加才能使用。
              </>
            ) : (
              "确认清除本地邮件缓存？下次查看邮件时需要重新下载。"
            )}
          </p>
        )}
      </div>

      {error && (
        <div className="pm-settings-error" role="alert">
          <CircleAlert />
          {error}
        </div>
      )}
      <footer className="pm-settings-footer">
        {notice && <span role="status">{notice}</span>}
        <button
          data-initial={confirming || undefined}
          disabled={busy}
          onClick={back}
          className={
            page.kind === "main"
              ? "pm-settings-primary"
              : "pm-settings-secondary"
          }
        >
          {page.kind === "main" ? "完成" : "取消"}
        </button>
        {isForm && (
          <button
            type="submit"
            form={formId}
            className="pm-settings-primary"
            disabled={busy}
          >
            {busy && <LoaderCircle className="pm-settings-spin" />}
            {busy ? "正在保存" : page.original ? "保存更改" : "添加账户"}
          </button>
        )}
        {confirming && (
          <button
            className="pm-settings-danger"
            disabled={busy}
            onClick={() =>
              page.kind === "remove"
                ? run(() => props.onRemove(page.account), "账户已移除")
                : run(props.onClear, "本地缓存已清除")
            }
          >
            {busy ? "处理中" : page.kind === "remove" ? "确认移除" : "确认清除"}
          </button>
        )}
      </footer>
    </dialog>
  );
}
