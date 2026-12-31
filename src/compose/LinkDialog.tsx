import { useState } from "react";
import Dialog from "./Dialog";
import { safeLink } from "./content";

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
    <Dialog title="插入链接" onCancel={onCancel}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const href = safeLink(value);
          if (href) onApply(href);
          else setInvalid(true);
        }}
      >
        <h3>{url ? "编辑链接" : "插入链接"}</h3>
        <label className="compose-input">
          链接地址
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
          <p role="alert">请输入有效的 http、https 或 mailto 链接。</p>
        )}
        <div className="compose-actions">
          {url && (
            <button
              className="compose-danger"
              type="button"
              onClick={() => onApply("")}
            >
              移除链接
            </button>
          )}
          <button type="button" onClick={onCancel}>
            取消
          </button>
          <button type="submit" className="compose-primary">
            确定
          </button>
        </div>
      </form>
    </Dialog>
  );
}
