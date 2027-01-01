<p align="center"><img src="public/pony.png" width="112" alt="Pony Mail icon"></p>

<h1 align="center">Pony Mail Desktop</h1>

<p align="center"><b>Give your Personal Agent every one of your inboxes.</b></p>

<p align="center">English | <a href="README_zh.md">简体中文</a></p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-yellow.svg"></a>
  <img alt="Platforms: macOS, Windows and Linux" src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-blue.svg">
  <a href="https://v2.tauri.app"><img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB.svg?logo=tauri&logoColor=white"></a>
  <a href="docs/MCP.md"><img alt="MCP: read-only" src="https://img.shields.io/badge/MCP-read--only-2a9d72.svg"></a>
</p>

![Pony Mail unified inbox, shown with sample mail](docs/images/inbox.png)

Your Personal Agent could help with your mail, but it often can't reach it. School, work and personal mailboxes live in different places, and most have no ready-made connector. Pony Mail is the bridge. Enable read-only MCP / CLI access per account in Settings, and your agent can read the selected accounts through [MCP](https://modelcontextprotocol.io), without opening a web page or even the app window.

It is also a complete mail client, so you can read, write and organize mail yourself in one inbox.

## Why Pony Mail

- **Opt in per account.** Your agent can check unread mail across authorized mailboxes, search them together, and read message text and attachment names. Every result says which mailbox it came from.
- **Works where ready-made connectors don't.** Any mailbox that accepts an IMAP password or app password can be added, including university, company, QQ, NetEase 163/126/yeah.net and Aliyun mail.
- **Safe to hand over.** Agents can only read. There is no tool for sending, deleting, moving or marking mail, and reading never changes the unread state.
- **Always ready.** Reading runs in its own background service, which keeps going when you close the window and restarts itself after a crash.
- **Not tied to one agent.** Pony Mail uses the open MCP standard, so you can switch agents without signing in to your mailboxes again.
- **No Pony Mail server.** The app connects straight to your mail providers. Passwords stay in your system's secure storage (macOS Keychain, Windows Credential Manager or the Linux keyring), and mail is cached on your computer.
- **Careful with untrusted mail.** Messages render in a sandbox without scripts or forms. Images stay hidden until you ask for them, so senders can't quietly learn that you opened a message. Links open in your browser and show their real address on hover.
- **Small, native core.** Built with Tauri and Rust, using the system web view instead of shipping a browser.

## Features

### For your Personal Agent

- Five read-only tools: list mailboxes, list folders, search, list unread mail and read a message
- Mailboxes are read at the same time, and an error in one doesn't affect the others
- A separate background service that starts when your agent connects
- The `ponymail` command-line tool for tracking down connection problems

### For you

- Unified inbox plus per-account folders, search, stars, archive and trash
- Bulk actions, unread and starred filters, keyboard shortcuts
- New mail through IMAP IDLE, with polling when a server doesn't support it
- A separate HTTP or SOCKS5 proxy for each account, for both receiving and sending
- Compose with attachments, signatures, an autosaved draft and scheduled sending
- Built-in server settings for personal and business mail and for Chinese universities (985, 211 and newer research universities). Any other IMAP mailbox can be set up by hand
- Light and dark themes, system notifications
- A notice when a new version is available, with one-click update and restart
- Ten languages: English, Simplified and Traditional Chinese, Japanese, Korean, French, German, Spanish, Brazilian Portuguese and Russian

## Get started

### Install

