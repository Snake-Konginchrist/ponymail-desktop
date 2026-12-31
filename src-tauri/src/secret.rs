//! 登录一个邮箱所需的密码，只在使用时从系统凭据读取，不进入账户配置和数据库。

use crate::{
    db::{Reply, credential, password},
    model::Account,
};
use keyring::Error::NoEntry;

/// 不实现 Debug 和序列化，避免意外写进日志或返回结果。
pub struct Secret {
    pub password: String,
    /// 代理没有启用或不需要用户名时为空。
    pub proxy: String,
}

/// 读取账户当前配置真正需要的密码。
pub fn load(account: &Account) -> Reply<Secret> {
    Ok(Secret {
        password: password(&account.id)?,
        proxy: if account.proxy.needs_password() {
            proxy(&account.id)?
        } else {
            String::new()
        },
    })
}

/// 与邮箱密码分开保存，两者可以独立修改和删除。
fn entry(id: &str) -> Reply<keyring::Entry> {
    credential(&format!("{id}:proxy"))
}

pub fn proxy(id: &str) -> Reply<String> {
    entry(id)?
        .get_password()
        .map_err(|_| "无法读取代理密码，请在账户设置中重新输入".into())
}

pub fn save_proxy(id: &str, password: &str) -> Reply<()> {
    entry(id)?
        .set_password(password)
        .map_err(|_| "代理密码保存失败".into())
}

pub fn remove_proxy(id: &str) -> Reply<()> {
    match entry(id)?.delete_credential() {
        Ok(()) | Err(NoEntry) => Ok(()),
        Err(_) => Err("无法从系统凭据管理器移除代理密码".into()),
    }
}
