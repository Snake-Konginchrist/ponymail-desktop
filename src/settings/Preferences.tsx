import ReadonlyPermissions from "./ReadonlyPermissions";
import {
  Bell,
  Database,
  Languages,
  Monitor,
  Moon,
  Sun,
  SunMoon,
} from "lucide-react";
import type { SettingsProps } from "./Settings";
import UpdateRow from "./UpdateRow";
import { languageChoice, languages, setLanguage, t } from "../i18n";

type Props = Pick<
  SettingsProps,
  "theme" | "onTheme" | "notifications" | "onNotifications"
> & { clear: () => void };

// i18n: "跟随系统", "浅色", "深色"
const themes = [
  { value: "system", label: "跟随系统", Icon: Monitor },
  { value: "light", label: "浅色", Icon: Sun },
  { value: "dark", label: "深色", Icon: Moon },
];

// 偏好由父组件提供真实状态。设置页不另存副本，外部更新能立即反映到界面。
export default function Preferences({
  clear,
  theme,
  onTheme,
  notifications,
  onNotifications,
}: Props) {
  return (
    <div className="pm-settings-group">
      <div className="pm-settings-row pm-settings-appearance">
        <SunMoon />
        {t("外观")}
        <div
          className="pm-settings-segment"
          role="group"
          aria-label={t("主题")}
        >
          {themes.map(({ value, label, Icon }) => (
            <button
              key={value}
              data-initial={theme === value || undefined}
              aria-pressed={theme === value}
              onClick={() => onTheme(value)}
            >
              <Icon />
              {t(label)}
            </button>
          ))}
        </div>
      </div>
      <div className="pm-settings-row">
        <Languages />
        {t("语言")}
        <select
          aria-label={t("语言")}
          className="pm-settings-language"
          value={languageChoice()}
          onChange={(e) => setLanguage(e.target.value)}
        >
          <option value="">{t("跟随系统")}</option>
          {languages.map(({ code, name }) => (
            <option key={code} value={code}>
              {name}
            </option>
          ))}
        </select>
      </div>
      <div className="pm-settings-row">
        <Bell />
        {t("新邮件通知")}
        <button
          className="pm-settings-switch"
          role="switch"
          aria-label={t("新邮件通知")}
          aria-checked={notifications}
          onClick={() => onNotifications(!notifications)}
        />
      </div>
      <div className="pm-settings-row">
        <Database />
        {t("本地缓存")}
        <button className="pm-settings-secondary" onClick={clear}>
          {t("清除缓存")}
        </button>
      </div>
      <UpdateRow />
      <ReadonlyPermissions />
    </div>
  );
}
