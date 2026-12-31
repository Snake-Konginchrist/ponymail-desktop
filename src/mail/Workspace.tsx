import { useState, useEffect } from "react";
import MailList from "./MailList";
import Sidebar, { folderName } from "./Sidebar";
import { useMonitor } from "./useMonitor";
import type { Account, Draft, Mail } from "../models";
import type { Target } from "../settings/page";
import { useInbox } from "./useInbox";
import Actions from "./Actions";
import Reader, { Blank } from "./Reader";
import "./sidebar.css";
import "./workspace.css";
import "./reader.css";
import { t } from "../i18n";
import { errorText } from "../errors";
interface Props {
  accounts: Account[];
  settings: (target: Target) => void;
  compose: (reply?: Draft) => void;
  pending: boolean;
  queue: () => void;
  notices: boolean;
  message: (m: string) => void;
}
const inbox = "INBOX";
export default function Workspace({
  accounts,
  settings,
  compose,
  pending,
  queue,
  notices,
  message,
}: Props) {
  const [id, setId] = useState(accounts.length === 1 ? accounts[0].id : "");
  const [folder, setFolder] = useState(inbox);
  const [q, search] = useState("");
  const [filter, setFilter] = useState("全部");
  const [checked, check] = useState<number[]>([]);
  const [selecting, setSelecting] = useState(false);
  const [active, select] = useState<number>();
  const [acting, setActing] = useState(false);
  const box = useInbox(accounts, id, folder, q.trim());
  const visible = box.mails.filter(
    (m) => filter === "全部" || (filter === "星标" ? m.starred : !m.read),
  );
  const current = visible.find((m) => m.id === active);
  const selection = visible.filter((m) => checked.includes(m.id));
  const items = selection.length ? selection : current ? [current] : [];
  const account = accounts.find((a) => a.id === id);
  const shown = box.folders.find((f) => f.path === folder);
  const title = !account
    ? t("统一收件箱")
    : folder === inbox
      ? t("收件箱")
      : shown
        ? folderName(shown)
        : folder;
  function navigate(account: string, path = inbox) {
    setId(account);
    setFolder(path);
    search("");
    setFilter("全部");
    select(undefined);
    choose(false);
  }
  // 退出多选时清空勾选，否则看不见的选择仍会被归档或删除。
  function choose(value: boolean) {
    setSelecting(value);
    if (!value) check([]);
  }
  useEffect(() => {
    if (id && !accounts.some((a) => a.id === id)) navigate("");
  }, [id, accounts]);
  useMonitor(
    accounts,
    notices,
    (key, rows) => {
      if (!acting) box.receive(key, rows);
    },
    message,
  );
  async function act(action: string, target?: string) {
    if (!items.length || acting) return;
    setActing(true);
    try {
      await box.change(
        items.map((m) => m.id),
        action,
        target,
      );
      choose(false);
    } catch (e) {
      message(errorText(e));
    } finally {
      setActing(false);
    }
  }
  function toggle(mail: Mail) {
    check((ids) =>
      ids.includes(mail.id)
        ? ids.filter((i) => i !== mail.id)
        : [...ids, mail.id],
    );
  }
  function shortcut(e: React.KeyboardEvent) {
    if (
      document.querySelector("dialog[open]") ||
      e.target instanceof HTMLInputElement
    )
      return;
    if (e.key === "Escape") choose(false);
    if (e.metaKey || e.ctrlKey) {
      if (e.key === "a") {
        e.preventDefault();
        setSelecting(true);
        check(visible.map((m) => m.id));
      }
      if (e.key === "n") {
        e.preventDefault();
        compose();
      }
      if (e.key === "f") {
        e.preventDefault();
        document.querySelector<HTMLInputElement>("#search")?.focus();
      }
    }
    if (["ArrowDown", "ArrowUp"].includes(e.key)) {
      e.preventDefault();
      const index = visible.findIndex((m) => m.id === active);
      const mail =
        visible[Math.max(0, index + (e.key === "ArrowDown" ? 1 : -1))];
      if (mail) {
        select(mail.id);
        document
          .getElementById("m" + mail.id)
          ?.scrollIntoView({ block: "nearest" });
      }
    }
  }
  const actions = (
    <Actions
      items={items}
      folders={box.folders}
      act={act}
      busy={acting || box.busy}
    />
  );
  return (
    <main className="workspace" tabIndex={-1} autoFocus onKeyDown={shortcut}>
      <Sidebar
        {...{ accounts, id, folder, settings, queue, pending, navigate }}
        folders={box.folders}
        compose={() => compose()}
      />
      <MailList
        {...{
          box,
          accounts,
          title,
          subtitle:
            account?.email ?? t("{{count}} 个邮箱", { count: accounts.length }),
          unified: !account,
          acting,
          visible,
          q,
          search,
          filter,
          setFilter,
          checked,
          check,
          selecting,
          setSelecting: choose,
          active,
          select,
          toggle,
        }}
      />
      <section className="reading" aria-label={t("阅读区")}>
        {selection.length ? (
          <>
            <header className="tools">
              <strong>
                {t("已选 {{count}} 封", { count: selection.length })}
              </strong>
              {actions}
            </header>
            <Blank
              label={t("已选中 {{count}} 封邮件", { count: selection.length })}
            />
          </>
        ) : current ? (
          <Reader
            key={current.id}
            mail={current}
            actions={actions}
            reply={(d) =>
              compose({
                accountId: current.accountId,
                to: d.replyTo,
                cc: "",
                bcc: "",
                subject: /^re:/i.test(current.subject)
                  ? current.subject
                  : "Re: " + current.subject,
                text: "",
                html: "",
                files: [],
                replyId: d.messageId,
              })
            }
          />
        ) : (
          <div className="empty">
            <img src="/pony.png" alt="" />
            {t("选择一封邮件阅读")}
          </div>
        )}
      </section>
    </main>
  );
}