Installers are published on the [Releases](https://github.com/Snake-Konginchrist/ponymail-desktop/releases) page.

- **macOS:** choose `_aarch64.dmg` for Apple Silicon or `_x64.dmg` for Intel (Universal supports both), open it and drag Pony Mail to Applications.
- **Windows:** download and run the `.exe` installer. You can choose the installer language and the install location. The installer is not signed; if SmartScreen shows a warning, select **More info**, then **Run anyway**.
- **Linux:** use the `.deb` on Debian and Ubuntu, the `.rpm` on Fedora and similar systems, or the `.AppImage` elsewhere. Your desktop must provide a keyring service such as GNOME Keyring or KWallet.

### Add a mailbox

1. Enter your address. Fill in the login name only if your provider uses a different one.
2. Enter the password, app password or authorization code your provider allows for third-party clients.
3. Choose your provider from the personal, business or education list, or enter the IMAP and SMTP servers yourself under “Server and username”. When your address matches a known provider, a fill-in button appears; it completes blank fields and never overwrites yours. Implicit TLS and mandatory STARTTLS are supported.
4. If you need a proxy, choose HTTP or SOCKS5 under “Proxy” and enter its address and port. Each account has its own setting, and connects directly by default.
5. Select the verify button. The account is saved only after both servers accept the login. No test mail is sent.

## Connect your Personal Agent

Pony Mail is built to be the mailbox side of a Personal Agent. It is meant for assistants such as OpenAI Dots, Claude Duet, Gemini Agent, Grok Bot, Meta Muse, ByteDance Xiaodou (小豆), Alibaba Qwen Go! (千问Go!), Ant Group Lingguang (灵光), JD JoyAI, Tencent Xiaoyuan (小元), WeChat Xiaowei (小微) and Meituan Xiaomei (小美), as well as any other MCP client.

The agent must be able to start a local stdio MCP server.

Install the app, add your mailboxes, and enter this command once in your agent's MCP settings:

```sh
"/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop" mcp
```

That is the macOS location. On Windows the default is `%LOCALAPPDATA%\Pony Mail\ponymail-desktop.exe`, and the Linux deb and rpm install `/usr/bin/ponymail-desktop`. The arguments are the same.

Then ask things like "What's unread across all my mailboxes?" or "Find the message from the registrar last week."

The background reading service starts by itself when your agent connects, so you rarely need to manage it. Closing the Pony Mail window doesn't stop it. To stop it or track down a problem, use the short `ponymail` command:

```sh
ponymail service start
ponymail service status
ponymail service stop
ponymail mail check
```

On macOS, install the short command first: open Pony Mail and choose “安装 ponymail 命令…” (install the ponymail command) from the Pony Mail menu at the top of the screen. The Windows installer and the Linux deb and rpm set it up for you.

Mail your agent reads is handled under that agent's own privacy terms. The [MCP guide](docs/MCP.md) covers client configuration, the five tools and where credentials are kept.

## Good to know

- **Sign-in:** OAuth is not supported yet, so providers that require it can't be added.
- **Not available yet:** forward, reply all, quoting the original message, and marking a message read when you open it.
- **Proxy:** it covers both receiving and sending by default. Some proxies block outgoing mail ports; clear “Use this proxy for sending too” to connect to the outgoing server directly. Remote images in messages don't use this proxy.
- **Sent mail:** whether a copy appears in the Sent folder depends on your provider.
- **Local data:** cached mail, attachments and drafts are stored in your user data folder without extra encryption.
- **Scheduled mail:** the app must be running. Anything that came due while it was closed is sent at the next launch.
- **Images:** remote images load over HTTPS only, and CSS background images are not shown.

## Build from source

Install the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/), stable Rust, Node.js, and the pnpm version named in `package.json`.

```sh
git clone https://github.com/Snake-Konginchrist/ponymail-desktop.git
cd ponymail-desktop
pnpm install --frozen-lockfile
pnpm tauri dev
```

To build an installer for your current system, run `pnpm tauri build`. Local builds are not signed or notarized.

## Development

React and TypeScript power the interface; Rust handles accounts, IMAP, SMTP, storage and MCP.

| Path | Contents |
| --- | --- |
| `src/mail`, `src/compose`, `src/settings` | Interface, split by task |
| `src-tauri/src/imap_client` | IMAP sessions, search, reading and mailbox actions |
| `src-tauri/src/mime`, `src-tauri/src/smtp` | Message parsing and sending |
| `src-tauri/src/readonly` | Read-only access shared by MCP and the command line |
| `src-tauri/src/mcp.rs` | Read-only MCP adapter, independent of the interface |
| `src-tauri/src/service` | Starting, stopping and restarting the background service |
| `src-tauri/src/cli` | Command-line tool |
| `tests` | Browser tests with sample data |

Bug reports and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) lists the checks to run and how to report a security problem.

Pony Mail also has a separate [mobile app](https://github.com/Snake-Konginchrist/ponymail-mobile) for Android and iOS.

## Contact

- Email: [developer@skstudio.cn](mailto:developer@skstudio.cn)
- Website: [snakekongin.com](https://snakekongin.com)
- X: [@SnakeKongin](https://x.com/SnakeKongin)
- Discord: [SK Open Source Community](https://discord.gg/thWGWq7CwA)

## Changelog

See the [changelog](CHANGELOG.md) for what is in each version.

## Support the project

Pony Mail is free and open source. If it helps you, you can support its development on [Ko-fi](https://ko-fi.com/snakekongin) or [Buy Me a Coffee](https://www.buymeacoffee.com/snakekongin): select a badge below, then choose an amount and pay on the page that opens. If you use WeChat, you can also scan the appreciation code. A star also helps other people find the project.

Supporting the project is your choice, and you make the payment yourself. The app never starts a payment or charges you. Your Personal Agent can tell you about the Ko-fi and Buy Me a Coffee pages, but you open them and pay yourself.

<table align="center">
  <tr>
    <td align="center">
      <a href="https://ko-fi.com/snakekongin"><img src="https://ko-fi.com/img/githubbutton_sm.svg" width="220" alt="Support me on Ko-fi"></a>
      <br><br>
      <a href="https://www.buymeacoffee.com/snakekongin"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" width="220" alt="Buy Me a Coffee"></a>
    </td>
    <td align="center"><img src="docs/images/wechat-reward.jpg" width="220" alt="WeChat appreciation code"></td>
  </tr>
</table>

## Star history

[![Star history chart](https://api.star-history.com/svg?repos=Snake-Konginchrist/ponymail-desktop&type=Date)](https://www.star-history.com/#Snake-Konginchrist/ponymail-desktop&Date)

## License

The source code is released under the [MIT License](LICENSE). Pony Mail is an unofficial fan-made project and is not affiliated with or endorsed by the owners of My Little Pony. Characters, names and character-inspired artwork, including the app icon, are not covered by the MIT License.
