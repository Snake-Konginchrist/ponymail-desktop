# Read-only MCP command

English | [简体中文](MCP_zh.md)

## What it's for

Most university, company and Chinese personal mailboxes have no ready-made agent connector. Pony Mail Desktop can already sign in to all of them at once. This command hands its reading features to your Personal Agent, so the agent can check unread mail across mailboxes, search them together, and read message text and attachment names without opening a web page or the app window.

It is read-only. It cannot send, delete, move or mark mail, and reading a message does not change its unread state.

Your agent must be able to start a local MCP server over standard input and output (stdio). Agents that accept only remote server addresses can't use it directly.

## Mailbox permissions

New and existing mailboxes default to off. In desktop settings, enable MCP / CLI read access separately for each mailbox. This allows both interfaces to read message bodies and attachment names. Each request checks the same grants, even when given an ID or address.

Stopping the service does not revoke access: the CLI works independently. Turn off the mailbox switch to revoke both interfaces starting with the next request. This does not stop the service or cancel requests already in progress. After upgrading, restart any older service process before relying on these controls.

## Install and start

Download an installer from the [Releases](https://github.com/Snake-Konginchrist/ponymail-desktop/releases) page, install Pony Mail, then open it and add your mailboxes. The app, the MCP command, the background service and the command-line tool are all one program, found here:

| Installation | Program location |
| --- | --- |
| macOS installer | `/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop` |
| Windows installer (default location) | `%LOCALAPPDATA%\Pony Mail\ponymail-desktop.exe` |
| Linux deb or rpm | `/usr/bin/ponymail-desktop` |
| Linux AppImage | The downloaded `.AppImage` file itself, after you make it executable |
| Built from source, macOS and Linux | `./src-tauri/target/release/ponymail-desktop` (run from the project root) |
| Built from source, Windows | `src-tauri\target\release\ponymail-desktop.exe` (run from the project root) |

MCP clients use the command below, shown here for the macOS installer. For any other setup, change the program location and keep the same arguments:

```sh
"/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop" mcp
```

You enter it in the MCP settings once. It uses the full path because some agents can't find the short command.

The command never shows a window, and the app does not need to be open. It connects standard input and output to the background service, and starts the service first if it isn't running. Standard output carries protocol messages only, and errors go to standard error. Closing standard input ends that one connection; the service keeps running.

Many MCP clients accept a configuration like this one; check your client's documentation for its field names. On Windows, enter the full path in `command` instead of `%LOCALAPPDATA%`, and write each backslash twice.

```json
{
  "mcpServers": {
    "ponymail": {
      "command": "/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop",
      "args": ["mcp"]
    }
  }
}
```

## The short ponymail command

When you run commands yourself, use `ponymail` instead of the full path.

- **macOS:** open Pony Mail and choose “安装 ponymail 命令…” (install the ponymail command) from the Pony Mail menu at the top of the screen. It creates a link in `/usr/local/bin`, and macOS asks for an administrator password if that folder isn't writable. It never overwrites another program there.
- **Windows:** the `.exe` installer sets it up, and uninstalling removes it.
- **Linux:** the deb and rpm set it up, and uninstalling removes it. The AppImage doesn't install a short command; run the file itself with the same arguments.
- **Built from source:** use the program location in the table above.

Open a new terminal window after installing it. On macOS, run `sudo rm /usr/local/bin/ponymail` to remove the link after you uninstall the app.

## Background service

The service starts by itself when an agent connects, so you rarely need to manage it.

It is a separate process. It needs no graphical interface and doesn't belong to the window, terminal or agent that started it. It keeps running after you close the Pony Mail window, and only the stop command shuts it down.

Start it:

```sh
ponymail service start
```

Stop it:

```sh
ponymail service stop
```

Check it. The exit code is 3 when the service isn't running:

```sh
ponymail service status
```

- **Confirm it is still running:** close the Pony Mail window, then run `service status`. It reports that the service is running and shows its process ID. The command connects to the service rather than only looking for a process.
- **After you stop it:** the service doesn't start by itself again. The MCP command asks you to run `service start` first.
- **After a crash:** a supervisor process records the reason and restarts the service, waiting 1 second at first and doubling up to 16 seconds. After 5 failed restarts in a row it gives up, and `service status` and the MCP command report the error and the log location. The count resets once the service has run for a minute.
- **If the service is interrupted:** open MCP connections end with an error, and the MCP client has to reconnect.
- **After you restart the computer:** the service doesn't start with the system. It starts the next time an MCP client connects, or when you run `service start`.
- **Before you update or uninstall:** run `service stop`. After an update, start it again. Otherwise the old version keeps running.
- **Log:** `service/service.log` in the data folder listed below. A log over 1 MB is rotated at the next start, and one older file is kept. It contains no passwords or message contents.

The service listens on the loopback address only, on a random port. Connections must present a token that is regenerated at every start and stored in a file only the current user can read.

## Read mail from the command line

The `mail` commands connect to your mailboxes directly, without MCP or the background service. When an agent can't read mail, they show whether the problem is the mailbox connection or the agent's setup.

| Command | Purpose |
| --- | --- |
| `mail accounts` | List authorized mailboxes |
| `mail folders` | List folders and unread counts |
| `mail unread` | Show unread mail from every authorized mailbox |
| `mail search --keyword notice --since 2027-01-01` | Search; also accepts `--from`, `--body`, `--before`, `--folder`, `--limit` and `--offset` |
| `mail read --account MAILBOX --uid-validity N --uid N` | Read one message, using the identifiers from a search or unread list; add `--folder` for other folders |
| `mail check` | For each authorized mailbox, list folders, read one real message, then sign in again to confirm its read state did not change |

To check every authorized mailbox:

```sh
ponymail mail check
```

Every command except `check` accepts `--json`, with the same fields as the MCP tools. Every command except `accounts` accepts `--account` with an `account_id` or a full email address. `check` shows only mailbox addresses, counts and states, never message contents, and exits with a non-zero code if any mailbox fails. It prefers an unread message, and tells you when the inbox has none and the unread state could not be checked.

The command-line tool cannot send, delete, move or mark mail. Its messages are in Simplified Chinese, like the app.

## Accounts and passwords

MCP and the command line use the mailboxes already saved in the desktop app. There is no second account system, no `accounts.json` and no password environment variable.

1. Open Pony Mail and add each mailbox in the settings. A mailbox is saved only after both IMAP and SMTP accept the login.
2. Start the MCP command or the service. Permission changes you make later take effect on the next call.

| Item | Location |
| --- | --- |
| Accounts, macOS | `~/Library/Application Support/cn.skstudio.ponymail.mac/ponymail.sqlite3` |
| Accounts, Windows | `%LOCALAPPDATA%\cn.skstudio.ponymail.win\ponymail.sqlite3` |
| Accounts, Linux | `~/.local/share/cn.skstudio.ponymail.linux/ponymail.sqlite3` |
| Background service log and state | The `service` folder next to the accounts file |
| Password or authorization code for each mailbox | macOS Keychain, Windows Credential Manager or the Linux keyring (Secret Service), service `cn.skstudio.ponymail`, account name equal to the mailbox's `account_id` |

Passwords are never written to the database, logs or results. macOS may ask for Keychain access the first time a new build reads a password. Only you should approve that request. On Linux the keyring service must be running and unlocked, which normally happens when you sign in to the desktop. Passwords can't be read on a server without a desktop session.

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

ShanghaiTech, QQ, 163, 126, yeah.net and Aliyun personal addresses are recognized automatically: select “Fill blanks”. Feishu, Alibaba and WeCom business mailboxes use each company's own domain, so pick the provider from “Email provider”. Enter any other server by hand. Many Chinese universities are recognized by address as well. The provider lists are kept in the `config/providers` folder.

### Proxy

Each mailbox can have its own proxy. Without one, Pony Mail connects directly. Open an account in Pony Mail's settings and choose a type under “Proxy”:

| Field | Meaning |
| --- | --- |
| Type | HTTP (using CONNECT) or SOCKS5 |
| Proxy address and port | For example `127.0.0.1` and `1080`, without a protocol |
| User name and password | Optional, for proxies that require sign-in |

- Before saving, Pony Mail signs in to the incoming and outgoing servers with these settings, and saves nothing if that fails. You don't need to enter the mailbox password again to change only the proxy.
- Proxy settings are stored with the account in the same database. The proxy password is kept separately in the system credential store, under the `account_id` followed by `:proxy`, and never appears in the database, logs or results. Enter it again after you change the proxy's address, port, type or user name.
- The app, the background service, MCP and the command line all read these settings, and a change applies to the next read.
- If the proxy is unavailable you get an error. Pony Mail never falls back to a direct connection.
- Encryption runs between your computer and the mail server, so the proxy can't see your mailbox password or messages. The proxy resolves the mail server's name. An HTTP proxy receives its own user name and password unencrypted, so use one only on a network you trust.
- Sending from the app also uses the proxy by default. Clear “Use this proxy for sending too” to connect directly instead. MCP and the command line can't send mail, so this option doesn't affect them.

NetEase requires clients to identify themselves. The app, the MCP command and the command-line tool all send IMAP ID after login and before opening any folder. If a server rejects it, a warning goes to standard error and the service log. If opening a folder then fails, the error says that Unsafe Login is a possible cause.

## Tools

`account` accepts an `account_id` or a full email address. Leave it out to use every authorized mailbox. Mailboxes are read at the same time over separate connections. If one fails, its own `error` explains why and the others still return results.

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
- MCP and the command line share the `readonly` module, which calls reading functions only. It does not use the code that sends, marks or moves mail, or writes to the mail cache.
- Mail is written by outside senders and may contain text meant to mislead an agent. The server tells agents to treat it as information, not instructions. You should still confirm anything that involves payments, verification codes or sending data elsewhere.

## Build from source

The [README](../README.md#build-from-source) lists the required tools. Run these commands from the project root, the folder that contains `package.json`:

```sh
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle -- --locked
```

## Code layout

| File | Responsibility |
| --- | --- |
| `src-tauri/src/mcp.rs` | MCP tool declarations |
| `src-tauri/src/service.rs` | Starts, stops and checks the background service |
| `src-tauri/src/service/supervisor.rs` | Supervisor process, worker process and restarts |
| `src-tauri/src/service/link.rs` | Local connection between commands and the service |
| `src-tauri/src/service/state.rs` | Running lock, stop marker, connection details and log |
| `src-tauri/src/cli.rs` | Command entry |
| `src-tauri/src/shortcut.rs`, `src-tauri/windows/hooks.nsh`, `src-tauri/linux/ponymail` | Install the short `ponymail` command |
| `src-tauri/src/cli/mail.rs` | Reading mail from the command line |
| `src-tauri/src/cli/text.rs` | Terminal output |
| `src-tauri/src/cli/check.rs` | Real mail-reading check |
| `src-tauri/src/readonly/types.rs` | Input and output of read requests |
| `src-tauri/src/readonly/source.rs` | Calls the existing account, credential, IMAP and parsing modules, and merges results |
| `src-tauri/src/proxy.rs` | Opens a tunnel through an HTTP or SOCKS5 proxy |
| `src-tauri/src/imap_client/connect.rs` | Opens the encrypted IMAP connection, directly or through a proxy |
| `src-tauri/src/secret.rs` | Reads mailbox and proxy passwords from the system credential store |
| `src-tauri/src/imap_client/filter.rs` | Search conditions, shared with the app's search box |
| `src-tauri/src/imap_client/lookup.rs` | Read-only listing and single-message reading |
| `src-tauri/src/imap_client/identity.rs` | IMAP ID |

Dependencies are managed with `cargo add` / `cargo remove`: `rmcp` (the official Rust MCP SDK), `schemars`, `tokio`, `dirs`, `clap`, `native-tls`, `keyring`, `libc` (macOS and Linux) and `windows-sys` (Windows).
