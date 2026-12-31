import type { Draft, ProxyDraft } from "./account";
import { t } from "../i18n";

interface Props {
  draft: Draft;
  update: (values: Partial<Draft>) => void;
  password: string;
  setPassword: (value: string) => void;
  required: boolean;
}

// i18n: "不使用"
const kinds = [
  { value: "", label: "不使用" },
  { value: "http", label: "HTTP" },
  { value: "socks5", label: "SOCKS5" },
] as const;

// 代理是常用设置，始终展开。不使用时地址和端口置灰，仍能看到填在哪里。
export default function ProxyFields({
  draft: { proxy },
  update,
  password,
  setPassword,
  required,
}: Props) {
  const change = (values: Partial<ProxyDraft>) =>
    update({ proxy: { ...proxy, ...values } });
  return (
    <section className="pm-settings-proxy" aria-label={t("代理")}>
      <div className="pm-settings-caption">
        <h3>{t("代理")}</h3>
        <small>{t("只用于这个邮箱")}</small>
      </div>
      <div
        className="pm-settings-kinds"
        role="radiogroup"
        aria-label={t("代理类型")}
      >
        {kinds.map(({ value, label }) => {
          const chosen = (proxy.enabled ? proxy.kind : "") === value;
          return (
            <label key={value}>
              <input
                type="radio"
                name="proxyKind"
                value={value}
                checked={chosen}
                // 关闭时保留已填写的地址，方便再次启用。
                onChange={() =>
                  change(
                    value ? { enabled: true, kind: value } : { enabled: false },
                  )
                }
              />
              {t(label)}
            </label>
          );
        })}
      </div>
      <div className="pm-settings-profile">
        <label>
          {t("代理地址")}
          <input
            name="proxyHost"
            required={proxy.enabled}
            disabled={!proxy.enabled}
            spellCheck={false}
            placeholder={t("例如 127.0.0.1")}
            value={proxy.host}
            onChange={(e) => change({ host: e.target.value })}
          />
        </label>
        <label>
          {t("端口")}
          <input
            name="proxyPort"
            aria-label={t("代理端口")}
            required={proxy.enabled}
            disabled={!proxy.enabled}
            inputMode="numeric"
            placeholder="1080"
            value={proxy.port}
            onChange={(e) => change({ port: e.target.value })}
          />
        </label>
      </div>
      {proxy.enabled && (
        <>
          <div className="pm-settings-pair">
            <label>
              {t("代理用户名")}
              <input
                name="proxyUser"
                placeholder={t("选填")}
                value={proxy.user}
                onChange={(e) => change({ user: e.target.value })}
              />
            </label>
            <label>
              {t("代理密码")}
              <input
                name="proxyPassword"
                type="password"
                disabled={!proxy.user.trim()}
                required={required}
                placeholder={
                  !proxy.user.trim()
                    ? t("填写用户名后输入")
                    : required
                      ? t("输入代理密码")
                      : t("留空保留原密码")
                }
                value={password}
                onChange={(e) => setPassword(e.target.value)}
              />
            </label>
          </div>
          <label className="pm-settings-check">
            <input
              name="proxySmtp"
              type="checkbox"
              checked={proxy.smtp}
              onChange={(e) => change({ smtp: e.target.checked })}
            />
            {t("发信也使用这个代理")}
          </label>
        </>
      )}
    </section>
  );
}
