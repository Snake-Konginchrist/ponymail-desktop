<p align="center"><img src="public/pony.png" width="112" alt="PonyMail icon"></p>

<h1 align="center">PonyMail Desktop</h1>

<p align="center"><b>Every inbox in one place, for you and for your personal agent.</b></p>

<p align="center">English | <a href="README_zh.md">简体中文</a></p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-yellow.svg"></a>
  <img alt="Platforms: macOS and Windows" src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-blue.svg">
  <a href="https://v2.tauri.app"><img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB.svg?logo=tauri&logoColor=white"></a>
  <a href="docs/MCP.md"><img alt="MCP: read-only" src="https://img.shields.io/badge/MCP-read--only-2a9d72.svg"></a>
</p>

![PonyMail unified inbox, shown with sample mail](docs/images/inbox.png)

School mail, work mail and personal mail usually live in different apps and web pages, and most personal agents can reach none of them. PonyMail Desktop signs in to all of them over standard IMAP and SMTP, shows them in one inbox, and lets an agent on your computer read them through a built-in [MCP](https://modelcontextprotocol.io) command.

## Why PonyMail

- **Your personal agent can read every mailbox, and only read.** One command lets an MCP client check unread mail across all accounts, search them together and open a message. There is no tool for sending, deleting, moving or marking mail, and reading never changes the unread state.
- **Works where ready-made connectors don't.** Any mailbox that accepts an IMAP password or app password can be added, including university, company, QQ, NetEase 163/126/yeah.net and Aliyun mail.
- **No PonyMail server.** The app connects straight to your mail providers. Passwords stay in the macOS Keychain or Windows Credential Manager, and mail is cached on your computer.
- **Careful with untrusted mail.** Messages render in a sandbox without scripts or forms. Images stay hidden until you ask for them, so senders can't quietly learn that you opened a message. Links open in your browser and show their real address on hover.
- **Small, native core.** Built with Tauri and Rust, using the system web view instead of shipping a browser.

## Features

- Unified inbox plus per-account folders, search, stars, archive and trash
- Bulk actions, unread and starred filters, keyboard shortcuts
- New mail through IMAP IDLE, with polling when a server doesn't support it
- Compose with attachments, signatures, an autosaved draft and scheduled sending
- Light and dark themes, system notifications
- Read-only MCP command for personal agents

The interface is currently in Simplified Chinese.

## Connect your personal agent

PonyMail is built to be the mailbox side of a personal agent. It is meant for assistants such as OpenAI Dots, Claude Duet, Gemini Agent, Grok Bot, Meta Muse, ByteDance Xiaodou (小豆), Alibaba Qwen Go! (千问Go!), Ant Group Lingguang (灵光), JD JoyAI, Tencent Xiaoyuan (小元), WeChat Xiaowei (小微) and Meituan Xiaomei (小美), as well as any other MCP client.

The agent must be able to start a local stdio MCP server. Support differs between products and versions, and we haven't tested each one, so check your agent's MCP settings first.

Add your mailboxes in the app, build it once, and point any MCP client that supports local stdio servers at this command:

```sh
./src-tauri/target/release/ponymail-desktop mcp
```

Then ask things like "What's unread across all my mailboxes?" or "Find the message from the registrar last week." Mail your agent reads is handled under that agent's own privacy terms. The [MCP guide](docs/MCP.md) covers client configuration, the five tools and where credentials are kept.

## Get started

There are no prebuilt downloads yet, so build from source. You need the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/), stable Rust, Node.js, and the pnpm version named in `package.json`.

```sh
git clone https://github.com/Snake-Konginchrist/ponymail-desktop.git
cd ponymail-desktop
pnpm install --frozen-lockfile
pnpm tauri dev
```

To build an installable app for your current system, run `pnpm tauri build`. Local builds are not signed or notarized.

### Add a mailbox

1. Enter your address. Fill in the login name only if your provider uses a different one.
2. Enter the password, app password or authorization code your provider allows for third-party clients.
3. Enter the IMAP and SMTP servers. Implicit TLS and mandatory STARTTLS are supported. The fill-in button completes blank fields for domains it knows and never overwrites yours.
4. Select the verify button. The account is saved only after both servers accept the login. No test mail is sent.

## Good to know

- **Sign-in:** OAuth is not supported yet, so providers that require it can't be added.
- **Not available yet:** forward, reply all, quoting the original message, and marking a message read when you open it.
- **Sent mail:** whether a copy appears in the Sent folder depends on your provider.
- **Local data:** cached mail, attachments and drafts are stored in your user data folder without extra encryption.
- **Scheduled mail:** the app must be running. Anything that came due while it was closed is sent at the next launch.
- **Images:** remote images load over HTTPS only, and CSS background images are not shown.

## Development

React and TypeScript power the interface; Rust handles accounts, IMAP, SMTP, storage and MCP.

| Path | Contents |
| --- | --- |
| `src/mail`, `src/compose`, `src/settings` | Interface, split by task |
| `src-tauri/src/imap_client` | IMAP sessions, search, reading and mailbox actions |
| `src-tauri/src/mime`, `src-tauri/src/smtp` | Message parsing and sending |
| `src-tauri/src/mcp` | Read-only MCP adapter, independent of the interface |
| `tests` | Browser tests with sample data |

Bug reports and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) lists the checks to run and how to report a security problem.

PonyMail also has a separate [mobile app](https://github.com/Snake-Konginchrist/ponymail-mobile) for Android and iOS.

## License

The source code is released under the [MIT License](LICENSE). PonyMail is an unofficial fan-made project and is not affiliated with or endorsed by the owners of My Little Pony. Characters, names and character-inspired artwork, including the app icon, are not covered by the MIT License.
