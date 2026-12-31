import { useState, type FormEvent } from "react";
import type { Account } from "../models";
import {
  draftFor,
  needsPassword,
  needsProxyPassword,
  type Draft,
} from "./account";
import { validate } from "./validate";
import Disclosure from "./Disclosure";
import { EmailField, LoginField, PasswordField } from "./LoginFields";
import ProfileFields from "./ProfileFields";
import ProxyFields from "./ProxyFields";
import ServerFields, { ProviderField } from "./ServerFields";
import { t } from "../i18n";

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
      // 错误字段可能在收起的分组里或滚动区域之外。先展开，聚焦后由浏览器滚动过去。
      const field = event.currentTarget.elements.namedItem(result.field);
      if (field instanceof HTMLElement) {
        const group = field.closest("details");
        if (group) group.open = true;
        field.focus();
      }
      return;
    }
    // 空字符串表示不修改原密码；不能裁剪真实密码中的空格。
    // 没有用户名时代理密码没有意义，不提交残留的输入。
    const { enabled, user } = result.account.proxy;
    void save(result.account, password, enabled && user ? proxyPassword : "");
  }

  const email = <EmailField draft={draft} update={update} fixed={!!original} />;
  const login = <LoginField draft={draft} update={update} />;
  const secret = (
    <PasswordField
      id={id + "-password"}
      value={password}
      onChange={(value) => {
        setError("");
        setPassword(value);
      }}
      required={required}
      editing={!!original}
    />
  );
  const provider = <ProviderField draft={draft} update={update} />;
  const hosts = [draft.imapHost, draft.smtpHost].filter(Boolean).join(t("，"));

  return (
    <form id={id} onSubmit={submit} noValidate autoComplete="off">
      <fieldset disabled={busy} className="pm-settings-fields">
        {!original && (
          <>
            {email}
            {secret}
            {provider}
          </>
        )}
        <div className="pm-settings-sections">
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
          {original && (
            <Disclosure
              title={t("登录信息")}
              summary={required ? t("需要重新输入密码") : t("密码已保存")}
            >
              {email}
              {login}
              {secret}
            </Disclosure>
          )}
          <Disclosure
            title={original ? t("服务器") : t("服务器和登录名")}
            summary={hosts || t("选择服务商后填入，也可手动填写")}
          >
            {original ? provider : login}
            <ServerFields draft={draft} update={update} />
          </Disclosure>
          <Disclosure
            title={t("名称、颜色和签名")}
            summary={draft.name || t("选填")}
          >
            <ProfileFields draft={draft} update={update} />
          </Disclosure>
        </div>
      </fieldset>
    </form>
  );
}
