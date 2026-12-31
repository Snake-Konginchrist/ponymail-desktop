import { t } from "./i18n";
import { dismissUpdate, installUpdate, useUpdate } from "./update";

/** 发现新版本时的提示。更新会重启应用，所以由用户决定何时安装。 */
export default function UpdateNotice() {
  const { version, phase, error, dismissed } = useUpdate();
  if (!version || dismissed) return null;
  const installing = phase === "installing";
  return (
    <aside className="update" role="status">
      <strong>{t("Pony Mail {{version}} 可以更新了", { version })}</strong>
      <span>
        {error ||
          (installing
            ? t("正在下载更新，完成后会自动重启…")
            : t("更新后会自动重启，草稿和账户都会保留。"))}
      </span>
      <div>
        <button disabled={installing} onClick={dismissUpdate}>
          {t("稍后")}
        </button>
        <button
          className="primary"
          disabled={installing}
          onClick={() => void installUpdate()}
        >
          {t("更新并重启")}
        </button>
      </div>
    </aside>
  );
}
