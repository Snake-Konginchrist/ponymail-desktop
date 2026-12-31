import { Paperclip, Star } from "lucide-react";
import AccountTile from "../AccountTile";
import type { Account, Mail } from "../models";
import { shortDate } from "./dates";
import { t } from "../i18n";

interface Props {
  mail: Mail;
  /** 只在统一收件箱里传入，用来标明邮件来自哪个邮箱。 */
  account?: Account;
  chosen: boolean;
  selecting: boolean;
  checked: boolean;
  open: () => void;
  toggle: () => void;
}

// 未读只靠粗体和时间颜色区分，读屏软件另外朗读“未读”。
export default function MailRow({
  mail,
  account,
  chosen,
  selecting,
  checked,
  open,
  toggle,
}: Props) {
  return (
    <div id={"m" + mail.id} className={chosen ? "row chosen" : "row"}>
      {selecting && (
        <input
          type="checkbox"
          aria-label={t("选择 {{subject}}", { subject: mail.subject })}
          checked={checked}
          onChange={toggle}
        />
      )}
      <button
        onClick={selecting ? toggle : open}
        className={mail.read ? "" : "unread"}
        aria-current={chosen || undefined}
      >
        {account && <AccountTile account={account} large />}
        <span className="line">
          <span className="from">
            {!mail.read && <span className="sr">{t("未读")}</span>}
            {mail.sender}
          </span>
          <time>{shortDate(mail.date)}</time>
        </span>
        <span className="line">
          <span className="subject">{mail.subject || t("(无主题)")}</span>
          {!!mail.attachments && <Paperclip aria-label={t("有附件")} />}
          {mail.starred && (
            <Star className="starred" aria-label={t("已加星标")} />
          )}
        </span>
        <small>{mail.preview}</small>
      </button>
    </div>
  );
}
