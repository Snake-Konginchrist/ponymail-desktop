import { useState } from "react";
import { ChevronDown } from "lucide-react";
import AccountTile from "../AccountTile";
import type { Account, Draft } from "../models";
import { t } from "../i18n";

interface Props {
  accounts: Account[];
  draft: Draft;
  edit: (patch: Partial<Draft>) => void;
}

// i18n: "收件人", "抄送", "密送"
const labels = { to: "收件人", cc: "抄送", bcc: "密送" };
type Field = keyof typeof labels;

export default function Envelope({ accounts, draft, edit }: Props) {
  const [extra, setExtra] = useState({ cc: !!draft.cc, bcc: !!draft.bcc });
  const sender = accounts.find((account) => account.id === draft.accountId);

  function field(key: Field) {
    return (
      <div className="compose-line" key={key}>
        <label htmlFor={"compose-" + key}>{t(labels[key])}</label>
        <input
          id={"compose-" + key}
          data-compose-focus={key === "to" && !draft.to ? "" : undefined}
          autoComplete="off"
          spellCheck={false}
          inputMode="email"
          placeholder={
            key === "to" ? t("多个地址用逗号分隔") : t("输入邮箱地址")
          }
          value={draft[key]}
          onChange={(event) => edit({ [key]: event.target.value })}
        />
        {key === "to" &&
          (["cc", "bcc"] as const).map((name) => (
            <button
              type="button"
              key={name}
              className="compose-add"
              aria-expanded={extra[name]}
              aria-controls={"compose-" + name}
              disabled={!!draft[name]}
              title={draft[name] ? t("清空地址后可收起") : t(labels[name])}
              onClick={() => setExtra({ ...extra, [name]: !extra[name] })}
            >
              {t(labels[name])}
            </button>
          ))}
      </div>
    );
  }

  return (
    <section className="compose-envelope" aria-label={t("信件信息")}>
      <div className="compose-line">
        <label htmlFor="compose-account">{t("发件人")}</label>
        <div className="compose-sender">
          <AccountTile account={sender} />
          <select
            id="compose-account"
            value={sender?.id ?? ""}
            onChange={(event) => edit({ accountId: event.target.value })}
          >
            {!sender && (
              <option disabled value="">
                {t("请选择发件账号")}
              </option>
            )}
            {accounts.map(({ id, name, email }) => (
              <option value={id} key={id}>
                {name ? name + " <" + email + ">" : email}
              </option>
            ))}
          </select>
          <ChevronDown size={14} aria-hidden="true" />
        </div>
      </div>
      {field("to")}
      {extra.cc && field("cc")}
      {extra.bcc && field("bcc")}
      <div className="compose-line">
        <label htmlFor="compose-subject">{t("主题")}</label>
        <input
          id="compose-subject"
          data-compose-focus={!draft.subject ? "" : undefined}
          placeholder={t("填写邮件主题")}
          value={draft.subject}
          onChange={(event) => edit({ subject: event.target.value })}
        />
      </div>
    </section>
  );
}
