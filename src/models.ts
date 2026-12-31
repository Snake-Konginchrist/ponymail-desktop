// 每个账户独立的代理。收信始终使用，smtp 决定发信是否也使用。代理密码只作为保存命令的单独参数，不会出现在这里。
export interface Proxy {
  enabled: boolean;
  kind: "http" | "socks5";
  host: string;
  port: number;
  user: string;
  smtp: boolean;
}
// 与 Rust model.rs 的 camelCase 序列化保持一致，密码不进入账户列表或本地偏好。
export interface Account {
  id: string;
  email: string;
  login: string;
  name: string;
  color: string;
  signature: string;
  imapHost: string;
  imapPort: number;
  imapTls: boolean;
  smtpHost: string;
  smtpPort: number;
  smtpTls: boolean;
  proxy: Proxy;
}
export interface FileData {
  name: string;
  mime: string;
  data: string;
}
export interface Draft {
  accountId: string;
  to: string;
  cc: string;
  bcc: string;
  subject: string;
  text: string;
  html: string;
  files: FileData[];
  replyId: string | null;
}
export interface Folder {
  path: string;
  name: string;
  kind: string;
  unread: number;
}
export interface Mail {
  id: number;
  accountId: string;
  folder: string;
  sender: string;
  address: string;
  subject: string;
  preview: string;
  date: number;
  read: boolean;
  starred: boolean;
  attachments: number;
}
export interface Detail {
  messageId: string | null;
  replyTo: string;
  to: string;
  cc: string;
  bcc: string;
  text: string;
  html: string;
  files: string[];
}
export interface Job {
  id: string;
  email: string;
  subject: string;
  due: number;
  status: string;
}
