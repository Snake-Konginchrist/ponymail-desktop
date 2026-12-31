import {
  Archive,
  FolderInput,
  Mail as MailIcon,
  MailOpen,
  Star,
  Trash2,
} from "lucide-react";
import { useRef } from "react";
import type { Mail, Folder } from "../models";
import { folderName } from "./Sidebar";
import { t } from "../i18n";

interface Props {
  items: Mail[];
  folders: Folder[];
  busy: boolean;
  act: (action: string, target?: string) => void;
}
export default function Actions({ items, folders, busy, act }: Props) {
  const confirm = useRef<HTMLDialogElement>(null);
  const read = items.every((m) => m.read);
  const star = items.every((m) => m.starred);
  // 统一收件箱可跨账户标记和归档；具体路径只能在选定账户内使用。
  return (
    <div className="actions">
      <button
        className="icon"
        title={read ? t("标为未读") : t("标为已读")}
        disabled={busy}
        onClick={() => act(read ? "unread" : "read")}
      >
        {read ? <MailIcon /> : <MailOpen />}
      </button>
      <button
        className="icon"
        title={star ? t("取消星标") : t("星标")}
        disabled={busy}
        onClick={() => act(star ? "unstar" : "star")}
      >
        <Star className={star ? "starred" : ""} />
      </button>
      <button
        className="icon"
        title={t("归档")}
        disabled={busy}
        onClick={() => act("archive")}
      >
        <Archive />
      </button>
      {folders.length > 0 && (
        <label className="icon" title={t("移动到文件夹")}>
          <FolderInput />
          <select
            disabled={busy}
            value=""
            aria-label={t("移动到文件夹")}
            onChange={(e) => act("move", e.target.value)}
          >
            <option disabled value="">
              {t("移动到…")}
            </option>
            {folders
              .filter((f) => f.path !== items[0].folder)
              .map((f) => (
                <option key={f.path} value={f.path}>
                  {folderName(f)}
                </option>
              ))}
          </select>
        </label>
      )}
      <button
        className="icon"
        title={t("移到废纸篓")}
        disabled={busy}
        onClick={() => confirm.current?.showModal()}
      >
        <Trash2 />
      </button>
      <dialog className="ask" ref={confirm}>
        <p>
          {t("将选中的 {{count}} 封邮件移到废纸篓？", { count: items.length })}
        </p>
        <button onClick={() => confirm.current?.close()}>{t("取消")}</button>
        <button
          disabled={busy}
          onClick={() => {
            confirm.current?.close();
            act("trash");
          }}
        >
          {t("确认移动")}
        </button>
      </dialog>
    </div>
  );
}
