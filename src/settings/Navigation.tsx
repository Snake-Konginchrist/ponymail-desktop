import { Plus, SlidersHorizontal } from "lucide-react";
import AccountTile from "../AccountTile";
import type { Account } from "../models";
import { t } from "../i18n";

interface Props {
  accounts: Account[];
  current: string;
  busy: boolean;
  open: (target: string) => void;
}

export default function Navigation({ accounts, current, busy, open }: Props) {
  const item = (target: string) => ({
    disabled: busy,
    "aria-current": current === target || undefined,
    onClick: () => open(target),
  });
  return (
    <nav className="pm-settings-nav" aria-label={t("设置分类")}>
      <strong>{t("设置")}</strong>
      <h3>{t("邮箱账户")}</h3>
      {accounts.map((account) => (
        <button
          key={account.id}
          {...item(account.id)}
          aria-label={t("编辑 {{email}}", { email: account.email })}
          title={account.email}
        >
          <AccountTile account={account} />
          <span>{account.email}</span>
        </button>
      ))}
      <button {...item("add")}>
        <Plus />
        <span>{t("添加邮箱")}</span>
      </button>
      <h3>{t("应用")}</h3>
      <button {...item("general")}>
        <SlidersHorizontal />
        <span>{t("通用")}</span>
      </button>
    </nav>
  );
}
