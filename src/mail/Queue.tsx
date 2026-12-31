import { useEffect, useRef, useState } from "react";
import { X } from "lucide-react";
import type { Job } from "../models";
import { api } from "../api";
export default function Queue({ close }: { close: () => void }) {
  const ref = useRef<HTMLDialogElement>(null);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [error, setError] = useState("");
  function load() {
    api.jobs().then(setJobs, (e) => setError(String(e)));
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
        <b>定时发送</b>
        <button title="关闭" onClick={close}>
          <X size={18} />
        </button>
      </header>
      <p>由本机发送。退出后，过期任务会在下次启动时发送。</p>
      {!jobs.length && !error && <p>没有待发邮件</p>}
      {jobs.map((job) => (
        <section key={job.id}>
          <b>{job.subject || "(无主题)"}</b>
          <p>
            {job.email} · {new Date(job.due).toLocaleString()}
          </p>
          {job.status === "uncertain" && (
            <p>发送失败或结果未知，请先向收件人核实，系统不会自动重发。</p>
          )}
          <button
            disabled={job.status === "sending"}
            onClick={() =>
              api.cancel(job.id).then(load, (e) => setError(String(e)))
            }
          >
            {job.status === "pending"
              ? "取消发送"
              : job.status === "sending"
                ? "正在发送"
                : "移除记录"}
          </button>
        </section>
      ))}
      {error && <p role="alert">{error}</p>}
    </dialog>
  );
}
