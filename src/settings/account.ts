import type { Account, Proxy } from "../models";
import catalog from "./providers.json";

// 表单必须区分「尚未选择」与 false（强制 STARTTLS），也不能把空端口转成 0。
// 只有通过校验后才向外部提交具有数字端口、布尔加密标记的 Account。
type Protocol = "imap" | "smtp";
type ServerKey = `${Protocol}${"Host" | "Port" | "Tls"}`;
type Servers = Pick<Account, ServerKey>;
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
    proxy: { enabled: false, kind: "socks5", host: "", port: "", user: "" },
  };
}

// 服务商信息只在 providers.json 中维护，不查询网络、不猜测未知域名。
// domains 为空表示企业邮箱：各公司使用自己的域名，只能由用户在表单中选择。
interface Provider {
  name: string;
  domains: string[];
  servers: Servers;
}
export const providers: Provider[] = catalog;

export function presetFor(email: string) {
  const domain = /^[^@\s]+@([^@\s]+)$/.exec(email.trim())?.[1].toLowerCase();
  if (!domain) return undefined;
  return providers.find((p) => p.domains.includes(domain))?.servers;
}

// 从当前填写内容反推所选服务商。手动改过任何一项后不再显示为该服务商。
export function providerOf(draft: Draft) {
  return providers.find(({ servers }) =>
    (Object.keys(servers) as ServerKey[]).every(
      (key) => String(draft[key]) === String(servers[key]),
    ),
  );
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

function validHost(host: string) {
  return (
    host.length <= 253 &&
    host
      .split(".")
      .every((part) => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/i.test(part))
  );
}

type Result =
  | { account: Account }
  | {
      field:
        | keyof Draft
        | "password"
        | "proxyHost"
        | "proxyPort"
        | "proxyUser"
        | "proxyPassword";
      message: string;
    };

function validPort(port: string) {
  return /^\d+$/.test(port) && Number(port) >= 1 && Number(port) <= 65535;
}

export function validate(
  draft: Draft,
  password: string,
  proxyPassword: string,
  accounts: Account[],
  original?: Account,
): Result {
  const email = draft.email.trim();
  const login = draft.login.trim();
  const domain = email.split("@")[1];
  if (!/^[^\s@<>]+@[^\s@]+\.[^\s@]+$/.test(email) || !validHost(domain)) {
    return { field: "email", message: "请输入完整的邮箱地址。" };
  }
  if (
    accounts.some(
      (a) =>
        a.id !== original?.id && a.email.toLowerCase() === email.toLowerCase(),
    )
  ) {
    return { field: "email", message: "此邮箱已添加，请在账户列表中编辑。" };
  }
  if (/[\r\n\0]/.test(login)) {
    return { field: "login", message: "登录用户名不能包含换行或空字符。" };
  }
  if (
    (needsPassword(draft, original) || password.length > 0) &&
    !password.trim()
  ) {
    return {
      field: "password",
      message: original
        ? "请输入有效的应用密码，修改登录名或服务器后需重新验证。"
        : "请输入应用密码或授权码。",
    };
  }
  for (const p of ["imap", "smtp"] as const) {
    const label = p.toUpperCase();
    const port = draft[`${p}Port`];
    if (!validHost(draft[`${p}Host`].trim())) {
      return {
        field: `${p}Host`,
        message: `请输入有效的 ${label} 主机名，不包含协议或端口。`,
      };
    }
    if (!validPort(port)) {
      return {
        field: `${p}Port`,
        message: `${label} 端口必须是 1 到 65535 之间的整数。`,
      };
    }
    if (draft[`${p}Tls`] === "") {
      return { field: `${p}Tls`, message: `请选择 ${label} 加密方式。` };
    }
  }
  const { proxy } = draft;
  const proxyUser = proxy.user.trim();
  if (proxy.enabled) {
    if (!validHost(proxy.host.trim())) {
      return {
        field: "proxyHost",
        message: "请输入有效的代理地址，不包含协议或端口。",
      };
    }
    if (!validPort(proxy.port)) {
      return {
        field: "proxyPort",
        message: "代理端口必须是 1 到 65535 之间的整数。",
      };
    }
    if (proxy.kind === "http" && proxyUser.includes(":")) {
      return {
        field: "proxyUser",
        message: "HTTP 代理的用户名不能包含冒号。",
      };
    }
    if (needsProxyPassword(draft, original) && !proxyPassword) {
      return { field: "proxyPassword", message: "请输入代理密码。" };
    }
  }
  return {
    account: {
      ...draft,
      email,
      // 留空的登录名由后端回退到完整邮箱，不在前端将这个默认值写入账户。
      login,
      name: draft.name.trim(),
      imapHost: draft.imapHost.trim(),
      imapPort: Number(draft.imapPort),
      imapTls: draft.imapTls === true,
      smtpHost: draft.smtpHost.trim(),
      smtpPort: Number(draft.smtpPort),
      smtpTls: draft.smtpTls === true,
      proxy: {
        ...proxy,
        host: proxy.host.trim(),
        user: proxyUser,
        // 关闭代理时端口可能没有填写或填写有误，不影响保存账户。
        port: validPort(proxy.port) ? Number(proxy.port) : 0,
      },
    },
  };
}
