import { t } from "./i18n";

/** 后端错误是固定的中文句子，查同一张翻译表；查不到时原样显示。 */
export function errorText(cause: unknown): string {
  return t(cause instanceof Error ? cause.message : String(cause));
}
