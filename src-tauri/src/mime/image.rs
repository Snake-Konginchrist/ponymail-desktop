//! 只预览尺寸受限的位图。原始文件交给 imagesize 识别容器，避免自己实现四种图片格式。
use base64::{Engine, engine::general_purpose::STANDARD};
use imagesize::{ImageType, blob_size, image_type};
use mail_parser::{MessagePart, MimeHeaders};

pub(super) fn data_url(part: &MessagePart<'_>) -> Result<String, String> {
    let data = part.contents();
    if data.len() > 10 * 1024 * 1024 {
        return Err("图片超过 10 MiB，请下载后查看".into());
    }
    // 类型必须同时匹配邮件声明与实际内容。只在此处构造固定 MIME 的 data URL。
    let mime = match image_type(data) {
        Ok(ImageType::Png) if part.is_content_type("image", "png") => "image/png",
        Ok(ImageType::Gif) if part.is_content_type("image", "gif") => "image/gif",
        Ok(ImageType::Webp) if part.is_content_type("image", "webp") => "image/webp",
        Ok(ImageType::Jpeg)
            if (part.is_content_type("image", "jpeg") || part.is_content_type("image", "jpg"))
                && data.windows(2).any(|w| w == [0xff, 0xda])
                && data.ends_with(&[0xff, 0xd9]) =>
        {
            "image/jpeg"
        }
        _ => return Err("预览仅支持格式与声明一致的 PNG、JPEG、WebP 和 GIF 图片".into()),
    };
    let size = blob_size(data).map_err(|_| "无法读取图片尺寸")?;
    if size.width.max(size.height) > 16384
        || !(1..=24_000_000).contains(&(size.width * size.height))
    {
        return Err("图片尺寸超出预览范围，请下载后查看".into());
    }
    let mut url = format!("data:{mime};base64,");
    STANDARD.encode_string(data, &mut url);
    Ok(url)
}
