import { useEffect, useState, type ReactNode } from "react";
import { Download, Eye, Inbox, Paperclip, Reply } from "lucide-react";
import { api } from "../api";
import Body from "./Body";
import { longDate } from "./dates";
import type { Mail, Detail } from "../models";
import { t } from "../i18n";
import { errorText } from "../errors";

interface Props {
  mail: Mail;
  actions: ReactNode;
  reply: (detail: Detail) => void;
}
// 原生端返回带路径的整句，拆出路径后才能按界面语言重新组织。
// i18n: "附件已保存至 {{path}}"
const saved = "附件已保存至 ";
function savedText(result: string) {
  return result.startsWith(saved)
    ? t("附件已保存至 {{path}}", { path: result.slice(saved.length) })
    : result;
}

export default function Reader({ mail, actions, reply }: Props) {
  const [body, setBody] = useState<Detail>();
  const [message, setMessage] = useState("");
  const [image, setImage] = useState("");
  useEffect(() => {
    let active = true;
    api.detail(mail.id).then(
      (d) => {
        if (active) setBody(d);
      },
      (e) => {
        if (active) setMessage(errorText(e));
      },
    );
    return () => {
      active = false;
    };
  }, [mail.id]);
  async function file(index: number, preview: boolean) {
    try {
      setMessage("");
      const result = await api.attachment(mail.id, index, preview);
      if (preview) setImage(result);
      else setMessage(savedText(result));
    } catch (e) {
      setMessage(errorText(e));
    }
  }
  return (
    <>
      <header className="tools">
        <button
          className="reply"
          disabled={!body?.replyTo}
          onClick={() => body && reply(body)}
        >
          <Reply />
          {t("回复")}
        </button>
        {actions}
      </header>
      {!body ? (
        <div className="empty">{message || t("正在打开邮件…")}</div>
      ) : (
        <article className="reader">
          <h2>{mail.subject || t("(无主题)")}</h2>
          <div className="sender">
            <span>
              <strong>{mail.sender}</strong>
              {mail.address !== mail.sender && mail.address}
            </span>
            <time>{longDate(mail.date)}</time>
          </div>
          <details>
            <summary>
              {t("收件人 {{list}}", { list: body.to || t("未公开") })}
            </summary>
            {body.cc && <div>{t("抄送 {{list}}", { list: body.cc })}</div>}
            {body.bcc && <div>{t("密送 {{list}}", { list: body.bcc })}</div>}
            <div>{t("回复至 {{address}}", { address: body.replyTo })}</div>
          </details>
          <Body id={mail.id} body={body} fail={setMessage} />
          {body.files.length > 0 && (
            <div className="files">
              {body.files.map((name, i) => (
                <div key={i} className="file">
                  <Paperclip />
                  <span>{name}</span>
                  {/\.(png|webp|jpe?g|gif)$/i.test(name) && (
                    <button
                      className="icon"
                      title={t("预览图片 {{name}}", { name })}
                      onClick={() => file(i, true)}
                    >
                      <Eye />
                    </button>
                  )}
                  <button
                    className="icon"
                    title={t("另存为 {{name}}", { name })}
                    onClick={() => file(i, false)}
                  >
                    <Download />
                  </button>
                </div>
              ))}
            </div>
          )}
          {image && (
            <button
              className="image"
              title={t("关闭预览")}
              onClick={() => setImage("")}
            >
              <img alt={t("附件预览")} src={image} />
            </button>
          )}
          {message && <p role="status">{message}</p>}
        </article>
      )}
    </>
  );
}
export function Blank({ label }: { label: string }) {
  return (
    <div className="empty">
      <Inbox size={36} strokeWidth={1.4} />
      {label}
    </div>
  );
}
