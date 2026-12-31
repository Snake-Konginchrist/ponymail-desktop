import { useState } from "react";
import { ArrowRight, LockKeyhole, LoaderCircle } from "lucide-react";
import AccountForm from "./settings/AccountForm";
import type { Account } from "./models";
import "./welcome.css";

// 首次启动直接向邮箱服务商验证，无需创建 PonyMail 账号。
// 与设置页共用同一份表单、校验与显式补全规则，避免两个入口逐渐产生配置差异。
export default function Welcome({
  save,
}: {
  save: (a: Account, password: string, proxyPassword: string) => Promise<void>;
}) {
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  return (
    <main className="welcome">
      <section className="sky">
        <div className="brand">PonyMail</div>
        <div className="intro">
          <h1>
            所有邮箱，
            <br />
            一处收发。
          </h1>
          <p>
            连接工作、学习和个人邮箱，
            <br />
            在统一收件箱里处理来信。
          </p>
        </div>
        <img className="hills" src="/hills.svg" alt="" />
        <img className="stamp" src="/pony.png" alt="小马邮差" />
        <div className="trust">
          <LockKeyhole size={15} />
          密码由系统钥匙串或凭据管理器保管
        </div>
      </section>
      <section className="entry">
        <div className="pm-settings first">
          <h2>连接你的邮箱</h2>
          <p>使用已有邮箱登录，支持 IMAP 收信和 SMTP 发信。</p>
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
                setError(String(e));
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
            {busy ? (
              <>
                <LoaderCircle className="pm-settings-spin" />
                正在验证收发服务器…
              </>
            ) : (
              <>
                验证并添加邮箱 <ArrowRight />
              </>
            )}
          </button>
        </div>
      </section>
    </main>
  );
}
