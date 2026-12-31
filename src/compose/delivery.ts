import type { Draft } from "../models";
import { withSignature } from "./content";
import { limit, payloadSize } from "./files";
import { t } from "../i18n";

// 与后端信封解析一致，不拆分带引号的显示名；保留草稿中原始地址，
// 只在投递副本上规整中英文分隔符。邮箱合法性与密送冲突由 Rust 端最终校验。
function normalize(raw: string, invalid: string) {
  let quoted = false;
  let escaped = false;
  const parts = [""];
  for (const char of raw) {
    if (escaped) escaped = false;
    else if (quoted && char === "\\") escaped = true;
    else if (char === '"') quoted = !quoted;
    else if (!quoted && /[,，;；]/.test(char)) {
      parts.push("");
      continue;
    }
    parts[parts.length - 1] += char;
  }
  const items = parts.map((item) => item.trim()).filter(Boolean);
  if (quoted || items.some((item) => !/[^\s@]+@[^\s@>]+/.test(item))) {
    throw new Error(invalid);
  }
  return items.join(", ");
}

export function prepare(draft: Draft, signature: string): Draft {
  const to = normalize(draft.to, t("收件人地址格式有误，请检查后再发送。"));
  const cc = normalize(draft.cc, t("抄送地址格式有误，请检查后再发送。"));
  const bcc = normalize(draft.bcc, t("密送地址格式有误，请检查后再发送。"));
  if (!to && !cc && !bcc)
    throw new Error(t("请至少填写一个收件人、抄送或密送地址。"));
  if (payloadSize(draft.files) > limit)
    throw new Error(t("附件编码后合计超过 15 MB，请移除部分附件。"));
  return withSignature({ ...draft, to, cc, bcc }, signature);
}

// datetime-local 显示本地墙钟时间，传给父层时转换为绝对毫秒时间戳。
export function localMinute(time: number) {
  const date = new Date(time);
  return new Date(time - date.getTimezoneOffset() * 60_000)
    .toISOString()
    .slice(0, 16);
}

export function checkTime(when: number | null) {
  if (when !== null && (!Number.isFinite(when) || when <= Date.now())) {
    throw new Error(t("请选择晚于当前时间的发送时间。"));
  }
}
