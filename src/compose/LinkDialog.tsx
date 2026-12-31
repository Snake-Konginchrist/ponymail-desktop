import { useState } from "react";
import Dialog from "./Dialog";
import { safeLink } from "./content";
import { t } from "../i18n";

interface Props {
  url: string;
  onApply: (url: string) => void;
  onCancel: () => void;
}

// 插入与粘贴使用相同的协议限制。没有选中文字时，链接地址本身就是显示文字。
export default function LinkDialog({ url, onApply, onCancel }: Props) {
  const [value, setValue] = useState(url);
  const [invalid, setInvalid] = useState(false);
  return (
    <Dialog title={t("插入链接")} onCancel={onCancel}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const href = safeLink(value);
          if (href) onApply(href);
          else setInvalid(true);
        }}
      >
        <h3>{url ? t("编辑链接") : t("插入链接")}</h3>
        <label className="compose-input">
          {t("链接地址")}
          <input
            value={value}
            placeholder="https://"
            spellCheck={false}
            onChange={(event) => {
              setValue(event.target.value);
              setInvalid(false);
            }}
          />
        </label>
        {invalid && (
          <p role="alert">{t("请输入有效的 http、https 或 mailto 链接。")}</p>
        )}
        <div className="compose-actions">
          {url && (
            <button
              className="compose-danger"
              type="button"
              onClick={() => onApply("")}
            >
              {t("移除链接")}
            </button>
          )}
          <button type="button" onClick={onCancel}>
            {t("取消")}
          </button>
          <button type="submit" className="compose-primary">
            {t("确定")}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
