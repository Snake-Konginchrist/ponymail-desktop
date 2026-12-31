import { useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { api } from "./api";
import type { Account, Draft } from "./models";
import Composer from "./compose/Composer";
import Settings from "./settings/Settings";
import type { Target } from "./settings/page";
import Welcome from "./Welcome";
import UpdateNotice from "./UpdateNotice";
import Workspace from "./mail/Workspace";
import Queue from "./mail/Queue";
import { applyTheme } from "./theme";
import { watchUpdates } from "./update";
import "./theme.css";
import "./App.css";
import { useTranslation } from "react-i18next";
import { t } from "./i18n";
import { errorText } from "./errors";

function App() {
  // 订阅语言变化，让整棵组件树重新渲染。
  useTranslation();
  const [accounts, setAccounts] = useState<Account[]>();
  const [theme, setTheme] = useState(localStorage.theme || "system");
  const [notices, setNotices] = useState(localStorage.notifications === "true");
  const [modal, setModal] = useState<{ settings: Target } | "queue" | null>(
    null,
  );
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
    reload().catch((e) => setError(errorText(e)));
  }, []);
  useEffect(watchUpdates, []);
  useEffect(() => {
    applyTheme(theme);
  }, [theme]);
  useEffect(() => {
    if (!message) return;
    const timer = setTimeout(() => setMessage(""), 4000);
    return () => clearTimeout(timer);
  }, [message]);
  async function save(a: Account, p: string, proxyPassword: string) {
    if (!isTauri()) throw Error(t("请在 Pony Mail 桌面应用中登录"));
    await api.save(a, p, proxyPassword);
    await reload();
  }
  // 只有一个正在编辑的本地草稿，绝不让新回复静默覆盖它。
  function compose(reply?: Draft) {
    if (saved && reply) {
      setMessage(t("已有未完成草稿，请先处理后再回复"));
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
    return <div className="empty">{error || t("正在打开 Pony Mail…")}</div>;
  return (
    <>
      {accounts.length ? (
        <Workspace
          key={cacheKey}
          accounts={accounts}
          settings={(target) => setModal({ settings: target })}
          compose={compose}
          pending={!!saved}
          queue={() => setModal("queue")}
          notices={notices}
          message={setMessage}
        />
      ) : (
        <Welcome save={save} />
      )}
      {modal && modal !== "queue" && (
        <Settings
          accounts={accounts}
          target={modal.settings}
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
              .then(setSaved, (e) => setMessage(errorText(e)))
              .finally(() => setDraft(null));
          }}
          onSend={async (d, when) => {
            await api.send(d, when);
            setSaved(null);
            setMessage(
              when ? t("邮件已加入定时队列") : t("发件服务器已接收邮件"),
            );
          }}
        />
      )}
      <UpdateNotice />
      {message && (
        <div role="status" className="toast">
          {message}
        </div>
      )}
    </>
  );
}
export default App;
