# PonyMail Desktop

小马邮箱桌面版。macOS 和 Windows 共用 Tauri 2、React、TypeScript 与 Rust，独立于 Flutter 移动端和 EquestriaMail。首次运行没有演示账户。

除了图形界面，桌面版还提供一个[只读 MCP 入口](docs/MCP.md)：让本机的 personal Agent 同时查看学校、企业和个人邮箱的未读邮件，跨邮箱搜索和读信，不能发送、删除或移动邮件。

## 运行

安装 [Tauri 系统构建工具](https://v2.tauri.app/start/prerequisites/)、Rust stable、Node.js 和 pnpm。使用与 package.json 的 packageManager 一致的 pnpm 版本。

```sh
pnpm install --frozen-lockfile
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
pnpm tauri dev
```

登录和收发需要 Tauri 原生进程，普通浏览器只可检查页面布局。发布构建在各自目标操作系统运行 `pnpm tauri build`，本机调试应用未做商店签名或公证。

## 邮箱配置

1. 输入邮箱地址。若服务商要求单独登录名，可在“登录用户名”中填写，否则留空使用完整地址。
2. 输入服务商允许的密码或第三方客户端授权码。请勿向任何人提供密码或授权码。
3. 手动填写 IMAP 和 SMTP 主机、端口和加密方式。支持隐式 TLS 和强制 STARTTLS。可选的“补全空白项”仅匹配本地域名表，不会覆盖手动输入。
4. 点击“验证并添加邮箱”。两端认证都成功后才保存。后续从设置添加、修改或移除账户。验证不会发送测试邮件。

仅支持允许 IMAP LOGIN 和 SMTP 密码认证的邮箱。预设参数不代表服务商允许密码登录。尚未集成 OAuth 浏览器授权。SMTP 投递成功只表示发件服务器已接收，已发送文件夹是否自动归档取决于服务商。

## 数据与行为

- 凭据保存在 macOS 钥匙串或 Windows 凭据管理器。SQLite 存在当前用户的应用数据目录，邮件、附件、草稿和待发内容未另做数据库加密。
- 每个账户独立监听收件箱。支持 IDLE 时按事件更新，缺少支持或连接失败时回退至约 15 分钟轮询。应用退出后不会继续收发。
- 统一收件箱合并各账户的收件箱。每页每账户 50 封，首次获取完整原文，命中缓存后只取标志。按账户和文件夹隔离 UID 与 UIDVALIDITY。远程搜索范围为当前文件夹的主题或发件人。
- 移到废纸篓和归档需要服务器支持 UID MOVE 以及对应文件夹。不自动执行永久删除。移动到指定目录需先选择单个账户。
- 邮件正文使用 DOMPurify 和沙箱 iframe。点击链接会在系统浏览器中打开，仅允许网页和 mailto 地址，悬停可查看真实网址。
- 图片默认隐藏，每封邮件需点击“显示图片”才会加载，切换邮件后恢复隐藏。加载远程图片会让发件人得知邮件已打开。仅支持 https 图片，不加载 CSS 背景图。附件按邮件内序号访问，支持常见位图预览和原生另存为。
- 写信时一份本地草稿自动保存。发送前确认收件地址、账户及时间。定时任务包含附件快照，关机期间到期的任务在下次启动时执行。结果不确定的任务需手动核对，避免重复投递。
- 快捷键：⌘ / Ctrl + N 写信，⌘ / Ctrl + F 搜索，⌘ / Ctrl + A 全选，上下键切换，Esc 清空选择。

## 开发与验证

```sh
pnpm build
pnpm exec playwright install chromium --only-shell
pnpm test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
```

前端 `src/settings`、`src/mail`、`src/compose` 以任务划分，`src/api.ts` 是原生命令入口。Rust 模块集中在 `src-tauri/src`，其中 `window.rs` 管理链接和窗口导航，`mcp` 是独立于界面的命令入口。测试只使用本地数据，不访问个人邮箱。

新增和移除前端依赖使用 `pnpm add` / `pnpm remove`。Rust 依赖在 src-tauri 下用 `cargo add` / `cargo remove`。Tauri 插件使用 `pnpm tauri add` / `pnpm tauri remove`。锁文件由工具生成。

图标母图为 `public/pony.png`，使用 `pnpm tauri icon public/pony.png` 生成桌面图标。手写模块每文件最多 250 行、每行最多 300 字符，关键逻辑使用中文注释。
