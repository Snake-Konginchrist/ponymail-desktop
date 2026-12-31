import { Check, RefreshCw, Search } from "lucide-react";
import type { Account, Mail } from "../models";
import type { useInbox } from "./useInbox";
import MailRow from "./MailRow";
import { Blank } from "./Reader";
import { t } from "../i18n";
interface Props {
  box: ReturnType<typeof useInbox>;
  accounts: Account[];
  title: string;
  subtitle: string;
  unified: boolean;
  acting: boolean;
  visible: Mail[];
  q: string;
  search: (query: string) => void;
  filter: string;
  setFilter: (value: string) => void;
  checked: number[];
  check: (ids: number[]) => void;
  selecting: boolean;
  setSelecting: (value: boolean) => void;
  active?: number;
  select: (id?: number) => void;
  toggle: (mail: Mail) => void;
}
// i18n: "全部", "未读", "星标"
const filters = ["全部", "未读", "星标"];

// 子组件只负责选择与显示，翻页、刷新和服务端操作由父级统一协调。
export default function MailList({
  box,
  accounts,
  title,
  subtitle,
  unified,
  acting,
  visible,
  q,
  search,
  filter,
  setFilter,
  checked,
  check,
  selecting,
  setSelecting,
  active,
  select,
  toggle,
}: Props) {
  const selection = visible.filter((m) => checked.includes(m.id));
  return (
    <section className="messages" aria-label={t("邮件列表")}>
      <header>
        <div>
          <h1>{title}</h1>
          <small>{subtitle}</small>
        </div>
        <button
          className="icon"
          title={t("刷新")}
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
          placeholder={t("搜索主题或发件人")}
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
        <div role="group" aria-label={t("筛选")}>
          {filters.map((value) => (
            <button
              aria-pressed={value === filter}
              key={value}
              onClick={() => {
                setFilter(value);
                check([]);
              }}
            >
              {t(value)}
            </button>
          ))}
        </div>
        {selecting && (
          <label>
            <input
              type="checkbox"
              checked={!!visible.length && selection.length === visible.length}
              onChange={(e) =>
                check(e.target.checked ? visible.map((m) => m.id) : [])
              }
            />
            {t("全选")}
          </label>
        )}
        <button
          className="select"
          aria-pressed={selecting}
          onClick={() => setSelecting(!selecting)}
        >
          {!selecting && <Check />}
          {selecting ? t("完成") : t("多选")}
        </button>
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
                ? t("正在同步…")
                : box.error
                  ? t("暂无匹配的缓存")
                  : t("没有匹配的邮件")
            }
          />
        )}
        {visible.map((m) => (
          <MailRow
            key={m.id}
            mail={m}
            account={
              unified ? accounts.find((a) => a.id === m.accountId) : undefined
            }
            chosen={
              checked.includes(m.id) || (!checked.length && m.id === active)
            }
            selecting={selecting}
            checked={checked.includes(m.id)}
            open={() => select(m.id)}
            toggle={() => toggle(m)}
          />
        ))}
        {box.more && (
          <button disabled={box.busy} className="more" onClick={box.next}>
            {t("加载更多")}
          </button>
        )}
      </div>
    </section>
  );
}
