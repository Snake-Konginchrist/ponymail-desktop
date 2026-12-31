# 只读 MCP 入口

[English](MCP.md) | 简体中文

## 用途

学校邮箱、企业邮箱和国内个人邮箱大多没有现成的 Agent 连接器。小马邮箱桌面版已经能同时登录这些邮箱，这个入口把其中的读取能力交给 Personal Agent：一次查看多个邮箱的未读邮件，跨邮箱搜索，读取正文和附件名，不必逐个打开网页或客户端。

入口只能读。它不提供发送、删除、移动和标记，读信也不会改变已读状态。移动版没有这个入口。

Personal Agent 需要支持在本机启动标准输入输出（stdio）类型的 MCP 服务。只能连接远程地址的 Agent 无法直接使用。

## 账户权限

新旧邮箱默认均未授权。在桌面版设置中逐个开启「MCP / CLI 只读权限」，两种入口即可读取该邮箱的邮件正文和附件名。每次请求都检查同一份授权，指定 ID 或邮箱地址也不例外。

停止后台服务不会撤权，命令行仍可独立读取。关闭对应邮箱的开关才能同时撤销两种入口的权限，从下次请求起生效，不会停止服务或取消已在处理的请求。升级后请先重启仍在运行的旧版服务，以免旧进程继续使用旧规则。

## 安装与启动

