import { RefreshCw } from "lucide-react";
import { t } from "../i18n";
import { checkUpdate, installUpdate, useUpdate } from "../update";

/** 设置页中的当前版本、手动检查和安装。 */
export default function UpdateRow() {
  const { current, version, phase, error } = useUpdate();
  const busy =
    phase === "installed" || phase === "checking" || phase === "installing";
  const hint = () => {
    if (error) return error;
    if (phase === "installing") return t("正在下载更新，完成后会自动重启…");
    if (version) return t("Pony Mail {{version}} 可以更新了", { version });
    if (phase === "latest") return t("已是最新版本");
    return "";
  };
  return (
    <div className="pm-settings-row">
      <RefreshCw />
      <span>
        {t("版本 {{version}}", { version: current })}
        <small className="pm-settings-hint" role="status">
          {hint()}
        </small>
      </span>
      <button
        className="pm-settings-secondary"
        disabled={busy}
        onClick={() => void (version ? installUpdate() : checkUpdate())}
      >
        {phase === "installed"
          ? t("请手动重启")
          : phase === "checking"
            ? t("正在检查…")
            : version
              ? t("更新并重启")
              : t("检查更新")}
      </button>
    </div>
  );
}
