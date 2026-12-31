import type { Account } from "../models";
import { t } from "../i18n";

/** 打开设置时显示的页面：账户标识、"add"（添加邮箱）或 "general"（通用）。 */
export type Target = string;

// 编辑期间保留打开时的账户快照，后台刷新列表不会重置草稿或密码。
export type Page =
  | { kind: "general" }
  | { kind: "form"; original?: Account }
  | { kind: "remove"; account: Account }
  | { kind: "clear" };

export function pageFor(target: Target, accounts: Account[]): Page {
  if (target === "add") return { kind: "form" };
  const original = accounts.find((a) => a.id === target);
  return original ? { kind: "form", original } : { kind: "general" };
}

/** 页面标题，以及左侧应当标为当前的一项。 */
export function describe(page: Page): { title: string; current: Target } {
  switch (page.kind) {
    case "form":
      return page.original
        ? { title: page.original.email, current: page.original.id }
        : { title: t("添加邮箱"), current: "add" };
    case "remove":
      return { title: t("移除邮箱"), current: page.account.id };
    case "clear":
      return { title: t("清除本地缓存"), current: "general" };
    default:
      return { title: t("通用"), current: "general" };
  }
}
