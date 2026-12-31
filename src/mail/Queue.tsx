import { useEffect, useRef, useState } from "react";
import { X } from "lucide-react";
import type { Job } from "../models";
import { api } from "../api";
import { longDate } from "./dates";
import { t } from "../i18n";
import { errorText } from "../errors";
export default function Queue({ close }: { close: () => void }) {
  const ref = useRef<HTMLDialogElement>(null);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [error, setError] = useState("");
  function load() {
    api.jobs().then(setJobs, (e) => setError(errorText(e)));
  }
  useEffect(() => {
    const dialog = ref.current!;
    dialog.showModal();
    load();
    const id = window.setInterval(load, 5000);
    return () => {
      window.clearInterval(id);
      dialog.close();
    };
  }, []);
  return (
    <dialog ref={ref} className="queue" onCancel={close}>
      <header>
        <b>{t("定时发送")}</b>
        <button className="icon" title={t("关闭")} onClick={close}>
          <X size={18} />
        </button>
      </header>
      <p>{t("由本机发送。退出后，过期任务会在下次启动时发送。")}</p>
      {!jobs.length && !error && <p>{t("没有待发邮件")}</p>}
      {jobs.map((job) => (
        <section key={job.id}>
          <b>{job.subject || t("(无主题)")}</b>
          <p>
            {t("{{email}}，{{date}}", {
              email: job.email,
              date: longDate(job.due),
            })}
          </p>
          {job.status.startsWith("retry") && (
            <p>
              {t("服务器暂时拒收，将在上述时间重试。")} ({job.status.slice(-1)}
              /3)
            </p>
          )}
          {job.status === "failed" && (
            <p>{t("未提交邮件，请检查账户、凭据及邮件内容。")}</p>
          )}
          {job.status === "rejected" && (
            <p>{t("服务器拒绝发送，请检查认证、收件地址和邮件内容。")}</p>
          )}
          {job.status === "exhausted" && (
            <p>{t("服务器持续拒收，已停止自动重试。")}</p>
          )}
          {job.status === "uncertain" && (
            <p>
              {t("发送失败或结果未知，请先向收件人核实，系统不会自动重发。")}
            </p>
          )}
          <button
            disabled={job.status === "sending"}
            onClick={() =>
              api.cancel(job.id).then(load, (e) => setError(errorText(e)))
            }
          >
            {job.status === "pending" || job.status.startsWith("retry")
              ? t("取消发送")
              : job.status === "sending"
                ? t("正在发送")
                : t("移除记录")}
          </button>
        </section>
      ))}
      {error && <p role="alert">{error}</p>}
    </dialog>
  );
}
