import { useState } from "react";
import { LoaderCircle, Lock } from "lucide-react";
import AccountForm from "./settings/AccountForm";
import type { Account } from "./models";
import "./welcome.css";
import { t } from "./i18n";
import { errorText } from "./errors";

// 首次启动直接添加邮箱，由邮箱服务商验证，无需创建 Pony Mail 账号。
// 与设置页共用同一份表单、校验与显式补全规则，避免两个入口逐渐产生配置差异。
export default function Welcome({
  save,
}: {
  save: (a: Account, password: string, proxyPassword: string) => Promise<void>;
}) {
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  return (
    <main className="setup">
      <div className="pm-settings setup-card">
        <h2>{t("添加邮箱")}</h2>
        <p>{t("用邮箱自己的账号登录，不需要注册小马邮箱账号。")}</p>
        <AccountForm
          id="connect"
          accounts={[]}
          busy={busy}
          setError={setError}
          save={async (a, p, proxyPassword) => {
            setBusy(true);
            try {
              await save(a, p, proxyPassword);
            } catch (e) {
              setError(errorText(e));
            } finally {
              setBusy(false);
            }
          }}
        />
        {error && (
          <div role="alert" className="pm-settings-error">
            {error}
          </div>
        )}
        <button
          form="connect"
          type="submit"
          disabled={busy}
          className="pm-settings-primary"
        >
          {busy && <LoaderCircle className="pm-settings-spin" />}
          {busy ? t("正在验证收发服务器…") : t("验证并添加")}
        </button>
        <small>
          <Lock />
          {t("密码保存在系统钥匙串或凭据管理器")}
        </small>
      </div>
    </main>
  );
}
