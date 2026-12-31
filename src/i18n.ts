import i18next from "i18next";
import { initReactI18next } from "react-i18next";

// 直接用中文原文作为键：源码保持可读，新增文字漏译时会显示中文，而不是一串代号。
// 后端返回的固定错误也用同一张表翻译。
const files = import.meta.glob<Record<string, string>>("./locales/*.json", {
  eager: true,
  import: "default",
});

/** 名称用各语言自己的写法，选错语言时也能认出来。 */
export const languages = [
  { code: "zh-CN", name: "简体中文" },
  { code: "zh-TW", name: "繁體中文" },
  { code: "en", name: "English" },
  { code: "ja", name: "日本語" },
  { code: "ko", name: "한국어" },
  { code: "fr", name: "Français" },
  { code: "de", name: "Deutsch" },
  { code: "es", name: "Español" },
  { code: "pt-BR", name: "Português (Brasil)" },
  { code: "ru", name: "Русский" },
];

function supported(tag: string) {
  const lower = tag.toLowerCase();
  if (/^zh\b/.test(lower))
    return /hant|tw|hk|mo/.test(lower) ? "zh-TW" : "zh-CN";
  const base = lower.split("-")[0];
  return languages.find(({ code }) => code.toLowerCase().split("-")[0] === base)
    ?.code;
}

/** 空字符串表示跟随系统。没有对应的系统语言时使用英文。 */
function resolve(choice: string) {
  if (languages.some(({ code }) => code === choice)) return choice;
  for (const tag of navigator.languages) {
    const code = supported(tag);
    if (code) return code;
  }
  return "en";
}

export function languageChoice(): string {
  return localStorage.language || "";
}

export function setLanguage(choice: string) {
  localStorage.language = choice;
  void i18next.changeLanguage(resolve(choice));
}

i18next.on("languageChanged", (code) => {
  document.documentElement.lang = code;
});
void i18next.use(initReactI18next).init({
  lng: resolve(languageChoice()),
  // 高校名称不翻译，各语言都显示中文。其他漏译的文字在外文界面里显示英文。
  fallbackLng: (code) => (code?.startsWith("zh") ? [] : ["en"]),
  // 键是完整的句子，其中的标点不能当作层级分隔符。
  keySeparator: false,
  nsSeparator: false,
  initAsync: false,
  interpolation: { escapeValue: false },
  resources: Object.fromEntries(
    languages.map(({ code }) => [
      code,
      { translation: files[`./locales/${code}.json`] ?? {} },
    ]),
  ),
});

/** 语言切换时由 App 统一重新渲染，各处直接调用即可，不需要逐个订阅。 */
export const t = i18next.t.bind(i18next);

/** 当前界面语言，用于日期和数字格式。 */
export const locale = () => i18next.language;
