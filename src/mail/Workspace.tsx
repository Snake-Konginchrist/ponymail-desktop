import { useState, useEffect } from "react";
import { MailOpen } from "lucide-react";
import MailList from "./MailList";
import Sidebar from "./Sidebar";
import { useMonitor } from "./useMonitor";
import type { Account, Draft, Mail } from "../models";
import { useInbox } from "./useInbox";
import Actions from "./Actions";
import Reader, { Blank } from "./Reader";
import "./workspace.css";
import "./reader.css";
interface Props {
  accounts: Account[];
  settings: () => void;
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
  const title =
    folder === inbox
      ? account
        ? "收件箱"
        : "统一收件箱"
      : box.folders.find((f) => f.path === folder)?.name || folder;
  function navigate(account: string, path = inbox) {
    setId(account);
    setFolder(path);
    search("");
    setFilter("全部");
    check([]);
    select(undefined);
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
      check([]);
    } catch (e) {
      message(String(e));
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
    if (e.key === "Escape") check([]);
    if (e.metaKey || e.ctrlKey) {
      if (e.key === "a") {
        e.preventDefault();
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
          acting,
          visible,
          q,
          search,
          filter,
          setFilter,
          checked,
          check,
          active,
          select,
          toggle,
        }}
      />
      <section className="reading">
        {items.length > 0 && (
          <Actions
            items={items}
            folders={box.folders}
            act={act}
            busy={acting || box.busy}
          />
        )}
        {selection.length ? (
          <Blank label={"已选中 " + selection.length + " 封邮件"} />
        ) : current ? (
          <Reader
            key={current.id}
            mail={current}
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
            <MailOpen size={44} strokeWidth={1.2} />
            选择一封邮件阅读
          </div>
        )}
      </section>
    </main>
  );
}