从 [Releases](https://github.com/Snake-Konginchrist/ponymail-desktop/releases) 页面下载安装包，安装后打开小马邮箱并添加邮箱。界面、MCP、后台服务和命令行工具都在同一个程序里，程序位置如下：

| 安装方式 | 程序位置 |
| --- | --- |
| macOS 安装包 | `/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop` |
| Windows 安装包（默认位置） | `%LOCALAPPDATA%\Pony Mail\ponymail-desktop.exe` |
| Linux deb 或 rpm | `/usr/bin/ponymail-desktop` |
| Linux AppImage | 下载的 `.AppImage` 文件本身，需要先允许它执行 |
| 从源码构建，macOS 和 Linux | `./src-tauri/target/release/ponymail-desktop`（工作目录为项目根目录） |
| 从源码构建，Windows | `src-tauri\target\release\ponymail-desktop.exe`（工作目录为项目根目录） |

MCP 客户端使用的启动命令如下，这里以 macOS 安装包为例。其他情况替换程序位置，参数相同：

```sh
"/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop" mcp
```

MCP 设置只需填一次。这里使用完整路径，因为有些 Agent 找不到短命令。

命令不显示窗口，界面也不必打开。它把标准输入输出接到后台服务，服务没有运行时会先启动服务。标准输出只有协议内容，错误写到标准错误。关闭标准输入只结束这一次连接，后台服务继续运行。

多数 MCP 客户端使用类似下面的配置，字段名以所用客户端的说明为准。Windows 的 `command` 请填写完整路径，不要使用 `%LOCALAPPDATA%`，路径中的反斜杠写成两个。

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

## 短命令 ponymail

手动运行命令时用 `ponymail`，不必输入完整路径。

- **macOS：** 打开小马邮箱，在屏幕顶部的 Pony Mail 菜单中选择“安装 ponymail 命令…”。它在 `/usr/local/bin` 创建一个链接，没有写入权限时由系统询问管理员密码。如果该位置已有其他程序，不会覆盖。
- **Windows：** `.exe` 安装程序会自动装好，卸载时一并删除。
- **Linux：** deb 和 rpm 会自动装好，卸载时一并删除。AppImage 不安装短命令，直接运行该文件并加上参数。
- **从源码构建：** 使用上表中的程序位置。

安装后需要打开新的终端窗口。macOS 卸载应用后，可以执行 `sudo rm /usr/local/bin/ponymail` 删除链接。

## 后台服务

Agent 连接时，服务会自动启动，一般不用手动管理。

它是独立进程，不依赖图形界面，也不属于启动它的窗口、终端或 Agent。关闭小马邮箱窗口后它继续运行，只能用停止命令关闭。

启动：

```sh
ponymail service start
```

停止：

```sh
ponymail service stop
```

查看状态，未运行时退出码为 3：

```sh
ponymail service status
```

- **确认服务仍在运行：** 关闭小马邮箱窗口后执行 `service status`，会显示“后台服务正在运行”和进程编号。这条命令会实际连接服务，不只检查进程是否存在。
- **停止之后：** 服务不会自行启动，MCP 命令会提示先运行 `service start`。
- **异常退出：** 监护进程会记录原因并自动重启，间隔从 1 秒逐次加倍到 16 秒。连续 5 次重启都失败后停止尝试，`service status` 和 MCP 命令会给出错误和日志位置。运行超过一分钟后重新计数。
- **服务中断时：** 正在使用的 MCP 连接会报错并结束，由 MCP 客户端重新连接。
- **电脑重启后：** 服务不会随系统启动。MCP 客户端下次连接时会自动启动它，也可以手动执行 `service start`。
- **更新或卸载前：** 先执行 `service stop`。更新后再启动，否则后台仍是旧版本。
- **日志：** 位于下表的数据目录中的 `service/service.log`，超过 1 MB 时在下次启动时轮换，只保留上一份。日志不含密码和邮件内容。

服务只监听本机回环地址，端口随机。连接时要出示每次启动重新生成的令牌，令牌文件只有当前用户可以读取。

## 命令行读信

`mail` 命令直接连接邮箱，不经过 MCP 和后台服务。MCP 读不到邮件时，可以用它判断问题出在邮箱连接还是 Agent 配置。

| 命令 | 用途 |
| --- | --- |
| `mail accounts` | 列出已授权的邮箱 |
| `mail folders` | 列出文件夹和未读数 |
| `mail unread` | 查看全部已授权邮箱的未读邮件 |
| `mail search --keyword 通知 --since 2027-01-01` | 搜索，还支持 `--from`、`--body`、`--before`、`--folder`、`--limit`、`--offset` |
| `mail read --account 邮箱 --uid-validity 数字 --uid 数字` | 读取一封邮件，标识取自搜索或未读结果，其他文件夹加 `--folder` |
| `mail check` | 逐个邮箱列文件夹、实际读一封信，再重新登录确认已读状态没有变化 |

例如检查全部已授权邮箱：

```sh
ponymail mail check
```

除 `check` 外都可以加 `--json`，字段与 MCP 工具一致。除 `accounts` 外都可以加 `--account`，填写 `account_id` 或完整邮箱地址。`check` 只显示邮箱地址、数量和状态，不显示邮件内容，任何一个邮箱失败时退出码不为 0。它优先读取未读邮件；收件箱没有未读邮件时会说明未能检查未读状态。

命令行工具没有发送、删除、移动和标记的命令。

## 邮箱配置和密码

直接使用桌面版已保存的多个邮箱，没有第二套账户配置，也不需要 `accounts.json` 或密码环境变量。

1. 打开小马邮箱，在设置里逐个添加邮箱。IMAP 和 SMTP 都验证成功后才会保存。
2. 启动 MCP 或后台服务。之后在界面里更改授权，下一次调用立即生效。

| 内容 | 位置 |
| --- | --- |
| 账户配置，macOS | `~/Library/Application Support/cn.skstudio.ponymail.mac/ponymail.sqlite3` |
| 账户配置，Windows | `%LOCALAPPDATA%\cn.skstudio.ponymail.win\ponymail.sqlite3` |
| 账户配置，Linux | `~/.local/share/cn.skstudio.ponymail.linux/ponymail.sqlite3` |
| 后台服务的日志和状态 | 与账户配置同一目录下的 `service` 文件夹 |
| 每个邮箱的密码或授权码 | macOS 钥匙串、Windows 凭据管理器或 Linux 密钥环（Secret Service），服务名 `cn.skstudio.ponymail`，账户名为该邮箱的 `account_id` |

密码不写入数据库、日志和返回结果。macOS 首次从新构建的程序读取密码时，可能弹出钥匙串授权，需要由你本人允许。Linux 需要密钥环服务处于运行和解锁状态，通常登录桌面后就已满足；没有桌面会话的服务器上读取不到密码。

任何支持 IMAP 密码或授权码登录的邮箱都能接入。常见的收信服务器如下，端口均为 993，加密方式为 SSL/TLS，用户名为完整邮箱地址：

| 邮箱 | IMAP 主机 | 密码 |
| --- | --- | --- |
| 上海科技大学 | `imap.shanghaitech.edu.cn` | 邮箱密码或学校要求的凭据 |
| 飞书企业邮箱 | `imap.feishu.cn` | 服务商要求的专用密码 |
| 阿里企业邮箱 | `imap.qiye.aliyun.com` | 邮箱密码或服务商要求的专用密码 |
| 企业微信邮箱 | `imap.exmail.qq.com` | 邮箱密码或服务商要求的专用密码 |
| QQ 邮箱 | `imap.qq.com` | 授权码 |
| 网易 163 / 126 / yeah.net | `imap.163.com` / `imap.126.com` / `imap.yeah.net` | 客户端授权码 |
| 阿里云个人邮箱 | `imap.aliyun.com` | 邮箱密码或服务商要求的专用密码 |

上海科技大学、QQ、163、126、yeah.net 和阿里云个人邮箱可以按地址自动识别，点“补全空白项”即可。飞书、阿里和企业微信的企业邮箱使用各公司自己的域名，请在“邮箱服务商”里选择。其他邮箱手动填写。许多中国高校的邮箱也能按地址识别。服务商名单保存在 `config/providers` 文件夹。

### 代理

每个邮箱可以单独设置代理，默认直接连接。在小马邮箱的设置里点开一个账户，在“代理”中选择类型：

| 项目 | 说明 |
| --- | --- |
| 类型 | HTTP（使用 CONNECT）或 SOCKS5 |
| 代理地址和端口 | 例如 `127.0.0.1` 和 `1080`，地址不包含协议 |
| 用户名和密码 | 选填，代理要求登录时填写 |

- 保存前会按这份设置实际登录一次收件和发件服务器，失败时不保存。只改代理不需要重新输入邮箱密码。
- 代理设置随账户配置保存在同一个数据库。代理密码单独保存在系统凭据中，账户名为 `account_id` 加 `:proxy`，不写入数据库、日志和返回结果。修改代理地址、端口、类型或用户名后，需要重新输入代理密码。
- 界面、后台服务、MCP 和命令行都从这里读取同一份设置，修改后下一次读取立即生效。
- 代理不可用时会报错，不会改为直接连接。
- 加密在本机和邮箱服务器之间完成，代理看不到邮箱密码和邮件内容。邮箱服务器的域名由代理解析。HTTP 代理的用户名和密码以明文发送给代理，请只在可信网络中使用。
- 界面里的发信默认也使用这个代理，可以取消勾选“发信也使用这个代理”改为直接连接。MCP 和命令行不能发信，不受这个选项影响。

网易邮箱要求客户端表明身份。应用在登录后、打开任何文件夹之前发送 IMAP ID，界面、MCP 和命令行都会执行。服务器拒绝时，标准错误和服务日志会给出警告；如果之后打开文件夹失败，错误信息会注明可能是 Unsafe Login。

## 工具

`account` 可以填 `account_id` 或完整邮箱地址，留空表示全部已授权邮箱。各邮箱独立连接并同时读取，某个邮箱失败时，原因写在它自己的 `error` 里，其他邮箱照常返回。

| 工具 | 输入（均可省略，另有说明除外） | 输出 |
| --- | --- | --- |
| `list_accounts` | 无 | `accounts[]`：`account_id`、`account_email` |
| `list_folders` | `account` | `accounts[]`：来源邮箱、`folders[]`（`path`、`name`、`kind`、`unread`）、`error` |
| `search_mail` | `account`、`folder`（默认 `INBOX`）、`keyword`（主题或发件人）、`from`、`body`、`since`（含当天）、`before`（不含当天）、`unread_only`、`limit`（每个邮箱 1 到 50，默认 20）、`offset` | `accounts[]`：来源邮箱、`total`、`returned`、`error`；`mails[]`：见下 |
| `list_unread` | `account`、`folder`（默认 `INBOX`）、`limit` | 与 `search_mail` 相同，只含未读邮件 |
| `read_mail` | 全部必填：`account_id`、`folder`、`uid_validity`、`uid` | 邮件信息，以及 `to`、`cc`、`reply_to`、`body`、`body_truncated`、`attachments[]`（附件名） |

- 日期写作 `YYYY-MM-DD`，按服务器收到邮件的日期筛选。
- `mails[]` 的每一项包含 `account_id`、`account_email`、`folder`、`uid_validity`、`uid`、`from_name`、`from_address`、`subject`、`date`、`read`、`starred`，按时间从新到旧。
- 读信时把同一项的 `account_id`、`folder`、`uid_validity` 和 `uid` 原样传给 `read_mail`。
- 正文超过 5 万字时只返回开头，并把 `body_truncated` 设为真。

## 只读如何保证

- 文件夹用 `EXAMINE` 只读打开，正文和邮件头用 `BODY.PEEK` 获取，不会设置已读标记。
- MCP 和命令行共用 `readonly` 模块，它只引用读取函数，不引用发件、标记、移动和本地缓存写入。
- 邮件由外部发件人撰写，可能含有诱导 Agent 的文字。服务说明要求 Agent 只把它当作资料；涉及转账、验证码或对外发送时，仍应由你确认。

## 从源码构建

需要的系统构建工具、Rust、Node.js 和 pnpm 见 [README](../README_zh.md#从源码构建)。在项目根目录（`package.json` 所在目录）执行：

```sh
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle -- --locked
```

## 代码结构

| 文件 | 职责 |
| --- | --- |
| `src-tauri/src/mcp.rs` | MCP 工具声明 |
| `src-tauri/src/service.rs` | 启动、停止和查看后台服务 |
| `src-tauri/src/service/supervisor.rs` | 监护进程、工作进程和自动重启 |
| `src-tauri/src/service/link.rs` | 命令与后台服务之间的本机连接 |
| `src-tauri/src/service/state.rs` | 运行锁、停止标记、连接信息和日志 |
| `src-tauri/src/cli.rs` | 命令入口 |
| `src-tauri/src/shortcut.rs`、`src-tauri/windows/hooks.nsh`、`src-tauri/linux/ponymail` | 安装短命令 `ponymail` |
| `src-tauri/src/cli/mail.rs` | 命令行读信 |
| `src-tauri/src/cli/text.rs` | 终端文字排版 |
| `src-tauri/src/cli/check.rs` | 真实读信自检 |
| `src-tauri/src/readonly/types.rs` | 读取请求的输入和输出 |
| `src-tauri/src/readonly/source.rs` | 调用现有账户、凭据、IMAP 和解析模块，合并多个邮箱的结果 |
| `src-tauri/src/proxy.rs` | 经 HTTP 或 SOCKS5 代理建立通道 |
| `src-tauri/src/imap_client/connect.rs` | 直接或经代理建立加密的 IMAP 连接 |
| `src-tauri/src/secret.rs` | 从系统凭据读取邮箱密码和代理密码 |
| `src-tauri/src/imap_client/filter.rs` | 搜索条件，与界面搜索共用 |
| `src-tauri/src/imap_client/lookup.rs` | 只读列表和单封读取 |
| `src-tauri/src/imap_client/identity.rs` | IMAP ID |

依赖用 `cargo add` / `cargo remove` 管理：`rmcp`（官方 Rust MCP SDK）、`schemars`、`tokio`、`dirs`、`clap`、`native-tls`、`keyring`、`libc`（macOS 和 Linux）和 `windows-sys`（Windows）。
