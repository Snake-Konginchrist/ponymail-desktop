//! 主窗口的导航边界。邮件里的链接只能交给系统浏览器，绝不能在拥有原生权限的窗口内打开。

use tauri::{App, AppHandle, Url, WebviewWindowBuilder, webview::NewWindowResponse};

/// 链接来自不可信邮件。只放行网页和写信地址，避免 file、自定义协议启动本机程序。
fn external(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => url.has_host(),
        "mailto" => true,
        _ => false,
    }
}

/// about 是正文 iframe 的 srcdoc。macOS 使用 tauri 协议，Windows 使用 tauri.localhost。
fn internal(url: &Url, dev: bool) -> bool {
    match url.scheme() {
        "tauri" | "about" => true,
        "http" | "https" => {
            url.host_str() == Some("tauri.localhost")
                || dev && url.host_str() == Some("localhost") && url.port() == Some(1420)
        }
        _ => false,
    }
}

fn open(app: &AppHandle, url: &Url) {
    if external(url) && open::that_detached(url.as_str()).is_err() {
        let _ = crate::notify(app.clone(), "无法打开链接，请检查系统默认浏览器".into());
    }
}

/// 正文 iframe 禁止脚本，因此不在页面里监听点击，而是拦截 target=_blank 产生的请求。
/// macOS 会先把它当作一次导航询问，Windows 只发出新窗口请求，所以两处都要处理。
/// 两处都拒绝原请求，每次点击只会打开一次，应用自身也不会离开主界面或新建窗口。
pub fn create(app: &App) -> tauri::Result<()> {
    for config in &app.config().app.windows {
        let (visit, popup) = (app.handle().clone(), app.handle().clone());
        WebviewWindowBuilder::from_config(app, config)?
            .on_navigation(move |url| {
                let stay = internal(url, tauri::is_dev());
                if !stay {
                    open(&visit, url);
                }
                stay
            })
            .on_new_window(move |url, _| {
                open(&popup, &url);
                NewWindowResponse::Deny
            })
            .build()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_links_never_reach_local_programs_or_the_main_window() {
        let url = |s: &str| Url::parse(s).unwrap();
        for link in [
            "https://example.org/?a=1&b=2",
            "http://example.org",
            "mailto:a@example.org",
        ] {
            assert!(external(&url(link)));
            assert!(!internal(&url(link), true));
        }
        for link in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,x",
            "smb://host/share",
            "tauri://localhost",
        ] {
            assert!(!external(&url(link)));
        }
        assert!(internal(&url("tauri://localhost/index.html"), false));
        assert!(internal(&url("http://tauri.localhost/"), false));
        assert!(internal(&url("about:srcdoc"), false));
        assert!(internal(&url("http://localhost:1420/"), true));
        assert!(!internal(&url("http://localhost:1420/"), false));
        assert!(!internal(
            &url("https://tauri.localhost.example.org/"),
            true
        ));
    }
}
