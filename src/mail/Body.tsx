import { useMemo, useState } from "react";
import { api } from "../api";
import type { Detail } from "../models";
import { usePalette } from "../theme";
import { render, splitLinks } from "./content";
import { t } from "../i18n";
import { errorText } from "../errors";

interface Props {
  id: number;
  body: Detail;
  fail: (message: string) => void;
}
export default function Body({ id, body, fail }: Props) {
  const [plain, setPlain] = useState(false);
  // 图片会让发件人得知邮件已被打开，每封邮件都要由用户单独选择显示。
  const [pictures, setPictures] = useState<Record<string, string> | null>(null);
  const palette = usePalette();
  const content = useMemo(
    () => (body.html ? render(body.html, pictures, palette) : null),
    [body.html, pictures, palette],
  );
  const parts = useMemo(() => splitLinks(body.text), [body.text]);

  async function toggle() {
    if (pictures) return setPictures(null);
    try {
      fail("");
      setPictures(content?.embedded ? await api.images(id) : {});
    } catch (e) {
      fail(errorText(e));
    }
  }
  return (
    <>
      {content && (
        <div className="body-tools">
          <button className="text-link" onClick={() => setPlain(!plain)}>
            {plain ? t("查看排版") : t("查看纯文本")}
          </button>
          {!plain && content.images && (
            <button
              className="text-link"
              title={t("加载图片后，发件人可能得知你已打开这封邮件")}
              onClick={toggle}
            >
              {pictures ? t("隐藏图片") : t("显示图片")}
            </button>
          )}
        </div>
      )}
      {content && !plain ? (
        // 只放开“请求新窗口”供链接使用。脚本、表单和同源访问仍被禁止。
        <iframe
          sandbox="allow-popups"
          title={t("邮件正文")}
          srcDoc={content.html}
        />
      ) : (
        <div className="plain">
          {parts.map((part, i) =>
            part.url ? (
              <a
                key={i}
                href={part.url}
                title={part.url}
                target="_blank"
                rel="noopener noreferrer"
              >
                {part.text}
              </a>
            ) : (
              part.text
            ),
          )}
        </div>
      )}
    </>
  );
}
