import { RefreshCw, Search, Star, Paperclip } from "lucide-react";
import type { Account, Mail } from "../models";
import type { useInbox } from "./useInbox";
import { Blank } from "./Reader";
interface Props {
  box: ReturnType<typeof useInbox>;
  accounts: Account[];
  title: string;
  acting: boolean;
  visible: Mail[];
  q: string;
  search: (query: string) => void;
  filter: string;
  setFilter: (value: string) => void;
  checked: number[];
  check: (ids: number[]) => void;
  active?: number;
  select: (id?: number) => void;
  toggle: (mail: Mail) => void;
}
// 子组件只负责选择与显示，翻页、刷新和服务端操作由父级统一协调。
export default function MailList({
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
}: Props) {
  const selection = visible.filter((m) => checked.includes(m.id));
  return (
    <section className="messages">
      <header>
        <b>{title}</b>
        <button
          title="刷新"
          disabled={box.busy || acting}
          onClick={box.refresh}
        >
          <RefreshCw className={box.busy ? "spin" : ""} />
        </button>
      </header>
      <label className="search">
        <Search />
        <input
          id="search"
          placeholder="搜索主题或发件人"
          type="search"
          value={q}
          onChange={(e) => {
            search(e.target.value);
            check([]);
            select(undefined);
          }}
        />
      </label>
      <div className="filters">
        <input
          type="checkbox"
          aria-label="全选"
          checked={!!visible.length && selection.length === visible.length}
          onChange={(e) =>
            check(e.target.checked ? visible.map((m) => m.id) : [])
          }
        />
        {["全部", "未读", "星标"].map((t) => (
          <button
            className={t === filter ? "chosen" : ""}
            key={t}
            onClick={() => {
              setFilter(t);
              check([]);
            }}
          >
            {t}
          </button>
        ))}
      </div>
      {box.error && (
        <div className="warning" role="alert">
          {box.error}
        </div>
      )}
      <div className="rows">
        {!visible.length && (
          <Blank
            label={
              box.busy
                ? "正在同步…"
                : box.error
                  ? "暂无匹配的缓存"
                  : "没有匹配的邮件"
            }
          />
        )}
        {visible.map((m) => (
          <div
            key={m.id}
            id={"m" + m.id}
            className={
              "row " +
              (m.id === active || checked.includes(m.id) ? "chosen" : "")
            }
          >
            <input
              type="checkbox"
              aria-label={"选择 " + m.subject}
              checked={checked.includes(m.id)}
              onChange={() => toggle(m)}
            />
            <button
              onClick={() => {
                check([]);
                select(m.id);
              }}
              className={m.read ? "" : "unread"}
            >
              <span>
                <i
                  style={{
                    background: accounts.find((a) => a.id === m.accountId)
                      ?.color,
                  }}
                />
                {m.sender}
              </span>
              <time>
                {m.date
                  ? new Date(m.date).toLocaleDateString(undefined, {
                      month: "numeric",
                      day: "numeric",
                    })
                  : ""}
              </time>
              <span>{m.subject}</span>
              <div>
                {m.starred && <Star fill="#fcb83c" color="#fcb83c" />}
                {!!m.attachments && <Paperclip />}
              </div>
              <small>{m.preview}</small>
            </button>
          </div>
        ))}
        {box.more && (
          <button disabled={box.busy} className="more" onClick={box.next}>
            加载更多
          </button>
        )}
      </div>
    </section>
  );
}
