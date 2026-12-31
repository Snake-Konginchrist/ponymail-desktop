# Changelog

[简体中文](CHANGELOG_zh.md)

This file lists the notable changes in each version. It follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and version numbers follow [Semantic Versioning](https://semver.org/).

## [0.1.1]

MCP and CLI mailbox access now requires explicit permission per account. Protect new drafts during sending, retry temporary SMTP refusals and recover from failed updates.

## [0.1.0] - 2027-01-01

The first version of Pony Mail for macOS, Windows and Linux.

### For your Personal Agent

- Read-only MCP access to every mailbox you add: list mailboxes and folders, search, list unread mail and read a message. Reading doesn't change the unread state.
- A background service that starts when an agent connects, keeps running after the window closes and restarts after a crash.
- The `ponymail` command for managing the service and reading mail from a terminal.

### Mail

- Unified inbox plus per-account folders, search, stars, archive, trash and bulk actions.
- New mail through IMAP IDLE, with polling when a server doesn't support it, and system notifications.
- Compose with attachments, signatures, an autosaved draft and scheduled sending.
- Links open in the browser. Remote images stay hidden until you choose to show them.

### Accounts

- Server presets for personal and business mail and for Chinese universities (985, 211 and newer research universities). Other IMAP mailboxes can be set up by hand.
- A separate HTTP or SOCKS5 proxy for each account, for receiving and sending.
- Passwords are kept in the system keychain, credential manager or keyring.

### Interface

- Three-pane layout with matching light and dark themes. The current account is highlighted and addresses are shown in full.
- Ten languages, which you can change in Settings.

### Updates

- The app checks for new versions, tells you when one is available and installs it when you choose to.

### Known limits

- OAuth sign-in is not supported, so providers that require it can't be added.
- Forward, reply all, quoting the original message and marking a message read when you open it are not available yet.
- University presets were checked by connecting to the servers, not by signing in to an account.

[0.1.0]: https://github.com/Snake-Konginchrist/ponymail-desktop/tree/v0.1.0
