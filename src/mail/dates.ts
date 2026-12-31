import { locale } from "../i18n";

const day = 24 * 60 * 60 * 1000;

/** 列表里越近的邮件越精确：今天显示时间，昨天显示“昨天”，更早显示日期。 */
export function shortDate(value: number, now = new Date()) {
  if (!value) return "";
  const date = new Date(value);
  const midnight = new Date(now).setHours(0, 0, 0, 0);
  const age = midnight - new Date(value).setHours(0, 0, 0, 0);
  if (age === 0)
    return date.toLocaleTimeString(locale(), {
      hour: "numeric",
      minute: "2-digit",
    });
  // 夏令时切换日不是整 24 小时，取整后再比较。
  if (Math.round(age / day) === 1)
    return new Intl.RelativeTimeFormat(locale(), { numeric: "auto" }).format(
      -1,
      "day",
    );
  return date.toLocaleDateString(locale(), {
    // 半年内不会与别的年份混淆，省去年份让列表更紧凑。
    year: age < 180 * day ? undefined : "numeric",
    month: "short",
    day: "numeric",
  });
}

export function longDate(value: number) {
  if (!value) return "";
  return new Date(value).toLocaleString(locale(), {
    dateStyle: "long",
    timeStyle: "short",
  });
}
