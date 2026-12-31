//! 附件名来自不可信的邮件头，只能作为对话框的建议值，不能直接当作写入路径。

use mail_parser::{
    Encoding, MessagePart,
    decoders::{base64::base64_decode, quoted_printable::quoted_printable_decode},
};
use std::{
    borrow::Cow,
    fs::OpenOptions,
    io::{ErrorKind, Write},
    path::PathBuf,
};

/// 同时处理 Windows 和 Unix 路径，即使当前平台只识别其中一种分隔符。
/// 移除双向文本控制符，避免伪装扩展名；首尾的点和空白也不能成为隐藏文件名。
pub(super) fn name(raw: Option<&str>, index: usize) -> String {
    let leaf = raw
        .unwrap_or_default()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    let clean: String = leaf
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
        .map(|c| if "<>:\"|?*".contains(c) { '_' } else { c })
        .collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if clean.is_empty() {
        return format!("附件-{}.bin", index.saturating_add(1));
    }
    // 按 UTF-8 字节预留扩展名和安全后缀空间，不能截断多字节字符。
    let (stem, suffix) = clean
        .rfind('.')
        .filter(|&pos| clean.len() - pos <= 24)
        .map_or((clean, ""), |pos| clean.split_at(pos));
    let end = stem
        .char_indices()
        .find(|(pos, _)| *pos > 160)
        .map_or(stem.len(), |(pos, _)| pos);
    let mut name = format!("{}{suffix}", &stem[..end]);
    if reserved(&name) {
        name.insert(0, '_');
    }
    name
}

fn reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(prefix)
            .is_some_and(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n))
    })
}

/// 展示时保留用户能辨认的文件名。下载时不默认提供脚本、快捷方式、
/// 可执行程序或未知类型的活跃扩展名；用户仍可在原生对话框中自行改名。
pub(super) fn suggestion(name: &str) -> String {
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    match ext.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic" | "bmp" | "tiff" | "txt" | "csv"
        | "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "zip"
        | "rar" | "7z" | "tar" | "gz" | "bin" | "mp3" | "wav" | "mp4" | "mov" | "m4a" | "eml"
        | "ics" => name.into(),
        _ => format!("{name}.bin"),
    }
}

/// 二进制附件已经解码；文本附件的 contents() 却经过字符集转换。对文本
/// 从原文偏移量重新解除传输编码，保留原始字节、BOM 和换行，避免损坏文件。
fn contents<'a>(bytes: &'a [u8], part: &'a MessagePart<'_>) -> Result<Cow<'a, [u8]>, String> {
    if !part.is_text() {
        return Ok(Cow::Borrowed(part.contents()));
    }
    let raw = bytes
        .get(part.raw_body_offset() as usize..part.raw_end_offset() as usize)
        .ok_or("附件数据范围不正确")?;
    match part.encoding {
        Encoding::None => return Ok(Cow::Borrowed(raw)),
        Encoding::Base64 => base64_decode(raw),
        Encoding::QuotedPrintable => quoted_printable_decode(raw),
    }
    .map(Cow::Owned)
    .ok_or_else(|| "附件传输编码无效".into())
}

/// 仅信任用户在原生对话框中选择的路径。取消无副作用；原子创建新文件，
/// 不截断同名文件、不跟随末级符号链接，也不启动任何查看器或外部程序。
pub(super) fn save(
    path: Option<PathBuf>,
    bytes: &[u8],
    part: &MessagePart<'_>,
) -> Result<String, String> {
    let Some(path) = path else {
        return Ok(String::new());
    };
    let data = contents(bytes, part)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|err| match err.kind() {
        ErrorKind::AlreadyExists => "目标已存在，请另选文件名",
        _ => "无法创建附件文件，请检查保存位置及权限",
    })?;
    file.write_all(&data)
        .and_then(|_| file.sync_all())
        .map_err(|_| "附件写入未完成，请检查磁盘空间，文件可能不完整")?;
    Ok(format!("附件已保存至 {}", path.display()))
}
