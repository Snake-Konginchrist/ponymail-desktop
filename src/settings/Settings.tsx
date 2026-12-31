import { useId, useLayoutEffect, useRef, useState } from "react";
import { LoaderCircle, OctagonX, X } from "lucide-react";
import { Trans } from "react-i18next";
import AccountTile from "../AccountTile";
import type { Account } from "../models";
import AccountForm from "./AccountForm";
import Navigation from "./Navigation";
import Preferences from "./Preferences";
import { describe, pageFor, type Page, type Target } from "./page";
import { t } from "../i18n";
import "./settings.css";
import "./layout.css";
import "./preferences.css";
import "./form.css";

export interface SettingsProps {
  accounts: Account[];
  target: Target;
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
export default function Settings(props: SettingsProps) {
  const { accounts, onClose } = props;
  const [page, setPage] = useState<Page>(() => pageFor(props.target, accounts));
  // 每次切换都重新建立表单，不同账户之间不会残留草稿或密码。
  const [visit, setVisit] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const [titleId, formId] = [useId(), useId()];
  const original = page.kind === "form" ? page.original : undefined;
  const confirming = page.kind === "remove" || page.kind === "clear";
  const { title, current } = describe(page);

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
  }, [visit]);

  function navigate(next: Page, message = "") {
    setError("");
    setNotice(message);
    setPage(next);
    setVisit((n) => n + 1);
  }

  function back() {
    if (busy) return;
    if (page.kind === "remove")
      navigate({ kind: "form", original: page.account });
    else if (page.kind === "clear") navigate({ kind: "general" });
    else onClose();
  }

  // 成功才切页。Tauri 的拒绝值通常是字符串，也兼容 JS 层抛出的 Error。
  async function run(action: () => Promise<void>, next: Page, message: string) {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      await action();
      navigate(next, message);
    } catch (reason) {
      const detail = reason instanceof Error ? reason.message : reason;
      setError(
        typeof detail === "string" && detail.trim()
          ? t(detail)
          : t("操作失败，请稍后重试。"),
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
      <Navigation
        accounts={accounts}
        current={current}
        busy={busy}
        open={(target) => navigate(pageFor(target, accounts))}
      />
      <section className="pm-settings-page">
        <header className="pm-settings-header">
          {original && <AccountTile account={original} large />}
          <h2 id={titleId}>{title}</h2>
          <button
            className="pm-settings-icon"
            aria-label={t("关闭设置")}
            disabled={busy}
            onClick={onClose}
          >
            <X />
          </button>
        </header>

        <div className="pm-settings-body" key={visit}>
          {page.kind === "general" && (
            <Preferences {...props} clear={() => navigate({ kind: "clear" })} />
          )}
          {page.kind === "form" && (
            <AccountForm
              id={formId}
              original={original}
              accounts={accounts}
              busy={busy}
              setError={setError}
              save={(account, password, proxyPassword) =>
                run(
                  () => props.onSave(account, password, proxyPassword),
                  // 新账户的标识由后端生成，保存后回到通用页，列表里会出现它。
                  original
                    ? { kind: "form", original: account }
                    : { kind: "general" },
                  original ? t("已保存") : t("邮箱已添加"),
                )
              }
            />
          )}
          {original && (
            <button
              className="pm-settings-remove"
              disabled={busy}
              onClick={() => navigate({ kind: "remove", account: original })}
            >
              {t("移除这个邮箱")}
            </button>
          )}
          {confirming && (
            <p className="pm-settings-confirm">
              {page.kind === "remove" ? (
                <Trans
                  t={t}
                  i18nKey="确认从此设备移除 <strong>{{email}}</strong>？移除后需要重新添加才能使用。"
                  values={{ email: page.account.email }}
                  components={{ strong: <strong /> }}
                />
              ) : (
                t("确认清除本地邮件缓存？下次查看邮件时需要重新下载。")
              )}
            </p>
          )}
        </div>

        {error && (
          <div className="pm-settings-error" role="alert">
            <OctagonX />
            {error}
          </div>
        )}
        <footer className="pm-settings-footer">
          {notice ? (
            <span role="status">{notice}</span>
          ) : (
            original && <span>{t("改动服务器或代理后会重新验证")}</span>
          )}
          <button
            data-initial={confirming || undefined}
            disabled={busy}
            onClick={back}
            className={
              page.kind === "general"
                ? "pm-settings-primary"
                : "pm-settings-secondary"
            }
          >
            {page.kind === "general" ? t("完成") : t("取消")}
          </button>
          {page.kind === "form" && (
            <button
              type="submit"
              form={formId}
              className="pm-settings-primary"
              disabled={busy}
            >
              {busy && <LoaderCircle className="pm-settings-spin" />}
              {busy
                ? t("正在验证")
                : original
                  ? t("验证并保存")
                  : t("验证并添加")}
            </button>
          )}
          {confirming && (
            <button
              className="pm-settings-danger"
              disabled={busy}
              onClick={() =>
                page.kind === "remove"
                  ? run(
                      () => props.onRemove(page.account),
                      { kind: "general" },
                      t("邮箱已移除"),
                    )
                  : run(props.onClear, { kind: "general" }, t("本地缓存已清除"))
              }
            >
              {busy
                ? t("处理中")
                : page.kind === "remove"
                  ? t("确认移除")
                  : t("确认清除")}
            </button>
          )}
        </footer>
      </section>
    </dialog>
  );
}
