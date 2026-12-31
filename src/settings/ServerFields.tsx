import { WandSparkles } from "lucide-react";
import {
  fillBlanks,
  presetFor,
  providerOf,
  providers,
  serverFields,
  type Draft,
} from "./account";

interface Props {
  draft: Draft;
  update: (values: Partial<Draft>) => void;
}

export default function ServerFields({ draft, update }: Props) {
  // 邮箱变化只影响按钮是否可用，不产生任何写入；点击时仍以当前草稿为准。
  const preset = presetFor(draft.email);
  const protocols = ["imap", "smtp"] as const;
  const incomplete = protocols.some(
    (p) => !draft[`${p}Host`] || !draft[`${p}Port`] || draft[`${p}Tls`] === "",
  );
  return (
    <section className="pm-settings-servers">
      <div className="pm-settings-caption">
        <h3>邮件服务器</h3>
        <select
          name="provider"
          aria-label="邮箱服务商"
          value={providerOf(draft)?.name ?? ""}
          onChange={(e) => {
            const chosen = providers.find((p) => p.name === e.target.value);
            if (chosen) update(serverFields(chosen.servers));
          }}
        >
          <option value="" disabled>
            选择服务商
          </option>
          {providers.map(({ name }) => (
            <option key={name}>{name}</option>
          ))}
        </select>
        <button
          type="button"
          className="pm-settings-link"
          disabled={!preset || !incomplete}
          title={
            !preset
              ? "未匹配到本地预设，请选择服务商或手动填写"
              : "仅填写空白的服务器、端口和加密方式"
          }
          onClick={() => preset && update(fillBlanks(draft, preset))}
        >
          <WandSparkles />
          补全空白项
        </button>
      </div>
      {protocols.map((p) => {
        const host = `${p}Host` as const;
        const port = `${p}Port` as const;
        const tls = `${p}Tls` as const;
        const label = p.toUpperCase();
        return (
          <div key={p} className="pm-settings-protocol">
            <label>
              {p === "imap" ? "收件" : "发件"}服务器 · {label}
              <input
                name={host}
                required
                spellCheck={false}
                value={draft[host]}
                onChange={(e) => update({ [host]: e.target.value })}
              />
            </label>
            <label>
              端口
              <input
                name={port}
                aria-label={`${label} 端口`}
                required
                inputMode="numeric"
                value={draft[port]}
                onChange={(e) => update({ [port]: e.target.value })}
              />
            </label>
            <label>
              加密方式
              <select
                name={tls}
                required
                aria-label={`${label} 加密方式`}
                value={String(draft[tls])}
                onChange={(e) => {
                  // 空选项可恢复手填前的状态，不提供明文传输选项。
                  const value = e.target.value;
                  update({ [tls]: value === "" ? "" : value === "true" });
                }}
              >
                <option value="">请选择</option>
                <option value="true">隐式 TLS</option>
                <option value="false">强制 STARTTLS</option>
              </select>
            </label>
          </div>
        );
      })}
    </section>
  );
}
