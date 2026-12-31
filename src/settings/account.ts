import type { Account, Proxy } from "../models";

// 表单必须区分「尚未选择」与 false（强制 STARTTLS），也不能把空端口转成 0。
// 只有通过校验后才向外部提交具有数字端口、布尔加密标记的 Account。
type Protocol = "imap" | "smtp";
type ServerKey = `${Protocol}${"Host" | "Port" | "Tls"}`;
export type Servers = Pick<Account, ServerKey>;
export type ProxyDraft = Omit<Proxy, "port"> & { port: string };
export type Draft = Omit<Account, ServerKey | "proxy"> & {
  imapHost: string;
  imapPort: string;
  imapTls: boolean | "";
  smtpHost: string;
  smtpPort: string;
  smtpTls: boolean | "";
  proxy: ProxyDraft;
};

export function draftFor(account?: Account): Draft {
  if (account) {
    return {
      ...account,
      imapPort: String(account.imapPort),
      smtpPort: String(account.smtpPort),
      proxy: {
        ...account.proxy,
        // 0 表示从未填写。
        port: account.proxy.port ? String(account.proxy.port) : "",
      },
    };
  }
  return {
    id: "",
    email: "",
    login: "",
    name: "",
    color: "#1466ea",
    signature: "",
    imapHost: "",
    imapPort: "",
    imapTls: "",
    smtpHost: "",
    smtpPort: "",
    smtpTls: "",
    proxy: {
      enabled: false,
      kind: "socks5",
      host: "",
      port: "",
      user: "",
      smtp: true,
    },
  };
}

// 选择服务商是明确的整体设置，因此会覆盖已填写的服务器。
export function serverFields(servers: Servers): Partial<Draft> {
  return {
    ...servers,
    imapPort: String(servers.imapPort),
    smtpPort: String(servers.smtpPort),
  };
}

// 只由用户点击按钮调用。逐项补空，不覆盖手填值、已有账户设置或登录用户名。
export function fillBlanks(draft: Draft, preset: Servers): Draft {
  return {
    ...draft,
    imapHost: draft.imapHost || preset.imapHost,
    imapPort: draft.imapPort || String(preset.imapPort),
    imapTls: draft.imapTls === "" ? preset.imapTls : draft.imapTls,
    smtpHost: draft.smtpHost || preset.smtpHost,
    smtpPort: draft.smtpPort || String(preset.smtpPort),
    smtpTls: draft.smtpTls === "" ? preset.smtpTls : draft.smtpTls,
  };
}

// 比较最终提交的连接参数，而非“曾编辑过”标志。改回原值即可继续沿用原密码。
export function needsPassword(draft: Draft, original?: Account) {
  return (
    !original ||
    // 后端把空登录名解析为完整邮箱，因此清空等于邮箱的登录名不算换账号。
    (draft.login.trim() || draft.email.trim()) !==
      (original.login || original.email) ||
    (["imap", "smtp"] as const).some(
      (p) =>
        draft[`${p}Host`].trim() !== original[`${p}Host`] ||
        Number(draft[`${p}Port`]) !== original[`${p}Port`] ||
        draft[`${p}Tls`] !== original[`${p}Tls`],
    )
  );
}

// 代理密码只属于原来的地址和用户名，改动后必须重新输入，与后端规则一致。
export function needsProxyPassword({ proxy }: Draft, original?: Account) {
  const old = original?.proxy;
  return (
    proxy.enabled &&
    !!proxy.user.trim() &&
    !(
      old &&
      old.kind === proxy.kind &&
      old.host === proxy.host.trim() &&
      old.port === Number(proxy.port) &&
      old.user === proxy.user.trim()
    )
  );
}
