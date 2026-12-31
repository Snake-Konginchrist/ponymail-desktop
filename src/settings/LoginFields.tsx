import { useState } from "react";
import { Eye, EyeOff } from "lucide-react";
import type { Draft } from "./account";
import { t } from "../i18n";

interface FieldProps {
  draft: Draft;
  update: (values: Partial<Draft>) => void;
}

export function EmailField({
  draft,
  update,
  fixed,
}: FieldProps & { fixed: boolean }) {
  return (
    <label>
      {t("邮箱地址")}
      <input
        data-initial={!fixed || undefined}
        type="email"
        name="email"
        placeholder="name@example.com"
        readOnly={fixed}
        required
        value={draft.email}
        onChange={(e) => update({ email: e.target.value })}
      />
    </label>
  );
}

export function LoginField({ draft, update }: FieldProps) {
  return (
    <label>
      {t("登录用户名")}
      <input
        name="login"
        placeholder={t("留空使用完整邮箱地址")}
        value={draft.login}
        onChange={(e) => update({ login: e.target.value })}
      />
    </label>
  );
}

interface PasswordProps {
  id: string;
  value: string;
  onChange: (value: string) => void;
  required: boolean;
  editing: boolean;
}

export function PasswordField({
  id,
  value,
  onChange,
  required,
  editing,
}: PasswordProps) {
  const [visible, setVisible] = useState(false);
  return (
    <div>
      <label htmlFor={id}>{t("密码或授权码")}</label>
      <div className="pm-settings-password">
        <input
          id={id}
          name="password"
          type={visible ? "text" : "password"}
          required={required}
          placeholder={
            !required
              ? t("留空保留原密码")
              : editing
                ? t("登录名或服务器已变更，请重新输入")
                : t("输入密码或授权码")
          }
          value={value}
          onChange={(e) => onChange(e.target.value)}
        />
        <button
          type="button"
          className="pm-settings-icon"
          aria-label={visible ? t("隐藏密码") : t("显示密码")}
          onClick={() => setVisible(!visible)}
        >
          {visible ? <EyeOff /> : <Eye />}
        </button>
      </div>
      <small>
        {t("开启过二次验证的邮箱，请填服务商提供的客户端专用密码。")}
      </small>
    </div>
  );
}
