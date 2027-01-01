<p align="center"><img src="public/pony.png" width="112" alt="小马邮箱图标"></p>

<h1 align="center">小马邮箱桌面版</h1>

<p align="center"><b>让你的 Personal Agent 读到你的每一个邮箱。</b></p>

<p align="center"><a href="README.md">English</a> | 简体中文</p>

<p align="center">
  <a href="LICENSE"><img alt="许可证：MIT" src="https://img.shields.io/badge/License-MIT-yellow.svg"></a>
  <img alt="平台：macOS、Windows 和 Linux" src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-blue.svg">
  <a href="https://v2.tauri.app"><img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB.svg?logo=tauri&logoColor=white"></a>
  <a href="docs/MCP_zh.md"><img alt="MCP：只读" src="https://img.shields.io/badge/MCP-read--only-2a9d72.svg"></a>
</p>

![小马邮箱的统一收件箱，图中为示例邮件](docs/images/inbox_zh.png)

你的 Personal Agent 想帮你处理邮件，却常常读不到：学校、公司和个人邮箱分散在不同的地方，大多没有现成的连接器。小马邮箱就是为它们搭的桥。登录后在设置中逐个开启 MCP / CLI 只读权限，Agent 就能通过 [MCP](https://modelcontextprotocol.io) 同时读取它们，不必打开网页，也不必打开应用窗口。

它同时也是一个完整的邮件客户端，你可以在同一个收件箱里自己收信、写信和管理邮件。

## 为什么用小马邮箱

- **按需授权，默认关闭。** Agent 可以一次查看所有已授权邮箱的未读邮件、跨邮箱搜索、读取正文和附件名，每条结果都标明来自哪个邮箱。
- **没有现成连接器的邮箱也能接入。** 只要邮箱允许用密码或授权码登录 IMAP 就能添加，包括学校邮箱、企业邮箱、QQ 邮箱、网易 163/126/yeah.net 和阿里云邮箱。
- **放心交给 Agent。** Agent 只能读，没有发送、删除、移动或标记邮件的工具，读信也不会改变未读状态。
- **随时待命。** 读取服务在后台独立运行，关闭窗口不受影响，异常退出后会自动重启。
- **不绑定某一家 Agent。** 使用开放的 MCP 协议，换一个 Agent 不必重新登录邮箱。
- **没有中转服务器。** 应用直接连接你的邮箱服务商。密码保存在系统的安全存储中（macOS 钥匙串、Windows 凭据管理器或 Linux 密钥环），邮件缓存在你自己的电脑上。
- **谨慎对待陌生邮件。** 正文在沙箱中显示，不运行脚本和表单。图片默认隐藏，由你决定是否加载，发件人无法悄悄得知你打开了邮件。链接在浏览器中打开，悬停即可看到真实地址。
- **小巧的原生核心。** 使用 Tauri 和 Rust 构建，直接调用系统自带的网页组件，不另外打包一个浏览器。

## 功能

### 给 Personal Agent

- 五个只读工具：列邮箱、列文件夹、搜索、查看未读、读信
- 多个邮箱同时读取，某个邮箱出错不影响其他邮箱
- 独立的后台服务，连接时自动启动
- 命令行工具 `ponymail`，方便排查连接问题

### 给你自己

- 统一收件箱，以及各账户的文件夹、搜索、星标、归档和废纸篓
- 批量操作、未读和星标筛选、键盘快捷键
- 通过 IMAP IDLE 接收新邮件，服务器不支持时改为定时检查
- 每个账户可以单独设置 HTTP 或 SOCKS5 代理，收信和发信都可使用
- 写信支持附件、签名、草稿自动保存和定时发送
- 内置个人邮箱、企业邮箱，以及中国 985、211 和创新型大学的服务器设置，其他 IMAP 邮箱可以手动配置
- 浅色和深色主题、系统通知
- 有新版本时提示你，一键更新并重启
- 十种界面语言：简体中文、繁体中文、英文、日文、韩文、法文、德文、西班牙文、巴西葡萄牙文和俄文

## 开始使用

### 安装

安装包发布在 [Releases](https://github.com/Snake-Konginchrist/ponymail-desktop/releases) 页面。

- **macOS：** Apple Silicon 选择 `_aarch64.dmg`，Intel 选择 `_x64.dmg`（Universal 兼容两者），打开后把 Pony Mail 拖到“应用程序”。
- **Windows：** 下载并运行 `.exe` 安装程序，可以选择安装语言和安装位置。安装程序没有签名，如果 SmartScreen 弹出提示，点“更多信息”，再点“仍要运行”。
- **Linux：** Debian 和 Ubuntu 使用 `.deb`，Fedora 等使用 `.rpm`，其他发行版可以用 `.AppImage`。需要桌面环境提供密钥环服务，例如 GNOME Keyring 或 KWallet。

### 添加邮箱

1. 输入邮箱地址。只有服务商要求单独的登录名时，才需要填写“登录用户名”。
2. 输入服务商允许第三方客户端使用的密码、专用密码或授权码。
3. 在个人、企业或教育邮箱中选择服务商，也可以展开“服务器和登录名”手动填写 IMAP 和 SMTP 服务器。邮箱地址能识别时会出现“补全空白项”，它只补全空白字段，不会覆盖你填写的内容。支持隐式 TLS 和强制 STARTTLS。
4. 需要代理时，在“代理”里选择 HTTP 或 SOCKS5，填写地址和端口。每个账户单独设置，默认直接连接。
5. 点击“验证并添加”。两台服务器都登录成功后才会保存，验证过程不会发送测试邮件。

## 接入你的 Personal Agent

小马邮箱可以充当 Personal Agent 的邮箱入口，面向 OpenAI Dots、Claude Duet、Gemini Agent、Grok Bot、Meta Muse、小豆、千问Go!、灵光、JoyAI、小元、小微和小美等个人助手，也适用于其他 MCP 客户端。

所用的 Agent 需要能在本机启动 stdio 类型的 MCP 服务。

安装应用并添加邮箱后，在 Agent 的 MCP 设置里填一次这条命令：

```sh
"/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop" mcp
```

以上是 macOS 的位置。Windows 默认为 `%LOCALAPPDATA%\Pony Mail\ponymail-desktop.exe`，Linux 的 deb 和 rpm 为 `/usr/bin/ponymail-desktop`，后面的参数相同。

然后就可以问：“我所有邮箱里有哪些未读邮件？”或者“找一下教务处上周发来的邮件。”

Agent 连接时，读取服务会自动在后台启动，一般不用手动管理。关闭小马邮箱的窗口不会停止它。需要停止服务或排查问题时，使用短命令 `ponymail`：

```sh
ponymail service start
ponymail service status
ponymail service stop
ponymail mail check
```

macOS 需要先安装这个短命令：打开小马邮箱，在屏幕顶部的 Pony Mail 菜单中选择“安装 ponymail 命令…”。Windows 安装程序和 Linux 的 deb、rpm 会自动装好。

Agent 读到的邮件按它自己的隐私条款处理。客户端配置、五个工具的用法和密码保存位置见 [MCP 说明](docs/MCP_zh.md)。

## 使用前请了解

- **登录方式：** 暂不支持 OAuth，强制使用 OAuth 的邮箱无法添加。
- **尚未提供：** 转发、全部回复、引用原文，以及打开邮件后自动标为已读。
- **代理：** 默认同时用于收信和发信。有些代理会拦截发信端口，可以取消勾选“发信也使用这个代理”，改为直接连接发件服务器。邮件里的远程图片不走这个代理。
- **已发送邮件：** “已发送”文件夹里是否有副本，取决于邮箱服务商。
- **本地数据：** 邮件缓存、附件和草稿保存在当前用户的数据目录，没有另外加密。
- **定时发送：** 需要应用保持运行。关闭期间到期的邮件会在下次启动时发送。
- **图片：** 远程图片只通过 HTTPS 加载，不显示 CSS 背景图。

## 从源码构建

先安装 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)、Rust stable、Node.js，以及 `package.json` 中指定版本的 pnpm。

```sh
git clone https://github.com/Snake-Konginchrist/ponymail-desktop.git
cd ponymail-desktop
pnpm install --frozen-lockfile
pnpm tauri dev
```

运行 `pnpm tauri build` 可以为当前系统生成安装包。本机构建的应用没有签名和公证。

## 参与开发

界面使用 React 和 TypeScript，账户、IMAP、SMTP、存储和 MCP 由 Rust 处理。

| 路径 | 内容 |
| --- | --- |
| `src/mail`、`src/compose`、`src/settings` | 按任务划分的界面 |
| `src-tauri/src/imap_client` | IMAP 会话、搜索、读信和邮件操作 |
| `src-tauri/src/mime`、`src-tauri/src/smtp` | 邮件解析和发送 |
| `src-tauri/src/readonly` | MCP 和命令行共用的只读入口 |
| `src-tauri/src/mcp.rs` | 独立于界面的只读 MCP 适配层 |
| `src-tauri/src/service` | 后台服务的启动、停止和自动重启 |
| `src-tauri/src/cli` | 命令行工具 |
| `tests` | 使用示例数据的浏览器测试 |

欢迎提交问题和代码。需要运行的检查和安全问题的报告方式见[贡献指南](CONTRIBUTING_zh.md)。

小马邮箱另有独立的 [Android 和 iOS 移动版](https://github.com/Snake-Konginchrist/ponymail-mobile)。

## 联系方式

- 邮箱：[developer@skstudio.cn](mailto:developer@skstudio.cn)
- 个人网站：[snakekongin.com](https://snakekongin.com)
- X：[@SnakeKongin](https://x.com/SnakeKongin)
- Discord：[SK Open Source Community](https://discord.gg/thWGWq7CwA)

## 更新日志

每个版本的变化见[更新日志](CHANGELOG_zh.md)。

## 赞赏支持

小马邮箱（Pony Mail）免费开源。如果它帮到了你，欢迎通过 [Ko-fi](https://ko-fi.com/snakekongin) 或 [Buy Me a Coffee](https://www.buymeacoffee.com/snakekongin) 赞赏：点击下面的徽章，在打开的网页里选择金额并完成支付。也可以用微信扫描赞赏码。点一颗星标也能让更多人看到它。

是否赞赏由你自己决定，支付也由你自己完成。应用不会发起支付或扣款。你的 Personal Agent 可以告诉你 Ko-fi 和 Buy Me a Coffee 这两个赞赏入口，但需要你自己打开并付款。

<table align="center">
  <tr>
    <td align="center">
      <a href="https://ko-fi.com/snakekongin"><img src="https://ko-fi.com/img/githubbutton_sm.svg" width="220" alt="通过 Ko-fi 赞赏"></a>
      <br><br>
      <a href="https://www.buymeacoffee.com/snakekongin"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" width="220" alt="通过 Buy Me a Coffee 赞赏"></a>
    </td>
    <td align="center"><img src="docs/images/wechat-reward.jpg" width="220" alt="微信赞赏码"></td>
  </tr>
</table>

## 星标历史

[![星标历史](https://api.star-history.com/svg?repos=Snake-Konginchrist/ponymail-desktop&type=Date)](https://www.star-history.com/#Snake-Konginchrist/ponymail-desktop&Date)

## 许可证

源代码使用 [MIT 许可证](LICENSE)。小马邮箱是非官方同人项目，与 My Little Pony 权利方没有关联，也未获得其认可。角色、名称和以角色为灵感的图像（包括应用图标）不在 MIT 许可范围内。
