// 服务商信息只在 config/providers 中维护，不查询网络、不猜测未知域名。
import type { Servers } from "./account";
import business from "../../config/providers/business.json";
import personal from "../../config/providers/personal.json";
import top from "../../config/providers/education/985.json";
import key from "../../config/providers/education/211.json";
import research from "../../config/providers/education/new-research.json";

// domains 为空表示企业邮箱：各公司使用自己的域名，只能由用户在表单中选择。
export interface Provider {
  name: string;
  domains: string[];
  servers: Servers;
}

/** 按表单中显示的顺序排列。 */
export const groups: { group: string; providers: Provider[] }[] = [
  personal,
  business,
  top,
  key,
  research,
];
const all = groups.flatMap(({ providers }) => providers);

export function providerFor(email: string) {
  const domain = /^[^@\s]+@([^@\s]+)$/.exec(email.trim())?.[1].toLowerCase();
  return domain ? all.find((p) => p.domains.includes(domain)) : undefined;
}

export function providerNamed(name: string) {
  return all.find((p) => p.name === name);
}

/**
 * 从当前填写内容反推服务商。手动改过任何一项后不再显示为该服务商。
 * 许多学校托管在同一家企业邮箱，服务器完全相同，因此优先采用用户的选择和邮箱域名。
 */
export function providerOf(
  draft: Record<keyof Servers, unknown> & { email: string },
  chosen: string,
) {
  const matches = (p?: Provider) =>
    !!p &&
    (Object.keys(p.servers) as (keyof Servers)[]).every(
      (key) => String(draft[key]) === String(p.servers[key]),
    );
  return [providerNamed(chosen), providerFor(draft.email), ...all].find(
    matches,
  );
}
