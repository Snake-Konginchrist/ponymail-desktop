import { useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { api } from "./api";
import type { Account, Draft } from "./models";
import Composer from "./compose/Composer";
import Settings from "./settings/Settings";
import Welcome from "./Welcome";
import Workspace from "./mail/Workspace";
import Queue from "./mail/Queue";
import "./App.css";

function App() {
  const [accounts, setAccounts] = useState<Account[]>();
  const [theme, setTheme] = useState(localStorage.theme || "system");
  const [notices, setNotices] = useState(localStorage.notifications === "true");
  const [modal, setModal] = useState<"settings" | "queue" | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [saved, setSaved] = useState<Draft | null>(null);
  const [error, setError] = useState("");
  const [message, setMessage] = useState("");
  const [cacheKey, setCacheKey] = useState(0);
  async function reload() {
    const [accounts, draft] = await Promise.all([
      api.accounts(),
      api.loadDraft(),
    ]);
    setAccounts(accounts);
    setSaved(draft);
  }
  useEffect(() => {
    // 浏览器可预览表单，但绝不通过 HTTP 提交密码。
    if (!isTauri()) {
      setAccounts([]);
      return;
    }
    reload().catch((e) => setError(String(e)));
  }, []);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.theme = theme;
  }, [theme]);
  useEffect(() => {
    if (!message) return;
    const timer = setTimeout(() => setMessage(""), 4000);
    return () => clearTimeout(timer);
  }, [message]);
  async function save(a: Account, p: string, proxyPassword: string) {
    if (!isTauri()) throw Error("请在 PonyMail 桌面应用中登录");
    await api.save(a, p, proxyPassword);
    await reload();
  }
  // 只有一个正在编辑的本地草稿，绝不让新回复静默覆盖它。
  function compose(reply?: Draft) {
    if (saved && reply) {
      setMessage("已有未完成草稿，请先处理后再回复");
      setDraft(saved);
      return;
    }
    if (accounts)
      setDraft(
        saved ||
          reply || {
            accountId: accounts[0].id,
            to: "",
            cc: "",
            bcc: "",
            subject: "",
            text: "",
            html: "",
            files: [],
            replyId: null,
          },
      );
  }
  if (!accounts)
    return <div className="empty">{error || "正在打开 PonyMail…"}</div>;
  return (
    <>
      {accounts.length ? (
        <Workspace
          key={cacheKey}
          accounts={accounts}
          settings={() => setModal("settings")}
          compose={compose}
          pending={!!saved}
          queue={() => setModal("queue")}
          notices={notices}
          message={setMessage}
        />
      ) : (
        <Welcome save={save} />
      )}
      {modal === "settings" && (
        <Settings
          accounts={accounts}
          firstRun={false}
          onClose={() => setModal(null)}
          onSave={save}
          onRemove={async (a) => {
            await api.remove(a.id);
            await reload();
            if (accounts.length === 1) setModal(null);
          }}
          onClear={async () => {
            await api.clear();
            setCacheKey((x) => x + 1);
          }}
          theme={theme}
          onTheme={setTheme}
          notifications={notices}
          onNotifications={(v) => {
            localStorage.notifications = String(v);
            setNotices(v);
          }}
        />
      )}
      {modal === "queue" && <Queue close={() => setModal(null)} />}
      {draft && (
        <Composer
          accounts={accounts}
          initial={draft}
          onClose={() => {
            api
              .loadDraft()
              .then(setSaved, (e) => setMessage(String(e)))
              .finally(() => setDraft(null));
          }}
          onSend={async (d, t) => {
            await api.send(d, t);
            setSaved(null);
            setMessage(t ? "邮件已加入定时队列" : "发件服务器已接收邮件");
          }}
        />
      )}
      {message && (
        <div role="status" className="toast">
          {message}
        </div>
      )}
    </>
  );
}
export default App;
