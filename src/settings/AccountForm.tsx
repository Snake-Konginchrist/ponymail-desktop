import { useState, type FormEvent } from "react";
import { Eye, EyeOff } from "lucide-react";
import type { Account } from "../models";
import {
  draftFor,
  needsPassword,
  needsProxyPassword,
  validate,
  type Draft,
} from "./account";
import ProxyFields from "./ProxyFields";
import ServerFields from "./ServerFields";

interface Props {
  id: string;
  original?: Account;
  accounts: Account[];
  busy: boolean;
  setError: (message: string) => void;
  save: (
    account: Account,
    password: string,
    proxyPassword: string,
  ) => Promise<void>;
}

export default function AccountForm({
  id,
  original,
  accounts,
  busy,
  setError,
  save,
}: Props) {
  const [draft, setDraft] = useState(() => draftFor(original));
  // 密码只在当前表单生命周期内存在，绝不合并进账户对象，也不读取已保存的密码。
  const [password, setPassword] = useState("");
  const [proxyPassword, setProxyPassword] = useState("");
  const [visible, setVisible] = useState(false);
  const required = needsPassword(draft, original);

  function update(values: Partial<Draft>) {
    setError("");
    setDraft((current) => ({ ...current, ...values }));
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const result = validate(draft, password, proxyPassword, accounts, original);
    if ("message" in result) {
      setError(result.message);
      // 小窗中错误字段可能在滚动区域之外，聚焦后由浏览器滚动至该输入框。
      const field = event.currentTarget.elements.namedItem(result.field);
      if (field instanceof HTMLElement) field.focus();
      return;
    }
    // 空字符串表示不修改原密码；不能裁剪真实密码中的空格。
    // 没有用户名时代理密码没有意义，不提交残留的输入。
    const { enabled, user } = result.account.proxy;
    void save(result.account, password, enabled && user ? proxyPassword : "");
  }

  return (
    <form id={id} onSubmit={submit} noValidate autoComplete="off">
      <fieldset disabled={busy} className="pm-settings-fields">
        <div className="pm-settings-pair">
          <label>
            邮箱地址
            <input
              data-initial={!original || undefined}
              type="email"
              name="email"
              placeholder="name@example.com"
              readOnly={!!original}
              required
              value={draft.email}
              onChange={(e) => update({ email: e.target.value })}
            />
          </label>
          <label>
            登录用户名
            <input
              data-initial={!!original || undefined}
              name="login"
              placeholder="留空使用完整邮箱地址"
              value={draft.login}
              onChange={(e) => update({ login: e.target.value })}
            />
          </label>
        </div>

        <div>
          <label htmlFor={id + "-password"}>应用密码</label>
          <div className="pm-settings-password">
            <input
              id={id + "-password"}
              name="password"
              type={visible ? "text" : "password"}
              required={required}
              placeholder={
                !required
                  ? "留空保留原密码"
                  : original
                    ? "登录名或服务器已变更，请重新输入"
                    : "输入应用密码或授权码"
              }
              value={password}
              onChange={(e) => {
                setError("");
                setPassword(e.target.value);
              }}
            />
            <button
              type="button"
              className="pm-settings-icon"
              aria-label={visible ? "隐藏密码" : "显示密码"}
              onClick={() => setVisible(!visible)}
            >
              {visible ? <EyeOff /> : <Eye />}
            </button>
          </div>
          <small>已开启二次验证？请使用邮箱服务商提供的客户端专用密码。</small>
        </div>

        <ServerFields draft={draft} update={update} />

        <ProxyFields
          draft={draft}
          update={update}
          password={proxyPassword}
          setPassword={(value) => {
            setError("");
            setProxyPassword(value);
          }}
          required={needsProxyPassword(draft, original)}
        />

        <div className="pm-settings-profile">
          <label>
            发件人名称
            <input
              name="name"
              value={draft.name}
              placeholder="选填"
              onChange={(e) => update({ name: e.target.value })}
            />
          </label>
          <label>
            账户颜色
            <input
              type="color"
              name="color"
              value={draft.color}
              onChange={(e) => update({ color: e.target.value })}
            />
          </label>
        </div>
        <label>
          邮件签名
          <textarea
            rows={2}
            name="signature"
            placeholder="选填，可输入多行"
            value={draft.signature}
            onChange={(e) => update({ signature: e.target.value })}
          />
        </label>
      </fieldset>
    </form>
  );
}
