import { useRef, useState } from "react";
import { Clock, Paperclip, Send, X } from "lucide-react";
import type { Account, Draft } from "../models";
import Attachments from "./Attachments";
import Confirmation, { type Mode } from "./Confirmation";
import Dialog from "./Dialog";
import Editor from "./Editor";
import Envelope from "./Envelope";
import { checkTime, prepare } from "./delivery";
import { formatBytes, payloadSize, readFiles } from "./files";
import { useDraft } from "./useDraft";
import { t } from "../i18n";
import "./window.css";
import "./editor.css";
import "./sheets.css";

interface Props {
  accounts: Account[];
  initial: Draft;
  onClose: () => void;
  onSend: (draft: Draft, when: number | null) => Promise<void>;
}

// i18n: "尚未保存", "正在保存…", "草稿已保存", "保存失败，点击重试"
const states = {
  idle: "",
  dirty: "尚未保存",
  saving: "正在保存…",
  saved: "草稿已保存",
  failed: "保存失败，点击重试",
};

function message(cause: unknown) {
  return t(cause instanceof Error ? cause.message : String(cause));
}

export default function Composer({
  accounts,
  initial,
  onClose,
  onSend,
}: Props) {
  const { draft, signed, edit, status, flush, revision } = useDraft({
    ...initial,
    accountId: initial.accountId || accounts[0]?.id || "",
  });
  const account = accounts.find((item) => item.id === draft.accountId);
  const signature = account?.signature.trim() ?? "";
  const [mode, setMode] = useState<Mode | null>(null);
  const [busy, setBusy] = useState(false);
  const [reading, setReading] = useState(false);
  const [error, setError] = useState("");
  const picker = useRef<HTMLInputElement>(null);
  const title = draft.replyId ? t("回复邮件") : t("写邮件");

  async function attach(files: File[]) {
    if (!files.length || reading) return;
    setReading(true);
    setError("");
    try {
      edit({ files: await readFiles(draft.files, files) });
    } catch (cause) {
      setError(message(cause));
    } finally {
      setReading(false);
    }
  }

  function ask(action: Mode) {
    if (busy || reading || mode) return;
    setError("");
    if (action !== "close") {
      try {
        if (!account) throw new Error(t("请先选择可用的发件账号。"));
        prepare(draft, "");
      } catch (cause) {
        setError(message(cause));
        return;
      }
    }
    setMode(action);
  }

  async function confirm(when: number | null, discard = false) {
    if (busy || !mode) return;
    setBusy(true);
    try {
      // 上层确认框已冻结编辑区。先取消防抖并排空写入，确保父组件发送
      // 成功后清空的草稿不会被迟到的自动保存覆盖。失败时不卸载编辑器。
      const write = flush(discard);
      const sentRevision = revision.current;
      await write;
      if (mode !== "close") {
        checkTime(when);
        const outgoing = {
          ...prepare(draft, signed ? signature : ""),
          revision: sentRevision,
        };
        await onSend(outgoing, when);
      }
    } catch (cause) {
      setError(message(cause));
      setMode(null);
      setBusy(false);
      return;
    }
    onClose();
  }

  return (
    <Dialog main title={title} onCancel={() => ask("close")}>
      <header className="compose-header">
        <h2>{title}</h2>
        <span className="compose-status" role="status">
          {status === "failed" ? (
            <button
              type="button"
              onClick={() => {
                setError("");
                void flush();
              }}
            >
              {t(states.failed)}
            </button>
          ) : (
            states[status] && t(states[status])
          )}
        </span>
        <button
          type="button"
          className="compose-icon"
          aria-label={t("关闭写信窗口")}
          title={t("关闭 (Esc)")}
          disabled={reading}
          onClick={() => ask("close")}
        >
          <X size={18} />
        </button>
      </header>
      <div className="compose-scroll">
        <Envelope accounts={accounts} draft={draft} edit={edit} />
        <Editor
          html={draft.html}
          signature={signature}
          signed={signed}
          edit={edit}
        />
        <Attachments
          files={draft.files}
          reading={reading}
          onRemove={(files) => edit({ files })}
        />
      </div>
      {error && (
        <div role="alert" className="compose-error">
          <span>{error}</span>
          <button
            type="button"
            className="compose-icon"
            aria-label={t("关闭提示")}
            onClick={() => setError("")}
          >
            <X size={15} />
          </button>
        </div>
      )}
      <footer className="compose-footer">
        <input
          hidden
          ref={picker}
          type="file"
          multiple
          aria-label={t("选择附件")}
          onChange={(event) => {
            const files = Array.from(event.target.files ?? []);
            // 清空原生选择，允许移除后再次选择同一个文件。
            event.target.value = "";
            void attach(files);
          }}
        />
        <button
          type="button"
          disabled={reading}
          title={t("添加附件（编码后合计不超过 15 MB）")}
          onClick={() => picker.current?.click()}
        >
          <Paperclip size={16} />
          {reading ? t("读取中…") : t("附件")}
          {draft.files.length > 0 && " (" + draft.files.length + ")"}
        </button>
        <small title={t("附件编码后合计不超过 15 MB")}>
          {draft.files.length
            ? formatBytes(payloadSize(draft.files)) + " / 15 MB"
            : t("草稿保存在本机")}
        </small>
        <button
          type="button"
          className="compose-timed"
          disabled={reading}
          aria-label={t("定时发送")}
          title={t("定时发送")}
          onClick={() => ask("schedule")}
        >
          <Clock size={16} />
          <span>{t("定时发送")}</span>
        </button>
        <button
          type="button"
          className="compose-primary"
          disabled={reading}
          onClick={() => ask("send")}
        >
          <Send size={15} />
          {t("发送")}
        </button>
      </footer>
      {mode && (
        <Confirmation
          mode={mode}
          draft={draft}
          email={account?.email ?? ""}
          busy={busy}
          onCancel={() => setMode(null)}
          onConfirm={confirm}
        />
      )}
    </Dialog>
  );
}
