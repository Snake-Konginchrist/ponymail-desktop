import {
  Archive,
  FolderInput,
  MailCheck,
  MailOpen,
  Star,
  Trash2,
} from "lucide-react";
import { useRef } from "react";
import type { Mail, Folder } from "../models";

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
    <div className="tools">
      <span>{items.length > 1 ? "已选 " + items.length + " 封" : ""}</span>
      <button
        title={read ? "标为未读" : "标为已读"}
        disabled={busy}
        onClick={() => act(read ? "unread" : "read")}
      >
        {read ? <MailOpen /> : <MailCheck />}
      </button>
      <button
        title={star ? "取消星标" : "星标"}
        disabled={busy}
        onClick={() => act(star ? "unstar" : "star")}
      >
        <Star fill={star ? "#fcb83c" : "none"} />
      </button>
      <button title="归档" disabled={busy} onClick={() => act("archive")}>
        <Archive />
      </button>
      {folders.length > 0 && (
        <label title="移动到文件夹">
          <FolderInput />
          <select
            disabled={busy}
            value=""
            aria-label="移动到文件夹"
            onChange={(e) => act("move", e.target.value)}
          >
            <option disabled value="">
              移动到…
            </option>
            {folders
              .filter((f) => f.path !== items[0].folder)
              .map((f) => (
                <option key={f.path} value={f.path}>
                  {f.name}
                </option>
              ))}
          </select>
        </label>
      )}
      <button
        title="移到废纸篓"
        disabled={busy}
        onClick={() => confirm.current?.showModal()}
      >
        <Trash2 />
      </button>
      <dialog className="ask" ref={confirm}>
        <p>将选中的 {items.length} 封邮件移到废纸篓？</p>
        <button onClick={() => confirm.current?.close()}>取消</button>
        <button
          disabled={busy}
          onClick={() => {
            confirm.current?.close();
            act("trash");
          }}
        >
          确认移动
        </button>
      </dialog>
    </div>
  );
}
