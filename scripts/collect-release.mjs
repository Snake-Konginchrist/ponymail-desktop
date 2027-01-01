// 整理各系统的安装包，生成应用检查更新时读取的 latest.json。
// 用法：node scripts/collect-release.mjs <产物目录> <输出目录>
// 缺少任何一个平台都会报错：不完整的 latest.json 会让该平台的用户收不到更新。
import {
  copyFileSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";

const repository = "https://github.com/Snake-Konginchrist/ponymail-desktop";
const assets = [
  // 文件名使用 x64，Tauri 更新协议使用 x86_64。
  { ext: "_aarch64.dmg", suffix: "_aarch64.dmg", platforms: [] },
  { ext: "_x64.dmg", suffix: "_x64.dmg", platforms: [] },
  { ext: "_aarch64.app.tar.gz", suffix: "_aarch64.app.tar.gz", platforms: ["darwin-aarch64"] },
  { ext: "_x64.app.tar.gz", suffix: "_x64.app.tar.gz", platforms: ["darwin-x86_64"] },
  { ext: ".exe", suffix: "_x64-setup.exe", platforms: ["windows-x86_64"] },
  { ext: ".AppImage", suffix: "_amd64.AppImage", platforms: ["linux-x86_64"] },
  { ext: ".deb", suffix: "_amd64.deb", platforms: ["linux-x86_64-deb"] },
  { ext: ".rpm", suffix: "_x86_64.rpm", platforms: ["linux-x86_64-rpm"] },
];

const [source, output] = process.argv.slice(2);
if (!source || !output) throw new Error("请指定产物目录和输出目录");
const config = readFileSync("src-tauri/tauri.conf.json", "utf8");
const { version } = JSON.parse(config);
const files = readdirSync(source, { recursive: true, encoding: "utf8" });
mkdirSync(output, { recursive: true });

const platforms = {};
for (const { ext, suffix, platforms: targets } of assets) {
  const found = files.filter((name) => basename(name).endsWith(ext));
  if (found.length !== 1)
    throw new Error(`${ext} 应该正好有一个，实际为：${found.join("、")}`);
  const file = join(source, found[0]);
  // GitHub 会把文件名里的空格换成点，这里提前统一，下载地址才不会出错。
  const name = `Pony.Mail_${version}${suffix}`;
  copyFileSync(file, join(output, name));
  for (const target of targets)
    platforms[target] = {
      signature: readFileSync(`${file}.sig`, "utf8").trim(),
      url: `${repository}/releases/download/v${version}/${name}`,
    };
}
const manifest = { version, pub_date: new Date().toISOString(), platforms };
writeFileSync(
  join(output, "latest.json"),
  JSON.stringify(manifest, null, 2) + "\n",
);
