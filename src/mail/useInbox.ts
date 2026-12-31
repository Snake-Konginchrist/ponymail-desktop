import { useEffect, useRef, useState } from "react";
import { api } from "../api";
import type { Account, Mail, Folder } from "../models";
import { t } from "../i18n";
import { errorText } from "../errors";

// 每个邮箱独立维护分页和错误。一个账户断网时仍允许查看它的缓存以及其他账户的新邮件。
type Page = { items: Mail[]; offset: number; more: boolean; error?: string };
const recent = (a: Mail, b: Mail) => b.date - a.date || b.id - a.id;
export function useInbox(
  accounts: Account[],
  id: string,
  folder: string,
  query: string,
) {
  const [pages, setPages] = useState<Record<string, Page>>({});
  const [folders, setFolders] = useState<Folder[]>([]);
  const [folderError, setFolderError] = useState("");
  const [busy, setBusy] = useState(true);
  const [revision, setRevision] = useState(0);
  const ticket = useRef(0);
  const current = useRef(id);
  current.current = id;
  const refresh = () => setRevision((value) => value + 1);

  useEffect(() => {
    if (!id) {
      setFolders([]);
      setFolderError("");
      return;
    }
    let alive = true;
    setFolderError("");
    api.folders(id).then(
      (rows) => {
        if (alive) setFolders(rows);
      },
      (e) => {
        if (alive) setFolderError(errorText(e));
      },
    );
    return () => {
      alive = false;
    };
  }, [id, accounts, revision]);
  useEffect(() => setFolders([]), [id, accounts]);

  // 切换文件夹或搜索后，忽略上一批异步请求的返回，避免列表串到另一个账户。
  useEffect(() => {
    const token = ++ticket.current;
    setBusy(true);
    setPages({});
    const targets = accounts.filter((a) => !id || id === a.id);
    async function load(a: Account) {
      const write = (page: Page) => {
        if (ticket.current === token)
          setPages((prev) => ({ ...prev, [a.id]: page }));
      };
      const local = await api.cached(a.id, folder, query).catch(() => []);
      if (ticket.current !== token) return;
      write({ items: local, offset: 0, more: false });
      try {
        const rows = await api.fetch(a.id, folder, query, 0);
        const items = query
          ? [...new Map([...local, ...rows].map((m) => [m.id, m])).values()]
          : rows;
        write({ items, offset: rows.length, more: rows.length === 50 });
      } catch (e) {
        write({
          items: local,
          offset: 0,
          more: false,
          error: t("{{email}}：{{error}}", {
            email: a.email,
            error: errorText(e),
          }),
        });
      }
    }
    const timer = window.setTimeout(
      () => {
        void Promise.all(targets.map(load)).finally(() => {
          if (ticket.current === token) setBusy(false);
        });
      },
      query ? 350 : 0,
    );
    return () => {
      window.clearTimeout(timer);
      ticket.current++;
    };
  }, [accounts, id, folder, query, revision]);

  async function next() {
    const token = ticket.current;
    setBusy(true);
    await Promise.all(
      Object.entries(pages).map(async ([key, page]) => {
        if (!page.more) return;
        let change: Page;
        try {
          const rows = await api.fetch(key, folder, query, page.offset);
          const items = [
            ...new Map([...page.items, ...rows].map((m) => [m.id, m])).values(),
          ];
          change = {
            items,
            more: rows.length === 50,
            offset: page.offset + rows.length,
          };
        } catch (e) {
          change = { ...page, error: errorText(e) };
        }
        if (token === ticket.current)
          setPages((prev) => ({ ...prev, [key]: change }));
      }),
    );
    if (token === ticket.current) setBusy(false);
  }
  // 已加载的未读邮件被标记或移走后，侧栏数字随之变化，不必重新查询所有文件夹。
  function countUnread(ids: number[], action: string, target?: string) {
    const picked = Object.values(pages)
      .flatMap((p) => p.items)
      .filter((m) => ids.includes(m.id));
    const unread = picked.filter((m) => !m.read).length;
    const moved = !["read", "unread", "star", "unstar"].includes(action);
    const leaving = action === "read" || moved ? -unread : 0;
    const change = action === "unread" ? picked.length - unread : leaving;
    if (!change) return;
    const kind = action === "move" ? undefined : action;
    setFolders((prev) =>
      prev.map((f) => {
        if (f.path === folder)
          return { ...f, unread: Math.max(0, f.unread + change) };
        const receives = kind ? f.kind === kind : f.path === target;
        return moved && receives ? { ...f, unread: f.unread + unread } : f;
      }),
    );
  }

  // 只在远程确认后改变当前页，不因为点一次星标就重新下载整个文件夹。
  async function change(ids: number[], action: string, target?: string) {
    try {
      await api.apply(ids, action, target);
    } catch (e) {
      refresh();
      throw e;
    }
    countUnread(ids, action, target);
    const selected = new Set(ids);
    setPages((prev) =>
      Object.fromEntries(
        Object.entries(prev).map(([key, page]) => {
          const items = page.items.flatMap((mail) => {
            if (!selected.has(mail.id)) return [mail];
            if (action === "read" || action === "unread")
              return [{ ...mail, read: action === "read" }];
            if (action === "star" || action === "unstar")
              return [{ ...mail, starred: action === "star" }];
            return [];
          });
          return [
            key,
            {
              ...page,
              items,
              offset: Math.max(
                0,
                page.offset - (page.items.length - items.length),
              ),
            },
          ];
        }),
      ),
    );
  }

  // 仅刷新当前可见的收件箱，保留翻页结果。搜索和其他文件夹不受新信事件干扰。
  function receive(key: string, rows: Mail[]) {
    // 即使正在看其他文件夹，收件箱的未读数也要更新。失败时保留原来的数字。
    if (id === key)
      api.folders(key).then(
        (list) => {
          if (current.current === key) setFolders(list);
        },
        () => {},
      );
    if (busy || query || folder !== "INBOX" || (id && id !== key)) return;
    setPages((prev) => {
      const old = prev[key];
      if (!old) return prev;
      const older =
        old.offset > 50 && rows.length === 50 ? old.items.slice(50) : [];
      const items = [
        ...new Map([...older, ...rows].map((m) => [m.id, m])).values(),
      ];
      return {
        ...prev,
        [key]: {
          items,
          more: rows.length === 50 && (old.more || old.offset <= 50),
          offset: items.length,
        },
      };
    });
  }
  const list = Object.values(pages);
  return {
    busy,
    folders,
    refresh,
    next,
    change,
    receive,
    more: list.some((p) => p.more),
    error: [folderError, ...list.map((p) => p.error)]
      .filter(Boolean)
      .join(t("；")),
    mails: list.flatMap((p) => p.items).sort(recent),
  };
}
