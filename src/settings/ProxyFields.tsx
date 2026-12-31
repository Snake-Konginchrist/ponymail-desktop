import type { Draft, ProxyDraft } from "./account";

interface Props {
  draft: Draft;
  update: (values: Partial<Draft>) => void;
  password: string;
  setPassword: (value: string) => void;
  required: boolean;
}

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
    <section className="pm-settings-proxy">
      <div className="pm-settings-caption">
        <h3>收信代理 · IMAP</h3>
        <select
          name="proxyKind"
          aria-label="收信代理类型"
          value={proxy.enabled ? proxy.kind : ""}
          onChange={(e) => {
            // 关闭时保留已填写的地址，方便再次启用。
            const kind = e.target.value as ProxyDraft["kind"] | "";
            change(kind ? { enabled: true, kind } : { enabled: false });
          }}
        >
          <option value="">不使用，直接连接</option>
          <option value="http">HTTP 代理</option>
          <option value="socks5">SOCKS5 代理</option>
        </select>
      </div>
      {proxy.enabled && (
        <>
          <div className="pm-settings-profile">
            <label>
              代理地址
              <input
                name="proxyHost"
                required
                spellCheck={false}
                placeholder="例如 127.0.0.1"
                value={proxy.host}
                onChange={(e) => change({ host: e.target.value })}
              />
            </label>
            <label>
              端口
              <input
                name="proxyPort"
                aria-label="代理端口"
                required
                inputMode="numeric"
                value={proxy.port}
                onChange={(e) => change({ port: e.target.value })}
              />
            </label>
          </div>
          <div className="pm-settings-pair">
            <label>
              代理用户名
              <input
                name="proxyUser"
                placeholder="选填"
                value={proxy.user}
                onChange={(e) => change({ user: e.target.value })}
              />
            </label>
            <label>
              代理密码
              <input
                name="proxyPassword"
                type="password"
                disabled={!proxy.user.trim()}
                required={required}
                placeholder={
                  !proxy.user.trim()
                    ? "填写用户名后输入"
                    : required
                      ? "输入代理密码"
                      : "留空保留原密码"
                }
                value={password}
                onChange={(e) => setPassword(e.target.value)}
              />
            </label>
          </div>
          <small>只用于此账户收信，发信仍直接连接发件服务器。</small>
        </>
      )}
    </section>
  );
}
