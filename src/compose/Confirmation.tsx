import { useState } from "react";
import type { Draft } from "../models";
import { checkTime, localMinute } from "./delivery";
import Dialog from "./Dialog";
import { t } from "../i18n";

export type Mode = "send" | "schedule" | "close";
interface Props {
  mode: Mode;
  email: string;
  draft: Draft;
  busy: boolean;
  onCancel: () => void;
  onConfirm: (when: number | null, discard?: boolean) => void;
}

export default function Confirmation({
  mode,
  draft,
  email,
  busy,
  onCancel,
  onConfirm,
}: Props) {
  const timed = mode === "schedule";
  const [time, setTime] = useState(() => localMinute(Date.now() + 3_600_000));
  const [error, setError] = useState("");
  const cancel = () => {
    if (!busy) onCancel();
  };

  // 关闭和丢弃分开，Esc 或默认焦点上的回车都只回到写信窗口。
  if (mode === "close") {
    return (
      <Dialog title={t("关闭写信窗口")} onCancel={cancel}>
        <h3>{t("关闭写信窗口？")}</h3>
        <p>{t("保留草稿，下次可以继续编辑。丢弃后将无法恢复。")}</p>
        <div className="compose-actions">
          <button disabled={busy} onClick={cancel}>
            {t("继续编辑")}
          </button>
          <button
            className="compose-danger"
            disabled={busy}
            onClick={() => onConfirm(null, true)}
          >
            {t("丢弃")}
          </button>
          <button
            className="compose-primary"
            disabled={busy}
            onClick={() => onConfirm(null)}
          >
            {t("保存并关闭")}
          </button>
        </div>
      </Dialog>
    );
  }

  const title = timed ? t("定时发送") : t("确认发送");
  return (
    <Dialog title={title} onCancel={cancel}>
      <h3>{title}</h3>
      <dl className="compose-summary">
        <dt>{t("发件人")}</dt>
        <dd>{email}</dd>
        {draft.to && (
          <>
            <dt>{t("收件人")}</dt>
            <dd>{draft.to}</dd>
          </>
        )}
        {draft.cc && (
          <>
            <dt>{t("抄送")}</dt>
            <dd>{draft.cc}</dd>
          </>
        )}
        {draft.bcc && (
          <>
            <dt>{t("密送")}</dt>
            <dd>{draft.bcc}</dd>
          </>
        )}
        <dt>{t("主题")}</dt>
        <dd>{draft.subject.trim() || t("（无主题）")}</dd>
        {draft.files.length > 0 && (
          <>
            <dt>{t("附件")}</dt>
            <dd>{t("{{count}} 个", { count: draft.files.length })}</dd>
          </>
        )}
      </dl>
      {timed && (
        <label className="compose-input">
          {t("发送时间（本地时间）")}
          <input
            type="datetime-local"
            disabled={busy}
            value={time}
            min={localMinute(Date.now() + 60_000)}
            onChange={(event) => {
              setTime(event.target.value);
              setError("");
            }}
          />
        </label>
      )}
      {error && <p role="alert">{error}</p>}
      <div className="compose-actions">
        <button disabled={busy} onClick={cancel}>
          {t("返回编辑")}
        </button>
        <button
          disabled={busy}
          className="compose-primary"
          onClick={() => {
            const when = timed ? new Date(time).getTime() : null;
            try {
              checkTime(when);
              if (when !== null && localMinute(when) !== time)
                throw new Error(t("所选本地时间不存在，请重新选择。"));
              onConfirm(when);
            } catch (cause) {
              setError(t(String((cause as Error).message)));
            }
          }}
        >
          {busy ? t("正在处理…") : timed ? t("确认定时发送") : t("立即发送")}
        </button>
      </div>
    </Dialog>
  );
}
