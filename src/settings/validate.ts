import type { Account } from "../models";
import { needsPassword, needsProxyPassword, type Draft } from "./account";
import { t } from "../i18n";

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
    return { field: "email", message: t("请输入完整的邮箱地址。") };
  }
  if (
    accounts.some(
      (a) =>
        a.id !== original?.id && a.email.toLowerCase() === email.toLowerCase(),
    )
  ) {
    return { field: "email", message: t("此邮箱已添加，请在账户列表中编辑。") };
  }
  if (/[\r\n\0]/.test(login)) {
    return { field: "login", message: t("登录用户名不能包含换行或空字符。") };
  }
  if (
    (needsPassword(draft, original) || password.length > 0) &&
    !password.trim()
  ) {
    return {
      field: "password",
      message: original
        ? t("请输入有效的应用密码，修改登录名或服务器后需重新验证。")
        : t("请输入应用密码或授权码。"),
    };
  }
  for (const p of ["imap", "smtp"] as const) {
    const imap = p === "imap";
    const port = draft[`${p}Port`];
    if (!validHost(draft[`${p}Host`].trim())) {
      return {
        field: `${p}Host`,
        message: imap
          ? t("请输入有效的 IMAP 主机名，不包含协议或端口。")
          : t("请输入有效的 SMTP 主机名，不包含协议或端口。"),
      };
    }
    if (!validPort(port)) {
      return {
        field: `${p}Port`,
        message: imap
          ? t("IMAP 端口必须是 1 到 65535 之间的整数。")
          : t("SMTP 端口必须是 1 到 65535 之间的整数。"),
      };
    }
    if (draft[`${p}Tls`] === "") {
      return {
        field: `${p}Tls`,
        message: imap
          ? t("请选择 IMAP 加密方式。")
          : t("请选择 SMTP 加密方式。"),
      };
    }
  }
  const { proxy } = draft;
  const proxyUser = proxy.user.trim();
  if (proxy.enabled) {
    if (!validHost(proxy.host.trim())) {
      return {
        field: "proxyHost",
        message: t("请输入有效的代理地址，不包含协议或端口。"),
      };
    }
    if (!validPort(proxy.port)) {
      return {
        field: "proxyPort",
        message: t("代理端口必须是 1 到 65535 之间的整数。"),
      };
    }
    if (proxy.kind === "http" && proxyUser.includes(":")) {
      return {
        field: "proxyUser",
        message: t("HTTP 代理的用户名不能包含冒号。"),
      };
    }
    if (needsProxyPassword(draft, original) && !proxyPassword) {
      return { field: "proxyPassword", message: t("请输入代理密码。") };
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
