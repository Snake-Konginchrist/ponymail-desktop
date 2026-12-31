import {
  Bell,
  ChevronRight,
  HardDrive,
  Mail,
  Monitor,
  Moon,
  Plus,
  Sun,
  Trash2,
} from "lucide-react";
import type { Account } from "../models";
import type { SettingsProps } from "./Settings";

type Props = Pick<
  SettingsProps,
  "accounts" | "theme" | "onTheme" | "notifications" | "onNotifications"
> & {
  edit: (original?: Account) => void;
  remove: (account: Account) => void;
  clear: () => void;
};

const themes = [
  { value: "system", label: "跟随系统", Icon: Monitor },
  { value: "light", label: "浅色", Icon: Sun },
  { value: "dark", label: "深色", Icon: Moon },
];

// 列表与偏好均由父组件提供真实状态。设置页不另存副本，外部更新能立即反映到界面。
export default function Preferences({
  accounts,
  edit,
  remove,
  clear,
  theme,
  onTheme,
  notifications,
  onNotifications,
}: Props) {
  return (
    <>
      <div className="pm-settings-caption">
        <h3>邮箱账户</h3>
        <button
          className="pm-settings-link"
          onClick={() => edit()}
          data-initial
        >
          <Plus />
          添加账户
        </button>
      </div>
      <div className="pm-settings-group">
        {!accounts.length && (
          <div className="pm-settings-empty">
            <Mail />
            尚未添加邮箱账户
          </div>
        )}
        {accounts.map((account) => (
          <div className="pm-settings-row" key={account.id}>
            <button
              className="pm-settings-account"
              aria-label={`编辑 ${account.email}`}
              onClick={() => edit(account)}
            >
              <span
                className="pm-settings-avatar"
                style={{ color: account.color }}
              >
                <Mail />
              </span>
              <span className="pm-settings-identity">
                <strong>{account.name || account.email}</strong>
                {account.name && <small>{account.email}</small>}
              </span>
              <ChevronRight />
            </button>
            {/* 移除按钮与编辑按钮并列，避免嵌套交互元素和点击冒泡误入编辑页。 */}
            <button
              className="pm-settings-icon pm-settings-remove"
              aria-label={`移除 ${account.email}`}
              onClick={() => remove(account)}
            >
              <Trash2 />
            </button>
          </div>
        ))}
      </div>

      <div className="pm-settings-caption">
        <h3>通用</h3>
      </div>
      <div className="pm-settings-group">
        <div className="pm-settings-row pm-settings-appearance">
          <span>外观</span>
          <div className="pm-settings-segment" role="group" aria-label="主题">
            {themes.map(({ value, label, Icon }) => (
              <button
                key={value}
                aria-pressed={theme === value}
                onClick={() => onTheme(value)}
              >
                <Icon />
                {label}
              </button>
            ))}
          </div>
        </div>
        <div className="pm-settings-row">
          <Bell />
          新邮件通知
          <button
            className="pm-settings-switch"
            role="switch"
            aria-label="新邮件通知"
            aria-checked={notifications}
            onClick={() => onNotifications(!notifications)}
          />
        </div>
        <div className="pm-settings-row">
          <HardDrive />
          本地缓存
          <button className="pm-settings-secondary" onClick={clear}>
            清除缓存
          </button>
        </div>
      </div>
    </>
  );
}
