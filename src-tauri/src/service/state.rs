//! 后台服务的磁盘状态：运行锁、连接信息、停止标记和日志。
//! 是否在运行只以文件锁为准。进程无论怎样结束，系统都会释放锁，不会留下假状态。

use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{ErrorKind, Write},
    path::PathBuf,
};
use uuid::Uuid;

const LOG_LIMIT: u64 = 1024 * 1024;

/// 工作进程的本机地址。令牌只允许当前用户读取，其他用户无法借端口读信。
#[derive(Serialize, Deserialize)]
pub struct Endpoint {
    pub port: u16,
    pub token: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stop {
    Requested,
    Failed,
}

pub struct Home(PathBuf);

impl Home {
    pub fn open() -> Result<Self, String> {
        Self::at(crate::data_dir()?.join("service"))
    }

    pub fn at(dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&dir).map_err(|_| "无法创建后台服务的数据目录")?;
        Ok(Self(dir))
    }

    /// 监护进程在整个生命周期内持有返回的文件。已有实例时返回空。
    pub fn lock(&self) -> Result<Option<File>, String> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.0.join("lock"))
            .map_err(|_| "无法访问后台服务的运行锁")?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(_)) => Err("无法检查后台服务的运行锁".into()),
        }
    }

    pub fn locked(&self) -> Result<bool, String> {
        Ok(self.lock()?.is_none())
    }

    pub fn publish(&self, port: u16) -> Result<String, String> {
        let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let endpoint = Endpoint { port, token };
        let json = serde_json::to_string(&endpoint).map_err(|_| "无法生成连接信息")?;
        // 先写临时文件再替换，读取方不会看到写了一半的内容。
        let draft = self.0.join("endpoint.tmp");
        let _ = fs::remove_file(&draft);
        private()
            .create_new(true)
            .open(&draft)
            .and_then(|mut file| file.write_all(json.as_bytes()))
            .and_then(|()| fs::rename(&draft, self.0.join("endpoint.json")))
            .map_err(|_| "无法保存后台服务的连接信息")?;
        Ok(endpoint.token)
    }

    pub fn endpoint(&self) -> Option<Endpoint> {
        let json = fs::read(self.0.join("endpoint.json")).ok()?;
        serde_json::from_slice(&json).ok()
    }

    pub fn withdraw(&self) {
        let _ = fs::remove_file(self.0.join("endpoint.json"));
    }

    pub fn mark(&self, stop: Stop) -> Result<(), String> {
        let text = match stop {
            Stop::Requested => "requested",
            Stop::Failed => "failed",
        };
        fs::write(self.0.join("stop"), text).map_err(|_| "无法保存停止标记".into())
    }

    pub fn stop_reason(&self) -> Option<Stop> {
        match fs::read_to_string(self.0.join("stop")).ok()?.as_str() {
            "failed" => Some(Stop::Failed),
            _ => Some(Stop::Requested),
        }
    }

    pub fn stopping(&self) -> bool {
        self.stop_reason() == Some(Stop::Requested)
    }

    /// 重新启动前清除上一次的停止标记和连接信息。
    pub fn reset(&self) -> Result<(), String> {
        self.withdraw();
        match fs::remove_file(self.0.join("stop")) {
            Err(err) if err.kind() != ErrorKind::NotFound => Err("无法清除停止标记".into()),
            _ => Ok(()),
        }
    }

    pub fn log(&self) -> String {
        self.0.join("service.log").display().to_string()
    }

    /// 日志只保留当前和上一份，不会无限增长。
    pub fn append(&self) -> Result<File, String> {
        let path = self.0.join("service.log");
        if fs::metadata(&path).is_ok_and(|meta| meta.len() > LOG_LIMIT) {
            let _ = fs::rename(&path, self.0.join("service.old.log"));
        }
        private()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|_| "无法写入后台服务日志".into())
    }
}

/// Windows 的用户数据目录默认只允许本人访问，Unix 需要明确设置权限。
fn private() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_follows_the_lock_and_explicit_marks() {
        let dir = std::env::temp_dir().join(format!("ponymail-service-{}", Uuid::new_v4()));
        let home = Home::at(dir.clone()).unwrap();
        assert!(!home.locked().unwrap());
        let held = home.lock().unwrap().unwrap();
        assert!(home.locked().unwrap());
        drop(held);
        assert!(!home.locked().unwrap());

        let token = home.publish(8).unwrap();
        let again = home.publish(9).unwrap();
        assert_ne!(token, again);
        let endpoint = home.endpoint().unwrap();
        assert_eq!((endpoint.port, endpoint.token), (9, again));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let meta = fs::metadata(dir.join("endpoint.json")).unwrap();
            assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        }

        assert!(home.stop_reason().is_none());
        home.mark(Stop::Failed).unwrap();
        assert!(!home.stopping());
        home.mark(Stop::Requested).unwrap();
        assert!(home.stopping());
        home.reset().unwrap();
        assert!(home.stop_reason().is_none() && home.endpoint().is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
