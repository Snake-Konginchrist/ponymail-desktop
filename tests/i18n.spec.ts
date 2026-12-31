import { readdirSync, readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

const read = (path: string) => readFileSync(path, "utf8");
const files = (folder: string, type: RegExp) =>
  readdirSync(folder, { recursive: true, encoding: "utf8" })
    .filter((name) => type.test(name))
    .map((name) => folder + "/" + name);

/** 源码中用 t("…")、i18nKey 或“i18n:”注释声明的全部文字。 */
function sourceKeys() {
  const keys = new Set<string>();
  const add = (literal: string) => keys.add(JSON.parse(literal));
  for (const path of files("src", /\.tsx?$/)) {
    const code = read(path);
    for (const m of code.matchAll(/\bt\(\s*("(?:[^"\\]|\\.)*")/g)) add(m[1]);
    for (const m of code.matchAll(/i18nKey="([^"]*)"/g)) keys.add(m[1]);
    for (const line of code.matchAll(/i18n:(.*)/g))
      for (const m of line[1].matchAll(/"(?:[^"\\]|\\.)*"/g)) add(m[0]);
  }
  for (const path of files("config/providers", /\.json$/))
    keys.add(JSON.parse(read(path)).group);
  return [...keys];
}

const variables = (text: string) =>
  (text.match(/{{\w+}}|<\/?\w+>/g) ?? []).sort();

for (const path of files("src/locales", /\.json$/))
  test(`译文完整，${path.split("/").pop()}`, () => {
    const words: Record<string, string> = JSON.parse(read(path));
    expect(sourceKeys().filter((key) => !words[key])).toEqual([]);
    // 占位符写错会让界面显示原始代号，或丢掉邮箱地址等内容。
    for (const [key, value] of Object.entries(words))
      expect(variables(value), key).toEqual(variables(key));
  });
