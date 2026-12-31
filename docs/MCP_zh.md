# 只读 MCP 入口

[English](MCP.md) | 简体中文

## 用途

学校邮箱、企业邮箱和国内个人邮箱大多没有现成的 Agent 连接器。小马邮箱桌面版已经能同时登录这些邮箱，这个入口把其中的读取能力交给 personal Agent：一次查看多个邮箱的未读邮件，跨邮箱搜索，读取正文和附件名，不必逐个打开网页或客户端。

入口只能读。它不提供发送、删除、移动和标记，读信也不会改变已读状态。移动版没有这个入口。

personal Agent 需要支持在本机启动标准输入输出（stdio）类型的 MCP 服务。只能连接远程地址的 Agent 无法直接使用。

## 安装与启动

以下命令都在项目根目录（`package.json` 所在目录）执行。系统构建工具、Rust、Node.js 和 pnpm 的要求见 [README](../README_zh.md)。

```sh
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle -- --locked
```

这会构建出一个程序，界面和 MCP 都由它提供。不带 `mcp` 运行即可打开界面、添加邮箱。

启动命令，工作目录为项目根目录：

```sh
./src-tauri/target/release/ponymail-desktop mcp
```

Windows 对应 `src-tauri\target\release\ponymail-desktop.exe mcp`。已安装的应用自带同一入口，macOS 为 `PonyMail.app/Contents/MacOS/ponymail-desktop mcp`。

命令启动后等待 MCP 消息，不显示窗口。标准输出只有协议内容，错误写到标准错误，关闭标准输入即退出。界面不必处于打开状态。

多数 MCP 客户端使用类似下面的配置，字段名以所用客户端的说明为准。`cwd` 填写你电脑上的项目位置；客户端不支持 `cwd` 时，`command` 改用完整路径。

```json
{
  "mcpServers": {
    "ponymail": {
      "command": "./src-tauri/target/release/ponymail-desktop",
      "args": ["mcp"],
      "cwd": "项目根目录"
    }
  }
}
```

## 邮箱配置和密码

直接使用桌面版已保存的多个邮箱，没有第二套账户配置，也不需要 `accounts.json` 或密码环境变量。

1. 打开小马邮箱，在设置里逐个添加邮箱。IMAP 和 SMTP 都验证成功后才会保存。
2. 启动 MCP。之后在界面里添加或移除邮箱，下一次调用立即生效。

| 内容 | 位置 |
| --- | --- |
| 账户配置，macOS | `~/Library/Application Support/cn.skstudio.ponymail.mac/ponymail.sqlite3` |
| 账户配置，Windows | `%LOCALAPPDATA%\cn.skstudio.ponymail.win\ponymail.sqlite3` |
| 每个邮箱的密码或授权码 | macOS 钥匙串或 Windows 凭据管理器，服务名 `cn.skstudio.ponymail`，账户名为该邮箱的 `account_id` |

密码不写入数据库、日志和返回结果。macOS 首次从新构建的程序读取密码时，可能弹出钥匙串授权，需要由你本人允许。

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

网易邮箱要求客户端表明身份。应用在登录后、打开任何文件夹之前发送 IMAP ID，界面和 MCP 都会执行。

## 工具

`account` 可以填 `account_id` 或完整邮箱地址，留空表示全部邮箱。各邮箱独立连接并同时读取，某个邮箱失败时，原因写在它自己的 `error` 里，其他邮箱照常返回。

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
- MCP 模块只引用读取函数，不引用发件、标记、移动和本地缓存写入。
- 邮件由外部发件人撰写，可能含有诱导 Agent 的文字。服务说明要求 Agent 只把它当作资料；涉及转账、验证码或对外发送时，仍应由你确认。

## 代码结构

| 文件 | 职责 |
| --- | --- |
| `src-tauri/src/mcp.rs` | 命令入口、工具声明 |
| `src-tauri/src/mcp/types.rs` | 工具的输入和输出 |
| `src-tauri/src/mcp/source.rs` | 调用现有账户、凭据、IMAP 和解析模块，合并多个邮箱的结果 |
| `src-tauri/src/imap_client/filter.rs` | 搜索条件，与界面搜索共用 |
| `src-tauri/src/imap_client/lookup.rs` | 只读列表和单封读取 |
| `src-tauri/src/imap_client/identity.rs` | IMAP ID |

依赖用 `cargo add` / `cargo remove` 管理：`rmcp`（官方 Rust MCP SDK）、`schemars`、`tokio`、`dirs`。
