pub mod html_render;

use std::sync::mpsc::{self, Receiver};
use std::time::Duration;
pub use html_render::{extract_title, parse_html_blocks, HtmlBlock};

struct FetchResult {
    url: String,
    status: Option<u16>,
    content_type: String,
    headers: Vec<(String, String)>,
    body: String,
    error: Option<String>,
}

pub struct BrowserState {
    pub url_input: String,
    pub current_url: String,
    pub history: Vec<String>,
    pub history_idx: usize,
    pub status_code: Option<u16>,
    pub content_type: String,
    pub headers: Vec<(String, String)>,
    pub page_title: String,
    pub raw_body: String,
    pub blocks: Vec<HtmlBlock>,
    pub view_mode: u8,
    pub detached: bool,
    pub loading: bool,
    pub error: Option<String>,
    rx: Option<Receiver<FetchResult>>,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self {
            url_input: "http://127.0.0.1:8080/".to_string(),
            current_url: String::new(),
            history: Vec::new(),
            history_idx: 0,
            status_code: None,
            content_type: String::new(),
            headers: Vec::new(),
            page_title: String::new(),
            raw_body: String::new(),
            blocks: Vec::new(),
            view_mode: 0,
            detached: false,
            loading: false,
            error: None,
            rx: None,
        }
    }
}

pub fn normalize_url(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "http://127.0.0.1:8080/".to_string();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") || trimmed.starts_with("file://") {
        return trimmed.to_string();
    }
    if trimmed.starts_with(':') {
        return format!("http://127.0.0.1{trimmed}");
    }
    format!("http://{trimmed}")
}

pub fn resolve_link(base_url: &str, href: &str) -> String {
    let h = href.trim();
    if h.starts_with("http://") || h.starts_with("https://") || h.starts_with("file://") {
        return h.to_string();
    }
    if let Some(scheme_end) = base_url.find("://") {
        let after_scheme = &base_url[scheme_end + 3..];
        let origin_len = after_scheme.find('/').unwrap_or(after_scheme.len());
        let origin = &base_url[..scheme_end + 3 + origin_len];
        if h.starts_with('/') {
            return format!("{origin}{h}");
        }
        let dir = base_url.rsplit_once('/').map(|(d, _)| d).unwrap_or(origin);
        return format!("{dir}/{h}");
    }
    h.to_string()
}

impl BrowserState {
    pub fn navigate(&mut self, raw_url: &str) {
        let url = normalize_url(raw_url);
        if self.history.get(self.history_idx).map(String::as_str) != Some(url.as_str()) {
            if !self.history.is_empty() && self.history_idx + 1 < self.history.len() {
                self.history.truncate(self.history_idx + 1);
            }
            self.history.push(url.clone());
            self.history_idx = self.history.len().saturating_sub(1);
        }
        self.start_fetch(url);
    }

    pub fn can_back(&self) -> bool {
        self.history_idx > 0
    }

    pub fn can_forward(&self) -> bool {
        self.history_idx + 1 < self.history.len()
    }

    pub fn go_back(&mut self) {
        if self.can_back() {
            self.history_idx -= 1;
            let url = self.history[self.history_idx].clone();
            self.start_fetch(url);
        }
    }

    pub fn go_forward(&mut self) {
        if self.can_forward() {
            self.history_idx += 1;
            let url = self.history[self.history_idx].clone();
            self.start_fetch(url);
        }
    }

    pub fn reload(&mut self) {
        let target = if !self.current_url.is_empty() {
            self.current_url.clone()
        } else {
            normalize_url(&self.url_input)
        };
        self.start_fetch(target);
    }

    pub fn load_local_html(&mut self, label: &str, html: &str) {
        self.url_input = label.to_string();
        self.current_url = label.to_string();
        self.status_code = Some(200);
        self.content_type = "text/html (local)".to_string();
        self.headers = vec![("Source".into(), label.to_string())];
        self.page_title = extract_title(html);
        self.raw_body = html.to_string();
        self.blocks = parse_html_blocks(html);
        self.loading = false;
        self.error = None;
        self.rx = None;
    }

