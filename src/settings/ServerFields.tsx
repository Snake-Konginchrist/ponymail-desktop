import { useState } from "react";
import { WandSparkles } from "lucide-react";
import { fillBlanks, serverFields, type Draft } from "./account";
import { groups, providerFor, providerNamed, providerOf } from "./providers";
import { t } from "../i18n";

interface Props {
  draft: Draft;
  update: (values: Partial<Draft>) => void;
}

const protocols = ["imap", "smtp"] as const;

export function ProviderField({ draft, update }: Props) {
  // 邮箱变化只影响按钮是否出现，不产生任何写入；点击时仍以当前草稿为准。
  const preset = providerFor(draft.email)?.servers;
  const [chosen, setChosen] = useState("");
  const incomplete = protocols.some(
    (p) => !draft[`${p}Host`] || !draft[`${p}Port`] || draft[`${p}Tls`] === "",
  );
  return (
    <div className="pm-settings-provider">
      <label htmlFor="pm-provider">{t("邮箱服务商")}</label>
      {preset && incomplete && (
        <button
          type="button"
          className="pm-settings-link"
          title={t("仅填写空白的服务器、端口和加密方式")}
          onClick={() => update(fillBlanks(draft, preset))}
        >
          <WandSparkles />
          {t("补全空白项")}
        </button>
      )}
      <select
        id="pm-provider"
        name="provider"
        value={providerOf(draft, chosen)?.name ?? ""}
        onChange={(e) => {
          const provider = providerNamed(e.target.value);
          if (!provider) return;
          setChosen(provider.name);
          update(serverFields(provider.servers));
        }}
      >
        <option value="" disabled>
          {t("选择服务商，或手动填写服务器")}
        </option>
        {groups
          .filter(({ providers }) => providers.length)
          .map(({ group, providers }) => (
            <optgroup key={group} label={t(group)}>
              {providers.map(({ name }) => (
                <option key={name} value={name}>
                  {t(name)}
                </option>
              ))}
            </optgroup>
          ))}
      </select>
    </div>
  );
}

export default function ServerFields({ draft, update }: Props) {
  return protocols.map((p) => {
    const host = `${p}Host` as const;
    const port = `${p}Port` as const;
    const tls = `${p}Tls` as const;
    const imap = p === "imap";
    return (
      <div key={p} className="pm-settings-protocol">
        <label>
          {imap ? t("收件服务器（IMAP）") : t("发件服务器（SMTP）")}
          <input
            name={host}
            required
            spellCheck={false}
            value={draft[host]}
            onChange={(e) => update({ [host]: e.target.value })}
          />
        </label>
        <label>
          {t("端口")}
          <input
            name={port}
            aria-label={imap ? t("IMAP 端口") : t("SMTP 端口")}
            required
            inputMode="numeric"
            value={draft[port]}
            onChange={(e) => update({ [port]: e.target.value })}
          />
        </label>
        <label>
          {t("加密方式")}
          <select
            name={tls}
            required
            aria-label={imap ? t("IMAP 加密方式") : t("SMTP 加密方式")}
            value={String(draft[tls])}
            onChange={(e) => {
              // 空选项可恢复手填前的状态，不提供明文传输选项。
              const value = e.target.value;
              update({ [tls]: value === "" ? "" : value === "true" });
            }}
          >
            <option value="">{t("请选择")}</option>
            <option value="true">{t("隐式 TLS")}</option>
            <option value="false">{t("强制 STARTTLS")}</option>
          </select>
        </label>
      </div>
    );
  });
}
