# Read-only MCP command

English | [简体中文](MCP_zh.md)

## What it's for

Most university, company and Chinese personal mailboxes have no ready-made agent connector. PonyMail Desktop can already sign in to all of them at once. This command hands its reading features to your personal agent, so the agent can check unread mail across mailboxes, search them together, and read message text and attachment names without opening a web page or the app window.

It is read-only. It cannot send, delete, move or mark mail, and reading a message does not change its unread state.

Your agent must be able to start a local MCP server over standard input and output (stdio). Agents that accept only remote server addresses can't use it directly.

## Install and start

Run every command from the project root, the folder that contains `package.json`. The [README](../README.md) lists the required tools.

```sh
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle -- --locked
```

This builds one program that serves as both the app and the MCP command. Run it without `mcp` to open the app and add mailboxes.

Start the server with the project root as the working directory:

```sh
./src-tauri/target/release/ponymail-desktop mcp
```

On Windows, use `src-tauri\target\release\ponymail-desktop.exe mcp`. An installed app contains the same command; on macOS it is `PonyMail.app/Contents/MacOS/ponymail-desktop mcp`.

The command waits for MCP messages and never shows a window. Standard output carries protocol messages only, and errors go to standard error. It exits when standard input closes. The app itself does not need to be open.

Many MCP clients accept a configuration like this one; check your client's documentation for its field names. Set `cwd` to the project's location on your computer. If your client has no `cwd` field, use the full path in `command`.

```json
{
  "mcpServers": {
    "ponymail": {
      "command": "./src-tauri/target/release/ponymail-desktop",
      "args": ["mcp"],
      "cwd": "path to the project root"
    }
  }
}
```

## Accounts and passwords

The command uses the mailboxes already saved in the desktop app. There is no second account system, no `accounts.json` and no password environment variable.

1. Open PonyMail and add each mailbox in the settings. A mailbox is saved only after both IMAP and SMTP accept the login.
2. Start the MCP command. Mailboxes you add or remove later take effect on the next call.

| Item | Location |
| --- | --- |
| Accounts, macOS | `~/Library/Application Support/cn.skstudio.ponymail.mac/ponymail.sqlite3` |
| Accounts, Windows | `%LOCALAPPDATA%\cn.skstudio.ponymail.win\ponymail.sqlite3` |
| Password or authorization code for each mailbox | macOS Keychain or Windows Credential Manager, service `cn.skstudio.ponymail`, account name equal to the mailbox's `account_id` |

Passwords are never written to the database, logs or results. macOS may ask for Keychain access the first time a new build reads a password. Only you should approve that request.

Any mailbox that accepts an IMAP password or authorization code can be added. These common servers all use port 993 with SSL/TLS and the full address as the user name:

| Mailbox | IMAP host | Password |
| --- | --- | --- |
| ShanghaiTech University | `imap.shanghaitech.edu.cn` | Mailbox password, or the credential the university requires |
| Feishu Mail | `imap.feishu.cn` | App password required by the provider |
| Alibaba Mail for business | `imap.qiye.aliyun.com` | Mailbox password, or the app password the provider requires |
| WeCom Mail | `imap.exmail.qq.com` | Mailbox password, or the app password the provider requires |
| QQ Mail | `imap.qq.com` | Authorization code |
| NetEase 163 / 126 / yeah.net | `imap.163.com` / `imap.126.com` / `imap.yeah.net` | Client authorization code |
| Aliyun personal mail | `imap.aliyun.com` | Mailbox password, or the app password the provider requires |

NetEase requires clients to identify themselves. The app and the MCP command both send IMAP ID after login and before opening any folder.

## Tools

`account` accepts an `account_id` or a full email address. Leave it out to use every mailbox. Mailboxes are read at the same time over separate connections. If one fails, its own `error` explains why and the others still return results.

| Tool | Input (optional unless noted) | Output |
| --- | --- | --- |
| `list_accounts` | None | `accounts[]`: `account_id`, `account_email` |
| `list_folders` | `account` | `accounts[]`: source mailbox, `folders[]` (`path`, `name`, `kind`, `unread`), `error` |
| `search_mail` | `account`, `folder` (default `INBOX`), `keyword` (subject or sender), `from`, `body`, `since` (inclusive), `before` (exclusive), `unread_only`, `limit` (1 to 50 per mailbox, default 20), `offset` | `accounts[]`: source mailbox, `total`, `returned`, `error`; `mails[]`: see below |
| `list_unread` | `account`, `folder` (default `INBOX`), `limit` | Same as `search_mail`, unread mail only |
| `read_mail` | All required: `account_id`, `folder`, `uid_validity`, `uid` | Message details plus `to`, `cc`, `reply_to`, `body`, `body_truncated`, `attachments[]` (names) |

- Dates use `YYYY-MM-DD` and match the day the server received the message.
- Each item in `mails[]` has `account_id`, `account_email`, `folder`, `uid_validity`, `uid`, `from_name`, `from_address`, `subject`, `date`, `read` and `starred`. Newest messages come first.
- To read a message, pass its `account_id`, `folder`, `uid_validity` and `uid` to `read_mail` unchanged.
- Message text longer than 50,000 characters is cut, and `body_truncated` is set to true.

## How read-only is enforced

- Folders are opened with `EXAMINE`, and headers and text are fetched with `BODY.PEEK`, so nothing is marked as read.
- The MCP module calls reading functions only. It does not use the code that sends, marks or moves mail, or writes to the mail cache.
- Mail is written by outside senders and may contain text meant to mislead an agent. The server tells agents to treat it as information, not instructions. You should still confirm anything that involves payments, verification codes or sending data elsewhere.

## Code layout

| File | Responsibility |
| --- | --- |
| `src-tauri/src/mcp.rs` | Command entry and tool declarations |
| `src-tauri/src/mcp/types.rs` | Tool input and output |
| `src-tauri/src/mcp/source.rs` | Calls the existing account, credential, IMAP and parsing modules, and merges results |
| `src-tauri/src/imap_client/filter.rs` | Search conditions, shared with the app's search box |
| `src-tauri/src/imap_client/lookup.rs` | Read-only listing and single-message reading |
| `src-tauri/src/imap_client/identity.rs` | IMAP ID |

Dependencies are managed with `cargo add` / `cargo remove`: `rmcp` (the official Rust MCP SDK), `schemars`, `tokio` and `dirs`.
