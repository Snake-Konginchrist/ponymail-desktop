use super::{Error, smtp_error};

#[derive(Debug)]
pub enum Failure {
    Local(String),
    Temporary(String),
    Rejected(String),
    Uncertain,
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Local(message)
    }
}

impl Failure {
    pub(super) fn transport(error: Error) -> Self {
        Self::classify(error.status().map(u16::from), smtp_error(error))
    }

    // 进入传输后，只信任明确的拒收码。超时或掉线可能发生在服务器接受 DATA 之后。
    fn classify(code: Option<u16>, message: String) -> Self {
        match code {
            Some(400..=499) => Self::Temporary(message),
            Some(500..=599) => Self::Rejected(message),
            _ => Self::Uncertain,
        }
    }

    pub fn message(self) -> String {
        match self {
            Self::Local(s) | Self::Temporary(s) | Self::Rejected(s) => s,
            Self::Uncertain => "SMTP 发送结果未知，请先向收件人核实，避免重复发送".into(),
        }
    }
}

#[cfg(test)]
#[test]
fn only_explicit_temporary_rejections_can_retry() {
    let classify = |code| Failure::classify(code, String::new());
    assert!(matches!(classify(Some(451)), Failure::Temporary(_)));
    assert!(matches!(classify(Some(535)), Failure::Rejected(_)));
    assert!(matches!(classify(None), Failure::Uncertain));
}
