#[derive(Clone, Debug, PartialEq)]
pub enum HtmlBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Link { text: String, href: String },
    Code(String),
    Separator,
}

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = decode_entities(&out);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_block_tag(input: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut res = input.to_string();
    loop {
        let low = res.to_ascii_lowercase();
        let Some(start) = low.find(&open) else { break };
        if let Some(rel_end) = low[start..].find(&close) {
            let end = start + rel_end + close.len();
            res.replace_range(start..end, " ");
        } else {
            res.truncate(start);
            break;
        }
    }
    res
}

fn extract_attr(tag_src: &str, attr: &str) -> Option<String> {
    let low = tag_src.to_ascii_lowercase();
    let needle = format!("{attr}=");
    let pos = low.find(&needle)? + needle.len();
    let rest = tag_src[pos..].trim_start();
    if let Some(q) = rest.chars().next().filter(|&c| c == '"' || c == '\'') {
        let inner = &rest[1..];
        let end = inner.find(q)?;
        return Some(inner[..end].to_string());
    }
    let end = rest.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

pub fn extract_title(html: &str) -> String {
    let low = html.to_ascii_lowercase();
    if let (Some(s), Some(e)) = (low.find("<title"), low.find("</title>")) {
        if let Some(gt) = html[s..e].find('>') {
            return strip_tags(&html[s + gt + 1..e]);
        }
    }
    String::new()
}

pub fn parse_html_blocks(html: &str) -> Vec<HtmlBlock> {
    let cleaned = strip_block_tag(&strip_block_tag(&strip_block_tag(html, "script"), "style"), "title");
    let mut blocks = Vec::new();
    let bytes = cleaned.as_bytes();
    let mut i = 0usize;
    let mut text_buf = String::new();

    let flush_text = |buf: &mut String, out: &mut Vec<HtmlBlock>| {
        let t = decode_entities(buf).split_whitespace().collect::<Vec<_>>().join(" ");
        buf.clear();
        if !t.is_empty() {
            out.push(HtmlBlock::Paragraph(t));
        }
    };

    while i < bytes.len() {
        if bytes[i] == b'<' {
            let Some(rel_end) = cleaned[i..].find('>') else { break };
            let tag_raw = &cleaned[i + 1..i + rel_end];
            let tag_trim = tag_raw.trim();
            let tag_name = tag_trim
                .split(|c: char| c.is_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();

            match tag_name.as_str() {
                "h1" | "h2" | "h3" | "h4" => {
                    flush_text(&mut text_buf, &mut blocks);
                    let close = format!("</{tag_name}>");
                    let low_rest = cleaned[i + rel_end + 1..].to_ascii_lowercase();
                    if let Some(c_pos) = low_rest.find(&close) {
                        let inner = &cleaned[i + rel_end + 1..i + rel_end + 1 + c_pos];
                        let txt = strip_tags(inner);
                        if !txt.is_empty() {
                            let lvl = tag_name.as_bytes()[1].saturating_sub(b'0');
                            blocks.push(HtmlBlock::Heading { level: lvl, text: txt });
                        }
                        i = i + rel_end + 1 + c_pos + close.len();
                        continue;
                    }
                }
                "a" => {
                    flush_text(&mut text_buf, &mut blocks);
                    let href = extract_attr(tag_trim, "href").unwrap_or_default();
                    let low_rest = cleaned[i + rel_end + 1..].to_ascii_lowercase();
                    if let Some(c_pos) = low_rest.find("</a>") {
                        let inner = &cleaned[i + rel_end + 1..i + rel_end + 1 + c_pos];
                        let txt = strip_tags(inner);
                        if !txt.is_empty() && !href.is_empty() {
                            blocks.push(HtmlBlock::Link { text: txt, href });
                        }
                        i = i + rel_end + 1 + c_pos + 4;
                        continue;
                    }
                }
                "pre" => {
                    flush_text(&mut text_buf, &mut blocks);
                    let low_rest = cleaned[i + rel_end + 1..].to_ascii_lowercase();
                    if let Some(c_pos) = low_rest.find("</pre>") {
                        let inner = &cleaned[i + rel_end + 1..i + rel_end + 1 + c_pos];
                        let txt = decode_entities(inner).trim().to_string();
                        if !txt.is_empty() {
                            blocks.push(HtmlBlock::Code(txt));
                        }
                        i = i + rel_end + 1 + c_pos + 6;
                        continue;
                    }
                }
                "hr" => {
                    flush_text(&mut text_buf, &mut blocks);
                    blocks.push(HtmlBlock::Separator);
                }
                "p" | "div" | "li" | "tr" | "br" | "section" | "article" | "header" | "footer" => {
                    flush_text(&mut text_buf, &mut blocks);
                }
                _ => {}
            }
            i += rel_end + 1;
        } else {
            let next_tag = cleaned[i..].find('<').map(|p| i + p).unwrap_or(cleaned.len());
            text_buf.push_str(&cleaned[i..next_tag]);
            i = next_tag;
        }
    }
    flush_text(&mut text_buf, &mut blocks);
    blocks
}
