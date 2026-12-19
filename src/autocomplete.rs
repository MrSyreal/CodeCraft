use std::collections::BTreeSet;

/// Liefert bis zu 8 passende Autovervollständigungs-Vorschläge für das zuletzt getippte Wort.
pub fn suggest(content: &str, filename: &str) -> (String, Vec<String>) {
    let prefix: String = content
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '<' || *c == '/' || *c == '-')
        .collect::<String>()
        .chars()
        .rev()
        .collect();

    if prefix.is_empty() {
        return (String::new(), Vec::new());
    }

    let ext = filename.rsplit('.').next().unwrap_or("").to_lowercase();
    let keywords: &[&str] = match ext.as_str() {
        "html" | "htm" => &[
            "<!DOCTYPE html>", "<html>", "</html>", "<head>", "</head>", "<meta charset=\"utf-8\">",
            "<title>", "</title>", "<body>", "</body>", "<div>", "</div>", "<h1>", "</h1>",
            "<h2>", "</h2>", "<p>", "</p>", "<a href=\"\">", "<img src=\"\" alt=\"\">",
            "<script>", "</script>", "<style>", "</style>", "<ul>", "<li>", "<button>",
        ],
        "rs" => &[
            "fn", "let", "mut", "pub", "struct", "enum", "impl", "match", "if", "else",
            "for", "while", "loop", "return", "use", "mod", "crate", "self", "Self",
            "String", "Vec", "Option", "Result", "Some", "None", "Ok", "Err", "println!",
        ],
        "py" => &[
            "def", "class", "import", "from", "return", "if", "elif", "else", "for", "while",
            "try", "except", "with", "as", "True", "False", "None", "print(", "len(", "range(",
        ],
        "js" | "ts" => &[
            "const", "let", "var", "function", "return", "if", "else", "for", "while",
            "import", "export", "async", "await", "console.log(", "document.querySelector(",
        ],
        _ => &["function", "return", "import", "class", "if", "else", "for", "while"],
    };

    let mut pool = BTreeSet::new();
    for kw in keywords {
        pool.insert((*kw).to_string());
    }
    for word in content.split(|c: char| !c.is_alphanumeric() && c != '_') {
        if word.len() >= 2 {
            pool.insert(word.to_string());
        }
    }

    let p_low = prefix.to_lowercase();
    let matches = pool
        .into_iter()
        .filter(|w| w.to_lowercase().starts_with(&p_low) && *w != prefix)
        .take(8)
        .collect();

    (prefix, matches)
}
