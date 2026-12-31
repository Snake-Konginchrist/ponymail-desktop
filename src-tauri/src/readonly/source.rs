//! 把读取请求转交给客户端已有的账户配置、系统凭据、IMAP 和邮件解析模块。
//! 只引用读取函数，不接触发件、标记或移动，也不写入本地缓存。
use super::types::*;
use crate::{
    db::{Reply, Store},
    imap_client::{self, Filter, Found},
    mime,
    model::{Account, RawMail, Summary},
    secret,
};
use mail_parser::DateTime;

const INBOX: &str = "INBOX";
/// 避免一封超长邮件占满 Agent 的上下文。
const BODY_CHARS: usize = 50_000;

#[derive(Clone)]
pub struct Source {
    store: Store,
}

impl Source {
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    /// 与界面使用同一个数据库。
    pub fn local() -> Reply<Self> {
        Ok(Self::new(Store::within(crate::data_dir()?)))
    }

    /// 每次重新读取配置，在界面中添加或移除邮箱后不必重启后台服务。
    fn all(&self) -> Reply<Vec<Account>> {
        // 首次使用前没有数据库，读取入口不替界面创建。
        if !self.store.0.exists() {
            return Ok(Vec::new());
        }
        super::permissions::allowed(&self.store.open()?)
    }

    fn pick(&self, wanted: Option<&str>) -> Reply<Vec<Account>> {
        let all = self.all()?;
        if all.is_empty() {
            return Err("没有已授权的邮箱，请在桌面版设置中开启 MCP / CLI 只读权限".into());
        }
        let Some(wanted) = wanted.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(all);
        };
        let found: Vec<_> = all
            .into_iter()
            .filter(|a| a.id == wanted || a.email.eq_ignore_ascii_case(wanted))
            .collect();
        if found.is_empty() {
            return Err("邮箱不存在或未授权，请在桌面版设置中检查 MCP / CLI 权限".into());
        }
        Ok(found)
    }

    pub fn accounts(&self) -> Reply<AccountList> {
        Ok(AccountList {
            accounts: self.all()?.iter().map(info).collect(),
        })
    }

    pub fn folders(&self, input: FolderInput) -> Reply<FolderList> {
        let accounts = self.pick(input.account.as_deref())?;
        let results = each(&accounts, |a| imap_client::folders(a, &secret::load(a)?));
        let accounts = accounts
            .iter()
            .zip(results)
            .map(|(account, result)| {
                let (folders, error) = split(result);
                AccountFolders {
                    account: info(account),
                    folders: folders
                        .unwrap_or_default()
                        .into_iter()
                        .map(|f| FolderInfo {
                            path: f.path,
                            name: f.name,
                            kind: f.kind,
                            unread: f.unread,
                        })
                        .collect(),
                    error,
                }
            })
            .collect();
        Ok(FolderList { accounts })
    }

    pub fn search(&self, input: SearchInput) -> Reply<MailList> {
        let filter = Filter {
            text: input.keyword.unwrap_or_default(),
            from: input.from.unwrap_or_default(),
            body: input.body.unwrap_or_default(),
            since: input.since.unwrap_or_default(),
            before: input.before.unwrap_or_default(),
            unread: input.unread_only,
        };
        let accounts = self.pick(input.account.as_deref())?;
        let folder = folder(input.folder);
        let limit = input.limit.unwrap_or(20).clamp(1, 50) as usize;
        let results = each(&accounts, |a| {
            let secret = secret::load(a)?;
            imap_client::find(a, &secret, &folder, &filter, input.offset, limit)
        });
        Ok(merge(&accounts, &folder, results))
    }

    pub fn unread(&self, input: UnreadInput) -> Reply<MailList> {
        self.search(SearchInput {
            account: input.account,
            folder: input.folder,
            limit: input.limit,
            unread_only: true,
            ..SearchInput::default()
        })
    }

    pub fn read(&self, input: ReadInput) -> Reply<MailContent> {
        if input.account_id.trim().is_empty() {
            return Err("请指定邮件所在的邮箱".into());
        }
        let account = self.pick(Some(&input.account_id))?.remove(0);
        let raw = imap_client::read(
            &account,
            &secret::load(&account)?,
            &input.folder,
            input.uid_validity,
            input.uid,
        )?;
        content(&account, &input.folder, input.uid_validity, &raw)
    }
}

/// 各邮箱独立连接并同时执行，一个邮箱变慢或失败不影响其他邮箱。
fn each<T: Send>(
    accounts: &[Account],
    task: impl Fn(&Account) -> Reply<T> + Sync,
) -> Vec<Reply<T>> {
    std::thread::scope(|scope| {
        let running: Vec<_> = accounts
            .iter()
            .map(|account| scope.spawn(|| task(account)))
            .collect();
        running
            .into_iter()
            .map(|job| {
                job.join()
                    .unwrap_or_else(|_| Err("读取这个邮箱时异常结束".into()))
            })
            .collect()
    })
}

fn merge(accounts: &[Account], folder: &str, results: Vec<Reply<Found>>) -> MailList {
    let mut list = MailList {
        accounts: Vec::new(),
        mails: Vec::new(),
    };
    let mut dated = Vec::new();
    for (account, result) in accounts.iter().zip(results) {
        let (found, error) = split(result);
        let mut status = AccountStatus {
            account: info(account),
            total: 0,
            returned: 0,
            error,
        };
        if let Some(found) = found {
            status.total = found.total;
            for raw in &found.rows {
                // 个别邮件头损坏时略过这一封，returned 会少于预期。
                if let Ok(summary) = mime::summary(raw, &account.id, folder) {
                    status.returned += 1;
                    dated.push((
                        summary.date,
                        item(account, found.validity, raw.uid, summary),
                    ));
                }
            }
        }
        list.accounts.push(status);
    }
    dated.sort_by_key(|(date, _)| std::cmp::Reverse(*date));
    list.mails = dated.into_iter().map(|(_, mail)| mail).collect();
    list
}

fn content(account: &Account, folder: &str, validity: u32, raw: &RawMail) -> Reply<MailContent> {
    let summary = mime::summary(raw, &account.id, folder)?;
    let detail = mime::detail(&raw.bytes)?;
    let end = detail.text.char_indices().nth(BODY_CHARS).map(|(i, _)| i);
    Ok(MailContent {
        mail: item(account, validity, raw.uid, summary),
        to: detail.to,
        cc: detail.cc,
        reply_to: detail.reply_to,
        body: detail.text[..end.unwrap_or(detail.text.len())].to_owned(),
        body_truncated: end.is_some(),
        attachments: detail.files,
    })
}

fn item(account: &Account, validity: u32, uid: u32, mail: Summary) -> MailItem {
    MailItem {
        account: info(account),
        folder: mail.folder,
        uid_validity: validity,
        uid,
        from_name: mail.sender,
        from_address: mail.address,
        subject: mail.subject,
        date: (mail.date != 0).then(|| DateTime::from_timestamp(mail.date / 1000).to_rfc3339()),
        read: mail.read,
        starred: mail.starred,
    }
}

fn info(account: &Account) -> AccountInfo {
    AccountInfo {
        account_id: account.id.clone(),
        account_email: account.email.clone(),
    }
}

fn folder(value: Option<String>) -> String {
    value
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| INBOX.into())
}

fn split<T>(result: Reply<T>) -> (Option<T>, Option<String>) {
    match result {
        Ok(value) => (Some(value), None),
        Err(error) => (None, Some(error)),
    }
}

#[cfg(test)]
mod tests;
