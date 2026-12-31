import { useEffect, useRef } from "react";
import { api } from "../api";
import type { Account, Mail } from "../models";
import { t } from "../i18n";
import { errorText } from "../errors";

// 各账户使用单独会话。切换当前文件夹、刷新和切换通知偏好都不重启 IDLE。
// 只有前一次等待结束后才开始下一次，避免在弱网下无限堆积连接。
export function useMonitor(
  accounts: Account[],
  notices: boolean,
  update: (id: string, rows: Mail[]) => void,
  report: (message: string) => void,
) {
  const latest = useRef({ notices, update, report });
  latest.current = { notices, update, report };
  useEffect(() => {
    let active = true;
    const timers = new Set<number>();
    function later(callback: () => void, delay: number) {
      if (!active) return;
      const timer = window.setTimeout(() => {
        timers.delete(timer);
        callback();
      }, delay);
      timers.add(timer);
    }
    async function reconcile(account: Account) {
      if (!active) return;
      try {
        const old = await api.cached(account.id, "INBOX", "");
        if (!active) return;
        const page = await api.fetch(account.id, "INBOX", "", 0);
        if (!active) return;
        latest.current.update(account.id, page);
        const count = page.filter(
          (mail) => !mail.read && !old.some((m) => m.id === mail.id),
        ).length;
        if (latest.current.notices && count)
          await api.notify(t("收到 {{count}} 封新邮件", { count }));
      } catch (e) {
        if (active)
          latest.current.report(
            t("{{email}}：{{error}}", {
              email: account.email,
              error: errorText(e),
            }),
          );
      }
    }
    async function listen(account: Account) {
      // 不支持 IDLE 或连接中断时延后轮询，避免反复登录导致供应商限制账户。
      const supported = await api.watch(account.id).catch(() => false);
      if (!active) return;
      later(
        async () => {
          await reconcile(account);
          if (active) void listen(account);
        },
        supported ? 1500 : 900000,
      );
    }
    // 延迟到组件确认挂载后再启动，避免 StrictMode 下的临时挂载开出两条会话。
    for (const account of accounts) later(() => void listen(account), 1000);
    return () => {
      active = false;
      timers.forEach((timer) => clearTimeout(timer));
    };
  }, [accounts]);
}
