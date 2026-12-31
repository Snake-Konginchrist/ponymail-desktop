//! 组合 IMAP 搜索条件。客户端界面和 MCP 共用同一套转义，用户输入不能变成命令。

#[derive(Clone, Default)]
pub struct Filter {
    /// 匹配主题或发件人。
    pub text: String,
    pub from: String,
    pub body: String,
    /// 日期写作 YYYY-MM-DD。since 包含当天，before 不包含当天。
    pub since: String,
    pub before: String,
    pub unread: bool,
}

impl Filter {
    pub(super) fn criteria(&self) -> Result<String, String> {
        let mut keys = vec!["UNDELETED".to_owned()];
        if self.unread {
            keys.push("UNSEEN".into());
        }
        if let Some(text) = quoted(&self.text)? {
            keys.push(format!("OR FROM {text} SUBJECT {text}"));
        }
        for (key, value) in [("FROM", &self.from), ("BODY", &self.body)] {
            if let Some(text) = quoted(value)? {
                keys.push(format!("{key} {text}"));
            }
        }
        for (key, value) in [("SINCE", &self.since), ("BEFORE", &self.before)] {
            if !value.trim().is_empty() {
                keys.push(format!("{key} {}", date(value.trim())?));
            }
        }
        let keys = keys.join(" ");
        Ok(if keys.is_ascii() {
            keys
        } else {
            format!("CHARSET UTF-8 {keys}")
        })
    }
}

/// UID SEARCH 接受完整的条件表达式，库不会替调用方转义其中的用户输入。
/// 必须先处理反斜杠，保证用户文本始终位于同一个 quoted string 内。
fn quoted(value: &str) -> Result<Option<String>, String> {
    if value.chars().any(char::is_control) {
        return Err("搜索内容不能包含控制字符".into());
    }
    let text = value.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    if escaped.len() > 1800 {
        return Err("搜索内容过长，请缩短关键词".into());
    }
    Ok(Some(format!("\"{escaped}\"")))
}

/// 服务器只认英文月份缩写。逐段解析为数字后重新拼写，不把原文带进命令。
fn date(value: &str) -> Result<String, String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let invalid = || "日期无效，请使用 YYYY-MM-DD".to_owned();
    let parts: Vec<_> = value.split('-').collect();
    let [year, month, day] = parts[..] else {
        return Err(invalid());
    };
    if (year.len(), month.len(), day.len()) != (4, 2, 2) {
        return Err(invalid());
    }
    let number = |s: &str| s.parse::<usize>().map_err(|_| invalid());
    let (year, month, day) = (number(year)?, number(month)?, number(day)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + usize::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return Err(invalid()),
    };
    if !(1..=days).contains(&day) {
        return Err(invalid());
    }
    Ok(format!("{day}-{}-{year:04}", MONTHS[month - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_are_combined_and_escaped() {
        let filter = Filter {
            text: "账单".into(),
            from: r#"a"b\"#.into(),
            body: "code".into(),
            since: "2026-12-31".into(),
            before: "2027-01-02".into(),
            unread: true,
        };
        assert_eq!(
            filter.criteria().unwrap(),
            r#"CHARSET UTF-8 UNDELETED UNSEEN OR FROM "账单" SUBJECT "账单" FROM "a\"b\\" BODY "code" SINCE 31-Dec-2026 BEFORE 2-Jan-2027"#
        );
        assert_eq!(Filter::default().criteria().unwrap(), "UNDELETED");
        assert_eq!(date("2028-02-29").unwrap(), "29-Feb-2028");
        for value in [
            "2027-02-29",
            "2027-13-01",
            "2027-1-1",
            "2027-01-00",
            "+027-01-01x",
            "1-Jan-2027 ALL",
        ] {
            assert!(date(value).is_err(), "{value}");
        }
        for value in ["a\r\nA1 LOGOUT", "\0"] {
            let from = value.into();
            let filter = Filter {
                from,
                ..Filter::default()
            };
            assert!(filter.criteria().is_err());
        }
    }
}
