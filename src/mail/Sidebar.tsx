import {
  Archive,
  ChevronDown,
  ChevronRight,
  Clock,
  File,
  FolderClosed,
  Inbox,
  type LucideIcon,
  PenLine,
  Plus,
  Send,
  SlidersHorizontal,
  Trash2,
} from "lucide-react";
import AccountTile from "../AccountTile";
import type { Account, Folder } from "../models";
import type { Target } from "../settings/page";
import { t } from "../i18n";

interface Props {
  accounts: Account[];
  folders: Folder[];
  id: string;
  folder: string;
  settings: (target: Target) => void;
  queue: () => void;
  compose: () => void;
  pending: boolean;
  navigate: (id: string, path?: string) => void;
}

// i18n: "收件箱", "草稿箱", "已发送", "归档", "垃圾邮件", "废纸篓"
const kinds: Record<string, { label: string; Icon: LucideIcon }> = {
  inbox: { label: "收件箱", Icon: Inbox },
  drafts: { label: "草稿箱", Icon: File },
  sent: { label: "已发送", Icon: Send },
  archive: { label: "归档", Icon: Archive },
  junk: { label: "垃圾邮件", Icon: FolderClosed },
  trash: { label: "废纸篓", Icon: Trash2 },
};

/** 服务器上的系统文件夹名称各不相同，按界面语言显示名称。 */
export function folderName(folder: Folder) {
  const label = kinds[folder.kind]?.label;
  return label ? t(label) : folder.name;
}

// 分成两行显示完整地址：同一域名的多个账户靠前半部分就能区分，窄栏里也不必截断。
function Address({ account: { email, proxy } }: { account: Account }) {
  const at = email.lastIndexOf("@");
  return (
    <span className="address">
      {email.slice(0, at)}
      <small>{email.slice(at)}</small>
      {proxy?.enabled && <em title={t("这个账户使用代理")}>{t("代理")}</em>}
    </span>
  );
}

export default function Sidebar({
  accounts,
  folders,
  id,
  folder,
  settings,
  queue,
  compose,
  pending,
  navigate,
}: Props) {
  return (
    <nav className="sidebar" aria-label={t("邮箱和文件夹")}>
      <button className="write" onClick={compose}>
        <PenLine />
        {pending ? t("继续写信") : t("写邮件")}
      </button>
      <div>
        <button
          className="nav-item"
          aria-current={!id || undefined}
          onClick={() => navigate("")}
        >
          <Inbox />
          <span>{t("统一收件箱")}</span>
        </button>
        <button className="nav-item" onClick={queue}>
          <Clock />
          <span>{t("定时发送")}</span>
        </button>
      </div>
      <div className="accounts">
        <h4>
          {t("邮箱账户")}
          <button
            className="icon"
            title={t("添加邮箱")}
            onClick={() => settings("add")}
          >
            <Plus />
          </button>
        </h4>
        {accounts.map((account) => {
          const open = account.id === id;
          const Arrow = open ? ChevronDown : ChevronRight;
          return (
            <div key={account.id}>
              <div className={open ? "account current" : "account"}>
                <button
                  className="nav-item"
                  aria-expanded={open}
                  aria-current={open || undefined}
                  onClick={() => navigate(account.id)}
                  title={account.email}
                >
                  <Arrow className="arrow" />
                  <AccountTile account={account} />
                  <Address account={account} />
                </button>
                {open && (
                  <button
                    className="icon"
                    title={t("账户设置")}
                    onClick={() => settings(account.id)}
                  >
                    <SlidersHorizontal />
                  </button>
                )}
              </div>
              {open &&
                folders.map((f) => {
                  const Icon = kinds[f.kind]?.Icon ?? FolderClosed;
                  return (
                    <button
                      key={f.path}
                      className="nav-item folder"
                      aria-current={f.path === folder || undefined}
                      onClick={() => navigate(id, f.path)}
                    >
                      <Icon />
                      <span>{folderName(f)}</span>
                      <small>{f.unread || ""}</small>
                    </button>
                  );
                })}
            </div>
          );
        })}
      </div>
      <button className="nav-item" onClick={() => settings("general")}>
        <SlidersHorizontal />
        <span>{t("设置")}</span>
      </button>
    </nav>
  );
}
