import { Clock, Settings2, SquarePen, FolderClosed, Inbox } from "lucide-react";
import type { Account, Folder } from "../models";
interface Props {
  accounts: Account[];
  folders: Folder[];
  id: string;
  folder: string;
  settings: () => void;
  queue: () => void;
  compose: () => void;
  pending: boolean;
  navigate: (id: string, path?: string) => void;
}
const inbox = "INBOX";
const labels: Record<string, string> = {
  sent: "已发送",
  trash: "废纸篓",
  archive: "归档",
  drafts: "草稿箱",
  junk: "垃圾邮件",
  inbox: "收件箱",
};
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
    <nav>
      <div className="brand">
        <img src="/pony.png" alt="" />
        PonyMail
      </div>
      <button className="write" onClick={() => compose()}>
        <SquarePen />
        {pending ? "继续写信" : "写邮件"}
      </button>
      <button className={!id ? "chosen" : ""} onClick={() => navigate("")}>
        <Inbox />
        统一收件箱
      </button>
      <button onClick={queue}>
        <Clock />
        定时发送
      </button>
      <h4>邮箱账户</h4>
      <div className="accounts">
        {accounts.map((a) => (
          <button
            key={a.id}
            className={a.id === id && folder === inbox ? "chosen" : ""}
            onClick={() => navigate(a.id)}
            title={a.email}
          >
            <i style={{ background: a.color }} />
            <span>{a.email}</span>
          </button>
        ))}
        {id && <h4>文件夹</h4>}
        {id &&
          folders.map((f) => (
            <button
              key={f.path}
              className={f.path === folder ? "chosen" : ""}
              onClick={() => navigate(id, f.path)}
            >
              <FolderClosed />
              <span>{labels[f.kind] || f.name}</span>
              {f.unread || ""}
            </button>
          ))}
      </div>
      <button onClick={settings}>
        <Settings2 />
        设置
      </button>
    </nav>
  );
}
