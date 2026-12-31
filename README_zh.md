<p align="center"><img src="public/pony.png" width="112" alt="小马邮箱图标"></p>

<h1 align="center">小马邮箱桌面版</h1>

<p align="center"><b>所有邮箱放在一处，你能看，你的 personal agent 也能看。</b></p>

<p align="center"><a href="README.md">English</a> | 简体中文</p>

<p align="center">
  <a href="LICENSE"><img alt="许可证：MIT" src="https://img.shields.io/badge/License-MIT-yellow.svg"></a>
  <img alt="平台：macOS 和 Windows" src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-blue.svg">
  <a href="https://v2.tauri.app"><img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB.svg?logo=tauri&logoColor=white"></a>
  <a href="docs/MCP_zh.md"><img alt="MCP：只读" src="https://img.shields.io/badge/MCP-read--only-2a9d72.svg"></a>
</p>

![小马邮箱的统一收件箱，图中为示例邮件](docs/images/inbox.png)

学校、公司和个人邮箱往往分散在不同的应用和网页里，大多数 personal agent 一个也连不上。小马邮箱桌面版通过标准的 IMAP 和 SMTP 登录这些邮箱，把邮件汇总到一个收件箱，还内置了一条 [MCP](https://modelcontextprotocol.io) 命令，让你电脑上的 Agent 也能读取它们。

## 为什么用小马邮箱

- **personal agent 能读所有邮箱，而且只能读。** 一条命令就能让 MCP 客户端查看全部账户的未读邮件、跨邮箱搜索和读信。这里没有发送、删除、移动或标记邮件的工具，读信也不会改变未读状态。
- **没有现成连接器的邮箱也能接入。** 只要邮箱允许用密码或授权码登录 IMAP 就能添加，包括学校邮箱、企业邮箱、QQ 邮箱、网易 163/126/yeah.net 和阿里云邮箱。
- **没有中转服务器。** 应用直接连接你的邮箱服务商。密码保存在 macOS 钥匙串或 Windows 凭据管理器，邮件缓存在你自己的电脑上。
- **谨慎对待陌生邮件。** 正文在沙箱中显示，不运行脚本和表单。图片默认隐藏，由你决定是否加载，发件人无法悄悄得知你打开了邮件。链接在浏览器中打开，悬停即可看到真实地址。
- **小巧的原生核心。** 使用 Tauri 和 Rust 构建，直接调用系统自带的网页组件，不另外打包一个浏览器。

## 功能

- 统一收件箱，以及各账户的文件夹、搜索、星标、归档和废纸篓
- 批量操作、未读和星标筛选、键盘快捷键
- 通过 IMAP IDLE 接收新邮件，服务器不支持时改为定时检查
- 写信支持附件、签名、草稿自动保存和定时发送
- 浅色和深色主题、系统通知
- 供 personal agent 使用的只读 MCP 命令

## 接入你的 personal agent

小马邮箱可以充当 personal agent 的邮箱入口，面向 OpenAI Dots、Claude Duet、Gemini Agent、Grok Bot、Meta Muse、小豆、千问Go!、灵光、JoyAI、小元、小微和小美等个人助手，也适用于其他 MCP 客户端。

所用的 agent 需要能在本机启动 stdio 类型的 MCP 服务。各产品和版本的支持情况不同，我们没有逐一测试，请先查看它的 MCP 设置。

先在应用里添加邮箱并完成一次构建，再让支持本机 stdio 服务的 MCP 客户端运行这条命令：

```sh
./src-tauri/target/release/ponymail-desktop mcp
```

然后就可以问：“我所有邮箱里有哪些未读邮件？”或者“找一下教务处上周发来的邮件。”agent 读到的邮件按它自己的隐私条款处理。客户端配置、五个工具的用法和密码保存位置见 [MCP 说明](docs/MCP_zh.md)。

## 开始使用

目前还没有现成的安装包，需要从源码构建。请先安装 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)、Rust stable、Node.js，以及 `package.json` 中指定版本的 pnpm。

```sh
git clone https://github.com/Snake-Konginchrist/ponymail-desktop.git
cd ponymail-desktop
pnpm install --frozen-lockfile
pnpm tauri dev
```

运行 `pnpm tauri build` 可以为当前系统生成安装包。本机构建的应用没有签名和公证。

### 添加邮箱

1. 输入邮箱地址。只有服务商要求单独的登录名时，才需要填写“登录用户名”。
2. 输入服务商允许第三方客户端使用的密码、专用密码或授权码。
3. 填写 IMAP 和 SMTP 服务器，支持隐式 TLS 和强制 STARTTLS。“补全空白项”只补全已知域名的空白字段，不会覆盖你填写的内容。
4. 点击“验证并添加邮箱”。两台服务器都登录成功后才会保存，验证过程不会发送测试邮件。

## 使用前请了解

- **登录方式：** 暂不支持 OAuth，强制使用 OAuth 的邮箱无法添加。
- **尚未提供：** 转发、全部回复、引用原文，以及打开邮件后自动标为已读。
- **已发送邮件：** “已发送”文件夹里是否有副本，取决于邮箱服务商。
- **本地数据：** 邮件缓存、附件和草稿保存在当前用户的数据目录，没有另外加密。
- **定时发送：** 需要应用保持运行。关闭期间到期的邮件会在下次启动时发送。
- **图片：** 远程图片只通过 HTTPS 加载，不显示 CSS 背景图。

## 参与开发

界面使用 React 和 TypeScript，账户、IMAP、SMTP、存储和 MCP 由 Rust 处理。

| 路径 | 内容 |
| --- | --- |
| `src/mail`、`src/compose`、`src/settings` | 按任务划分的界面 |
| `src-tauri/src/imap_client` | IMAP 会话、搜索、读信和邮件操作 |
| `src-tauri/src/mime`、`src-tauri/src/smtp` | 邮件解析和发送 |
| `src-tauri/src/mcp` | 独立于界面的只读 MCP 适配层 |
| `tests` | 使用示例数据的浏览器测试 |

欢迎提交问题和代码。需要运行的检查和安全问题的报告方式见[贡献指南](CONTRIBUTING_zh.md)。

小马邮箱另有独立的 [Android 和 iOS 移动版](https://github.com/Snake-Konginchrist/ponymail-mobile)。

## 许可证

源代码使用 [MIT 许可证](LICENSE)。小马邮箱是非官方同人项目，与 My Little Pony 权利方没有关联，也未获得其认可。角色、名称和以角色为灵感的图像（包括应用图标）不在 MIT 许可范围内。