    fn start_fetch(&mut self, url: String) {
        self.url_input = url.clone();
        self.current_url = url.clone();
        self.error = None;

        if let Some(path_str) = url.strip_prefix("file://") {
            match std::fs::read_to_string(path_str) {
                Ok(content) => self.load_local_html(&url, &content),
                Err(e) => {
                    self.loading = false;
                    self.error = Some(format!("File error: {e}"));
                }
            }
            return;
        }

        self.loading = true;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let agent = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(4))
                .timeout_read(Duration::from_secs(8))
                .build();
            let res = match agent.get(&url).call() {
                Ok(resp) | Err(ureq::Error::Status(_, resp)) => {
                    let status = Some(resp.status());
                    let content_type = resp.content_type().to_string();
                    let headers: Vec<(String, String)> = resp
                        .headers_names()
                        .into_iter()
                        .filter_map(|k| resp.header(&k).map(|v| (k, v.to_string())))
                        .collect();
                    let body = resp.into_string().unwrap_or_default();
                    FetchResult { url, status, content_type, headers, body, error: None }
                }
                Err(ureq::Error::Transport(t)) => FetchResult {
                    url,
                    status: None,
                    content_type: String::new(),
                    headers: Vec::new(),
                    body: String::new(),
                    error: Some(t.to_string()),
                },
            };
            let _ = tx.send(res);
        });
    }

    pub fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };
        if let Ok(res) = rx.try_recv() {
            self.loading = false;
            self.current_url = res.url;
            self.status_code = res.status;
            self.content_type = res.content_type;
            self.headers = res.headers;
            self.error = res.error;
            self.page_title = extract_title(&res.body);
            if self.content_type.contains("html") || res.body.trim_start().starts_with('<') {
                self.blocks = parse_html_blocks(&res.body);
            } else if !res.body.is_empty() {
                self.blocks = vec![HtmlBlock::Code(res.body.clone())];
            } else {
                self.blocks.clear();
            }
            self.raw_body = res.body;
            self.rx = None;
        }
    }
}


pub fn open_browser_app_window(url: &str) -> std::io::Result<std::process::Child> {
    use std::process::{Command, Stdio};
    let app_arg = format!("--app={url}");
    #[cfg(target_os = "windows")]
    let candidates: &[&str] = &["msedge", "chrome"];
    #[cfg(target_os = "macos")]
    let candidates: &[&str] = &[];
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let candidates: &[&str] = &[
        "microsoft-edge",
        "microsoft-edge-stable",
        "google-chrome",
        "chromium",
        "chromium-browser",
        "brave-browser",
    ];

    for bin in candidates {
        if let Ok(child) = Command::new(bin)
            .arg(&app_arg)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            return Ok(child);
        }
    }
    crate::platform::open_external(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_resolves_urls() {
        assert_eq!(normalize_url("localhost:3000"), "http://localhost:3000");
        assert_eq!(normalize_url(":8080"), "http://127.0.0.1:8080");
        assert_eq!(normalize_url("https://example.com"), "https://example.com");
        assert_eq!(resolve_link("http://127.0.0.1:8080/app/index.html", "/api"), "http://127.0.0.1:8080/api");
        assert_eq!(resolve_link("http://127.0.0.1:8080/app/index.html", "about.html"), "http://127.0.0.1:8080/app/about.html");
    }

    #[test]
    fn parses_html_blocks_and_strips_scripts() {
        let html = "<html><head><title>Demo</title><script>evil()</script><style>body{}</style></head><body><h1>Hello</h1><p>World &amp; Friends</p><a href=\"/next\">Next Page</a><hr/><pre>fn main() {}</pre></body></html>";
        assert_eq!(extract_title(html), "Demo");
        let blocks = parse_html_blocks(html);
        assert!(blocks.contains(&HtmlBlock::Heading { level: 1, text: "Hello".into() }));
        assert!(blocks.contains(&HtmlBlock::Paragraph("World & Friends".into())));
        assert!(blocks.contains(&HtmlBlock::Link { text: "Next Page".into(), href: "/next".into() }));
        assert!(blocks.contains(&HtmlBlock::Separator));
        assert!(blocks.contains(&HtmlBlock::Code("fn main() {}".into())));
    }

    #[test]
    fn local_html_load_populates_state() {
        let mut b = BrowserState::default();
        b.load_local_html("preview://designer", "<title>Test</title><h2>Card</h2><p>Body</p>");
        assert_eq!(b.status_code, Some(200));
        assert_eq!(b.page_title, "Test");
        assert_eq!(b.blocks.len(), 2);
    }
}
