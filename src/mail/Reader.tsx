import { useEffect, useState } from "react";
import { Download, Eye, Inbox, Reply } from "lucide-react";
import { api } from "../api";
import Body from "./Body";
import type { Mail, Detail } from "../models";

interface Props {
  mail: Mail;
  reply: (detail: Detail) => void;
}
export default function Reader({ mail, reply }: Props) {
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
        if (active) setMessage(String(e));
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
      else setMessage(result);
    } catch (e) {
      setMessage(String(e));
    }
  }
  if (!body) return <div className="empty">{message || "正在打开邮件…"}</div>;
  return (
    <article className="reader">
      <h1>{mail.subject}</h1>
      <div className="sender">
        <b>{mail.sender}</b>
        <time>{mail.date ? new Date(mail.date).toLocaleString() : ""}</time>
      </div>
      <small>{mail.address}</small>
      <details>
        <summary>收件人　{body.to || "未公开"}</summary>
        {body.cc && <div>抄送　{body.cc}</div>}
        {body.bcc && <div>密送　{body.bcc}</div>}
        <div>回复至　{body.replyTo}</div>
      </details>
      <Body id={mail.id} body={body} fail={setMessage} />
      {body.files.map((name, i) => (
        <div key={i} className="file">
          <button title="另存为" onClick={() => file(i, false)}>
            <Download size={16} />
            {name}
          </button>
          {/\.(png|webp|jpe?g|gif)$/i.test(name) && (
            <button title="预览图片" onClick={() => file(i, true)}>
              <Eye size={16} />
            </button>
          )}
        </div>
      ))}
      {image && (
        <button className="image" title="关闭预览" onClick={() => setImage("")}>
          <img alt="附件预览" src={image} />
        </button>
      )}
      {message && <p role="status">{message}</p>}
      <button
        className="reply"
        disabled={!body.replyTo}
        onClick={() => reply(body)}
      >
        <Reply size={16} />
        回复
      </button>
    </article>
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
