# 贡献指南

[English](CONTRIBUTING.md) | 简体中文

感谢你帮助改进小马邮箱桌面版。

## 报告问题

提交 issue 时，请写明操作系统、邮箱服务商的域名、操作步骤、预期结果和实际结果。提交前请删除密码、授权码、邮件内容和个人邮箱地址。

如果是安全问题，请在 issue 中只说明需要私下联系，不要公开细节或验证代码。

## 提交代码

1. 较大的功能请先在 issue 中讨论。
2. 每个 pull request 只处理一个主题，并为改变的行为补充测试。
3. 在项目根目录运行下面的全部检查。

```sh
pnpm install --frozen-lockfile
pnpm build
pnpm exec playwright install chromium --only-shell
pnpm test
pnpm exec prettier --check src tests
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
```

修改界面后，运行 `pnpm test` 之前需要重新执行 `pnpm build`。自动测试只使用示例数据，不得连接真实邮箱。

## 约定

- 代码注释使用中文，说明原因，不复述代码。
- 手写源文件不超过 250 行，每行不超过 300 个字符。
- 依赖通过 `pnpm add` / `pnpm remove`、`cargo add` / `cargo remove` 或 `pnpm tauri add` / `pnpm tauri remove` 增删，不手动修改锁文件。
- 新增或修改邮箱服务商时，只改 `config/providers` 文件夹，不写进代码：个人邮箱在 `personal.json`，企业邮箱在 `business.json`，高校按类别放在 `education` 下。`domains` 填写邮箱域名；使用各公司自有域名的企业邮箱留空。添加前请确认服务器能用有效证书建立 TLS 连接。配置会打包进应用，修改后需要重新构建。
- 界面文字通过 `src/i18n.ts` 的 `t("…")` 显示，键就是中文原文，译文加到 `src/locales` 的每个文件中。
- 所有邮件内容都视为不可信数据。不得记录密码或邮件内容。
- MCP 和命令行工具保持只读，并独立于界面代码。
- 中英文文档同步更新。
- 图标由 `public/pony.png` 生成，命令为 `pnpm tauri icon public/pony.png`。

## 打包安装包

仓库维护者在 GitHub 的 Actions 页面打开“打包安装包”，点击 Run workflow 手动触发。推送代码、标签或合并请求都不会触发打包。

工作流会在 macOS、Windows 和 Linux 上运行测试并生成安装包，文件可从该次运行的页面下载。勾选“创建 Release 草稿”后，安装包会附在以 `tauri.conf.json` 版本号命名的草稿里，由维护者检查后再公开。发布新版本前先更新这个版本号。

### 发布

首次发布前，仓库所有者需要在仓库的 GitHub Actions Secrets 中配置下表中的密钥。更新私钥必须与 `src-tauri/tauri.conf.json` 中的公钥配对。缺少任何必需的密钥时，打包流程会停止。

| 密钥 | 用途 |
| --- | --- |
| `APPLE_CERTIFICATE`、`APPLE_CERTIFICATE_PASSWORD` | Developer ID Application 证书 |
| `APPLE_API_ISSUER`、`APPLE_API_KEY`、`APPLE_API_KEY_P8` | 苹果公证 |
| `TAURI_SIGNING_PRIVATE_KEY` | 为更新包签名 |

已安装的应用从最新的公开 Release 读取 `latest.json`，草稿公开后才会提示更新。更新用的私钥请妥善备份，丢失后已安装的应用无法再自动更新。
