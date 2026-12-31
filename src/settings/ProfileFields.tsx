import type { Draft } from "./account";
import { t } from "../i18n";

interface Props {
  draft: Draft;
  update: (values: Partial<Draft>) => void;
}

export default function ProfileFields({ draft, update }: Props) {
  return (
    <>
      <div className="pm-settings-profile">
        <label>
          {t("发件人名称")}
          <input
            name="name"
            value={draft.name}
            placeholder={t("选填")}
            onChange={(e) => update({ name: e.target.value })}
          />
        </label>
        <label>
          {t("账户颜色")}
          <input
            type="color"
            name="color"
            value={draft.color}
            onChange={(e) => update({ color: e.target.value })}
          />
        </label>
      </div>
      <label>
        {t("邮件签名")}
        <textarea
          rows={2}
          name="signature"
          placeholder={t("选填，可输入多行")}
          value={draft.signature}
          onChange={(e) => update({ signature: e.target.value })}
        />
      </label>
    </>
  );
}
