use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use eframe::egui::{self, Color32, Margin, Stroke};
use serde::Deserialize;

const BG_POPUP: Color32 = Color32::from_rgb(37, 37, 38);
const BG_SELECT: Color32 = Color32::from_rgb(4, 57, 94);
const BG_HOVER: Color32 = Color32::from_rgb(45, 45, 48);
const BORDER_POPUP: Color32 = Color32::from_rgb(69, 69, 69);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(212, 212, 212);
const TEXT_MUTED: Color32 = Color32::from_rgb(145, 145, 145);

/// Vollständige VS-Code-ähnliche Sprachliste: (Anzeigename, Haupt-Dateiendung)
pub const ALL_LANGUAGES: &[(&str, &str)] = &[
    ("Automatisch erkennen", "auto"),
    // System & Native
    ("Rust", "rs"),
    ("C", "c"),
    ("C++", "cpp"),
    ("Zig", "zig"),
    ("Nim", "nim"),
    ("Odin", "odin"),
    ("V", "v"),
    ("Crystal", "cr"),
    ("Objective-C", "m"),
    ("Objective-C++", "mm"),
    ("Assembly (x86/ARM)", "asm"),
    ("WebAssembly (WAT)", "wat"),
    // Python, Data & Science
    ("Python", "py"),
    ("Julia", "jl"),
    ("R", "r"),
    ("MATLAB", "matlab"),
    ("Fortran", "f90"),
    ("COBOL", "cob"),
    // Web & Frontend
    ("JavaScript", "js"),
    ("JavaScript React (JSX)", "jsx"),
    ("TypeScript", "ts"),
    ("TypeScript React (TSX)", "tsx"),
    ("HTML", "html"),
    ("CSS", "css"),
    ("SCSS", "scss"),
    ("Sass", "sass"),
    ("Less", "less"),
    ("Vue", "vue"),
    ("Svelte", "svelte"),
    ("Astro", "astro"),
    ("Prisma", "prisma"),
    ("GraphQL", "graphql"),
    // JVM, .NET & Mobile
    ("Java", "java"),
    ("Kotlin", "kt"),
    ("Scala", "scala"),
    ("Groovy", "groovy"),
    ("C#", "cs"),
    ("F#", "fs"),
    ("Visual Basic", "vb"),
    ("Swift", "swift"),
    ("Dart", "dart"),
    // Backend & Scripting
    ("Go", "go"),
    ("PHP", "php"),
    ("Ruby", "rb"),
    ("Perl", "pl"),
    ("Lua", "lua"),
    ("GDScript (Godot)", "gd"),
    ("Tcl", "tcl"),
    ("AWK", "awk"),
    ("Vimscript", "vim"),
    // Funktional
    ("Haskell", "hs"),
    ("Elixir", "ex"),
    ("Erlang", "erl"),
    ("Clojure", "clj"),
    ("OCaml", "ml"),
    ("Elm", "elm"),
    ("Lisp / Scheme", "scm"),
    // Shell & Terminal
    ("Shell Script (Bash)", "sh"),
    ("Zsh", "zsh"),
    ("Fish", "fish"),
    ("PowerShell", "ps1"),
    ("Batch", "bat"),
    // Datenbanken
    ("SQL", "sql"),
    ("PL/SQL", "pls"),
    // Hardware, Shader & Blockchain
    ("Solidity", "sol"),
    ("Verilog", "sv"),
    ("VHDL", "vhd"),
    ("GLSL (Shader)", "glsl"),
    ("WGSL (WebGPU)", "wgsl"),
    ("HLSL", "hlsl"),
    // Datenformate, DevOps & Config
    ("JSON", "json"),
    ("JSON mit Kommentaren", "jsonc"),
    ("YAML", "yaml"),
    ("TOML", "toml"),
    ("XML", "xml"),
    ("INI / Config", "ini"),
    ("Dotenv (.env)", "env"),
    ("Terraform (HCL)", "tf"),
    ("Nix", "nix"),
    ("Dockerfile", "dockerfile"),
    ("Makefile", "makefile"),
    ("CMake", "cmake"),
    ("Protobuf", "proto"),
    ("Nginx Config", "conf"),
    ("Gitignore", "gitignore"),
    // Dokumentation & Text
    ("Markdown", "md"),
    ("LaTeX", "tex"),
    ("reStructuredText", "rst"),
    ("AsciiDoc", "adoc"),
    ("Diff / Patch", "diff"),
    ("Plain Text", "txt"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionKind {
    Keyword,
    Function,
    Type,
    Snippet,
    Variable,
}

impl CompletionKind {
    pub fn badge(self) -> (&'static str, Color32) {
        match self {
            CompletionKind::Keyword => ("kw", Color32::from_rgb(197, 134, 192)),
            CompletionKind::Function => ("fn", Color32::from_rgb(220, 220, 170)),
            CompletionKind::Type => ("ty", Color32::from_rgb(78, 201, 176)),
            CompletionKind::Snippet => ("sn", Color32::from_rgb(86, 156, 214)),
            CompletionKind::Variable => ("id", Color32::from_rgb(156, 220, 254)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CompletionItem {
    pub label: String,
    pub insert_text: String,
    pub detail: String,
    pub kind: CompletionKind,
}

#[derive(Deserialize, Default)]
struct LangLibFile {
    #[serde(default)]
    extends: Vec<String>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(default)]
    types: Vec<String>,
    #[serde(default)]
    builtins: Vec<LibEntry>,
    #[serde(default)]
    snippets: Vec<LibEntry>,
}

#[derive(Deserialize)]
struct LibEntry {
    label: String,
    insert: String,
    detail: String,
}

pub fn language_slug(lang: &str) -> &'static str {
    match lang {
        "Rust" => "rust",
        "C" => "c",
        "C++" => "cpp",
        "Zig" => "zig",
        "Nim" => "nim",
        "Odin" => "odin",
        "V" => "v",
        "Crystal" => "crystal",
        "Objective-C" => "objc",
        "Objective-C++" => "objcpp",
        "Assembly (x86/ARM)" => "asm",
        "WebAssembly (WAT)" => "wat",
        "Python" => "python",
        "Julia" => "julia",
        "R" => "r",
        "MATLAB" => "matlab",
        "Fortran" => "fortran",
        "COBOL" => "cobol",
        "JavaScript" => "javascript",
        "JavaScript React (JSX)" => "jsx",
        "TypeScript" => "typescript",
        "TypeScript React (TSX)" => "tsx",
        "HTML" => "html",
        "CSS" => "css",
        "SCSS" => "scss",
        "Sass" => "sass",
        "Less" => "less",
        "Vue" => "vue",
        "Svelte" => "svelte",
        "Astro" => "astro",
        "Prisma" => "prisma",
        "GraphQL" => "graphql",
        "Java" => "java",
        "Kotlin" => "kotlin",
        "Scala" => "scala",
        "Groovy" => "groovy",
        "C#" => "csharp",
        "F#" => "fsharp",
        "Visual Basic" => "vb",
        "Swift" => "swift",
        "Dart" => "dart",
        "Go" => "go",
        "PHP" => "php",
        "Ruby" => "ruby",
        "Perl" => "perl",
        "Lua" => "lua",
        "GDScript (Godot)" => "gdscript",
        "Tcl" => "tcl",
        "AWK" => "awk",
        "Vimscript" => "vim",
        "Haskell" => "haskell",
        "Elixir" => "elixir",
        "Erlang" => "erlang",
        "Clojure" => "clojure",
        "OCaml" => "ocaml",
        "Elm" => "elm",
        "Lisp / Scheme" => "lisp",
        "Shell Script (Bash)" => "bash",
        "Zsh" => "zsh",
        "Fish" => "fish",
        "PowerShell" => "powershell",
        "Batch" => "batch",
        "SQL" => "sql",
        "PL/SQL" => "plsql",
        "Solidity" => "solidity",
        "Verilog" => "verilog",
        "VHDL" => "vhdl",
        "GLSL (Shader)" => "glsl",
        "WGSL (WebGPU)" => "wgsl",
        "HLSL" => "hlsl",
        "JSON" => "json",
        "JSON mit Kommentaren" => "jsonc",
        "YAML" => "yaml",
        "TOML" => "toml",
        "XML" => "xml",
        "INI / Config" => "ini",
        "Dotenv (.env)" => "dotenv",
        "Terraform (HCL)" => "terraform",
        "Nix" => "nix",
        "Dockerfile" => "dockerfile",
        "Makefile" => "makefile",
        "CMake" => "cmake",
        "Protobuf" => "protobuf",
        "Nginx Config" => "nginx",
        "Gitignore" => "gitignore",
        "Markdown" => "markdown",
        "LaTeX" => "latex",
        "reStructuredText" => "rst",
        "AsciiDoc" => "asciidoc",
        "Diff / Patch" => "diff",
        _ => "plaintext",
    }
}

fn embedded_json(slug: &str) -> Option<&'static str> {
    Some(match slug {
        "rust" => include_str!("../assets/completions/rust.json"),
        "c" => include_str!("../assets/completions/c.json"),
        "cpp" => include_str!("../assets/completions/cpp.json"),
        "zig" => include_str!("../assets/completions/zig.json"),
        "nim" => include_str!("../assets/completions/nim.json"),
        "odin" => include_str!("../assets/completions/odin.json"),
        "v" => include_str!("../assets/completions/v.json"),
        "crystal" => include_str!("../assets/completions/crystal.json"),
        "objc" => include_str!("../assets/completions/objc.json"),
        "objcpp" => include_str!("../assets/completions/objcpp.json"),
        "asm" => include_str!("../assets/completions/asm.json"),
        "wat" => include_str!("../assets/completions/wat.json"),
        "python" => include_str!("../assets/completions/python.json"),
        "julia" => include_str!("../assets/completions/julia.json"),
        "r" => include_str!("../assets/completions/r.json"),
        "matlab" => include_str!("../assets/completions/matlab.json"),
        "fortran" => include_str!("../assets/completions/fortran.json"),
        "cobol" => include_str!("../assets/completions/cobol.json"),
        "javascript" => include_str!("../assets/completions/javascript.json"),
        "jsx" => include_str!("../assets/completions/jsx.json"),
        "typescript" => include_str!("../assets/completions/typescript.json"),
        "tsx" => include_str!("../assets/completions/tsx.json"),
        "html" => include_str!("../assets/completions/html.json"),
        "css" => include_str!("../assets/completions/css.json"),
        "scss" => include_str!("../assets/completions/scss.json"),
        "sass" => include_str!("../assets/completions/sass.json"),
        "less" => include_str!("../assets/completions/less.json"),
        "vue" => include_str!("../assets/completions/vue.json"),
        "svelte" => include_str!("../assets/completions/svelte.json"),
        "astro" => include_str!("../assets/completions/astro.json"),
        "prisma" => include_str!("../assets/completions/prisma.json"),
        "graphql" => include_str!("../assets/completions/graphql.json"),
        "java" => include_str!("../assets/completions/java.json"),
        "kotlin" => include_str!("../assets/completions/kotlin.json"),
        "scala" => include_str!("../assets/completions/scala.json"),
        "groovy" => include_str!("../assets/completions/groovy.json"),
        "csharp" => include_str!("../assets/completions/csharp.json"),
        "fsharp" => include_str!("../assets/completions/fsharp.json"),
        "vb" => include_str!("../assets/completions/vb.json"),
        "swift" => include_str!("../assets/completions/swift.json"),
        "dart" => include_str!("../assets/completions/dart.json"),
        "go" => include_str!("../assets/completions/go.json"),
        "php" => include_str!("../assets/completions/php.json"),
        "ruby" => include_str!("../assets/completions/ruby.json"),
        "perl" => include_str!("../assets/completions/perl.json"),
        "lua" => include_str!("../assets/completions/lua.json"),
        "gdscript" => include_str!("../assets/completions/gdscript.json"),
        "tcl" => include_str!("../assets/completions/tcl.json"),
        "awk" => include_str!("../assets/completions/awk.json"),
        "vim" => include_str!("../assets/completions/vim.json"),
        "haskell" => include_str!("../assets/completions/haskell.json"),
        "elixir" => include_str!("../assets/completions/elixir.json"),
        "erlang" => include_str!("../assets/completions/erlang.json"),
        "clojure" => include_str!("../assets/completions/clojure.json"),
        "ocaml" => include_str!("../assets/completions/ocaml.json"),
        "elm" => include_str!("../assets/completions/elm.json"),
        "lisp" => include_str!("../assets/completions/lisp.json"),
        "bash" => include_str!("../assets/completions/bash.json"),
        "zsh" => include_str!("../assets/completions/zsh.json"),
        "fish" => include_str!("../assets/completions/fish.json"),
        "powershell" => include_str!("../assets/completions/powershell.json"),
        "batch" => include_str!("../assets/completions/batch.json"),
        "sql" => include_str!("../assets/completions/sql.json"),
        "plsql" => include_str!("../assets/completions/plsql.json"),
        "solidity" => include_str!("../assets/completions/solidity.json"),
        "verilog" => include_str!("../assets/completions/verilog.json"),
        "vhdl" => include_str!("../assets/completions/vhdl.json"),
        "glsl" => include_str!("../assets/completions/glsl.json"),
        "wgsl" => include_str!("../assets/completions/wgsl.json"),
        "hlsl" => include_str!("../assets/completions/hlsl.json"),
        "json" => include_str!("../assets/completions/json.json"),
        "jsonc" => include_str!("../assets/completions/jsonc.json"),
        "yaml" => include_str!("../assets/completions/yaml.json"),
        "toml" => include_str!("../assets/completions/toml.json"),
        "xml" => include_str!("../assets/completions/xml.json"),
        "ini" => include_str!("../assets/completions/ini.json"),
        "dotenv" => include_str!("../assets/completions/dotenv.json"),
        "terraform" => include_str!("../assets/completions/terraform.json"),
        "nix" => include_str!("../assets/completions/nix.json"),
        "dockerfile" => include_str!("../assets/completions/dockerfile.json"),
        "makefile" => include_str!("../assets/completions/makefile.json"),
        "cmake" => include_str!("../assets/completions/cmake.json"),
        "protobuf" => include_str!("../assets/completions/protobuf.json"),
        "nginx" => include_str!("../assets/completions/nginx.json"),
        "gitignore" => include_str!("../assets/completions/gitignore.json"),
        "markdown" => include_str!("../assets/completions/markdown.json"),
        "latex" => include_str!("../assets/completions/latex.json"),
        "rst" => include_str!("../assets/completions/rst.json"),
        "asciidoc" => include_str!("../assets/completions/asciidoc.json"),
        "diff" => include_str!("../assets/completions/diff.json"),
        "plaintext" => include_str!("../assets/completions/plaintext.json"),
        _ => return None,
    })
}

fn user_override_path(slug: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("codecraft")
            .join("completions")
            .join(format!("{}.json", slug)),
    )
}

fn push_lib_items(lib: LangLibFile, out: &mut Vec<CompletionItem>, seen: &mut HashSet<String>) {
    for w in lib.keywords {
        if seen.insert(w.clone()) {
            out.push(CompletionItem {
                label: w.clone(),
                insert_text: w,
                detail: "Keyword".to_string(),
                kind: CompletionKind::Keyword,
            });
        }
    }
    for t in lib.types {
        if seen.insert(t.clone()) {
            out.push(CompletionItem {
                label: t.clone(),
                insert_text: t,
                detail: "Type".to_string(),
                kind: CompletionKind::Type,
            });
        }
    }
    for b in lib.builtins {
        if seen.insert(b.label.clone()) {
            out.push(CompletionItem {
                label: b.label,
                insert_text: b.insert,
                detail: b.detail,
                kind: CompletionKind::Function,
            });
        }
    }
    for s in lib.snippets {
        if seen.insert(s.label.clone()) {
            out.push(CompletionItem {
                label: s.label,
                insert_text: s.insert,
                detail: s.detail,
                kind: CompletionKind::Snippet,
            });
        }
    }
}

fn load_slug_recursive(
    slug: &str,
    out: &mut Vec<CompletionItem>,
    seen: &mut HashSet<String>,
    visited: &mut HashSet<String>,
) {
    if !visited.insert(slug.to_string()) {
        return;
    }

    // 1. Eingebettete JSON-Library laden
    if let Some(raw) = embedded_json(slug) {
        if let Ok(parsed) = serde_json::from_str::<LangLibFile>(raw) {
            let parents = parsed.extends.clone();
            push_lib_items(parsed, out, seen);
            for parent in parents {
                load_slug_recursive(&parent, out, seen, visited);
            }
        }
    }

    // 2. Optionale User-Library aus ~/.config/codecraft/completions/<slug>.json dazumischen
    if let Some(path) = user_override_path(slug) {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<LangLibFile>(&raw) {
                let parents = parsed.extends.clone();
                push_lib_items(parsed, out, seen);
                for parent in parents {
                    load_slug_recursive(&parent, out, seen, visited);
                }
            }
        }
    }
}

fn cached_library(lang: &str) -> Vec<CompletionItem> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<CompletionItem>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let slug = language_slug(lang);

    if let Ok(guard) = cache.lock() {
        if let Some(items) = guard.get(slug) {
            return items.clone();
        }
    }

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut visited = HashSet::new();
    load_slug_recursive(slug, &mut out, &mut seen, &mut visited);

    if let Ok(mut guard) = cache.lock() {
        guard.insert(slug.to_string(), out.clone());
    }
    out
}

/// Sammelt alle Bezeichner (Variablen, Funktionsnamen, Typen) aus dem aktuellen Dokument
fn collect_document_words(
    content: &str,
    current_prefix: &str,
    out: &mut Vec<CompletionItem>,
    seen: &mut HashSet<String>,
) {
    let mut word = String::new();
    for ch in content.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            if word.len() >= 2 && word != current_prefix && !word.chars().all(|c| c.is_ascii_digit()) {
                if seen.insert(word.clone()) {
                    out.push(CompletionItem {
                        label: word.clone(),
                        insert_text: word.clone(),
                        detail: "Dokument".to_string(),
                        kind: CompletionKind::Variable,
                    });
                }
            }
            word.clear();
        }
    }
    if word.len() >= 2 && word != current_prefix && !word.chars().all(|c| c.is_ascii_digit()) {
        if seen.insert(word.clone()) {
            out.push(CompletionItem {
                label: word.clone(),
                insert_text: word,
                detail: "Dokument".to_string(),
                kind: CompletionKind::Variable,
            });
        }
    }
}

pub fn get_completions(
    lang: &str,
    content: &str,
    prefix: &str,
    lsp_items: &[CompletionItem],
) -> Vec<CompletionItem> {
    let mut all: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // 1. Echte LSP-Treffer zuerst (Methoden, externe Crates/Packages, Signaturen)
    for item in lsp_items {
        if seen.insert(item.label.clone()) {
            all.push(item.clone());
        }
    }
    // 2. Statische JSON-Sprach-Library als Offline-Fallback / Ergänzung
    for item in cached_library(lang) {
        if seen.insert(item.label.clone()) {
            all.push(item);
        }
    }
    // 3. Dokument-Bezeichner
    collect_document_words(content, prefix, &mut all, &mut seen);

    let p_low = prefix.to_ascii_lowercase();
    let mut matched: Vec<CompletionItem> = if p_low.is_empty() {
        all
    } else {
        all.into_iter()
            .filter(|i| {
                let l = i.label.to_ascii_lowercase();
                l != p_low && l.contains(&p_low)
            })
            .collect()
    };

    matched.sort_by(|a, b| {
        let a_starts = a.label.to_ascii_lowercase().starts_with(&p_low);
        let b_starts = b.label.to_ascii_lowercase().starts_with(&p_low);
        b_starts
            .cmp(&a_starts)
            .then_with(|| a.label.len().cmp(&b.label.len()))
            .then_with(|| a.label.cmp(&b.label))
    });
    matched.truncate(16);
    matched
}

pub fn detect_language(
    override_lang: Option<&str>,
    path: Option<&std::path::Path>,
    title: &str,
) -> String {
    if let Some(ov) = override_lang {
        return ov.to_string();
    }
    let file_name = path
        .and_then(|p| p.file_name().and_then(|n| n.to_str()))
        .unwrap_or(title)
        .to_ascii_lowercase();
    match file_name.as_str() {
        "dockerfile" => return "Dockerfile".to_string(),
        "makefile" | "gnumakefile" => return "Makefile".to_string(),
        "cmakelists.txt" => return "CMake".to_string(),
        ".gitignore" => return "Gitignore".to_string(),
        ".env" => return "Dotenv (.env)".to_string(),
        _ => {}
    }

    let ext = path
        .and_then(|p| p.extension().and_then(|e| e.to_str()))
        .or_else(|| title.rsplit('.').next())
        .unwrap_or("")
        .to_ascii_lowercase();
    for (name, e) in ALL_LANGUAGES {
        if *e == ext && *e != "auto" {
            return (*name).to_string();
        }
    }
    match ext.as_str() {
        "h" | "hpp" | "cc" | "cxx" => "C++".to_string(),
        "bash" => "Shell Script (Bash)".to_string(),
        "htm" => "HTML".to_string(),
        "yml" => "YAML".to_string(),
        "docker" => "Dockerfile".to_string(),
        "s" => "Assembly (x86/ARM)".to_string(),
        "f" | "for" | "f95" => "Fortran".to_string(),
        "cbl" => "COBOL".to_string(),
        "gql" => "GraphQL".to_string(),
        "hcl" => "Terraform (HCL)".to_string(),
        "vhd" | "vhdl" => "VHDL".to_string(),
        "frag" | "vert" => "GLSL (Shader)".to_string(),
        "patch" => "Diff / Patch".to_string(),
        _ => "Plain Text".to_string(),
    }
}

pub fn cursor_line_col(content: &str, char_idx: usize) -> (usize, usize) {
    let byte_idx = char_idx_to_byte_idx(content, char_idx);
    let prefix = &content[..byte_idx];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let col = prefix
        .rsplit('\n')
        .next()
        .map(|s| s.chars().count() + 1)
        .unwrap_or(1);
    (line, col)
}

fn char_idx_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn is_markup_lang(lang: &str) -> bool {
    matches!(
        language_slug(lang),
        "html" | "xml" | "jsx" | "tsx" | "vue" | "svelte" | "astro"
    )
}

fn uses_semicolon(lang: &str) -> bool {
    matches!(
        language_slug(lang),
        "rust"
            | "c"
            | "cpp"
            | "objc"
            | "objcpp"
            | "csharp"
            | "java"
            | "javascript"
            | "jsx"
            | "typescript"
            | "tsx"
            | "css"
            | "scss"
            | "sass"
            | "less"
            | "php"
            | "dart"
            | "zig"
            | "sql"
            | "plsql"
            | "solidity"
            | "verilog"
            | "vhdl"
            | "glsl"
            | "wgsl"
            | "hlsl"
            | "protobuf"
            | "nginx"
            | "perl"
            | "awk"
            | "matlab"
    )
}

fn is_void_html_tag(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Ergänzt beim Tippen von `>` automatisch `</tag>` und hält den Cursor dazwischen.
fn try_auto_close_html_tag(content: &mut String, cursor_char: usize) -> Option<usize> {
    if cursor_char == 0 {
        return None;
    }
    let cursor_byte = char_idx_to_byte_idx(content, cursor_char);
    if cursor_byte == 0 || content.as_bytes()[cursor_byte - 1] != b'>' {
        return None;
    }

    let before_gt = &content[..cursor_byte - 1];
    let lt_pos = before_gt.rfind('<')?;
    let inner = &before_gt[lt_pos + 1..];

    if inner.is_empty()
        || inner.contains('>')
        || inner.contains('\n')
        || inner.starts_with('/')
        || inner.starts_with('!')
        || inner.starts_with('?')
        || inner.trim_end().ends_with('/')
    {
        return None;
    }

    let tag_name = inner.split_whitespace().next()?;
    let valid_tag = tag_name
        .chars()
        .next()
        .map(|c| c.is_ascii_alphabetic())
        .unwrap_or(false)
        && tag_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'));
    if !valid_tag || is_void_html_tag(tag_name) {
        return None;
    }

    let closing = format!("</{}>", tag_name);
    if content[cursor_byte..].starts_with(&closing) {
        return None;
    }

    content.insert_str(cursor_byte, &closing);
    Some(cursor_char)
}

fn find_word_start_byte(before: &str) -> usize {
    let mut start = before.len();
    for (idx, ch) in before.char_indices().rev() {
        if ch.is_alphanumeric() || matches!(ch, '_' | '$' | '@' | '#' | '\\') {
            start = idx;
        } else {
            break;
        }
    }
    start
}

fn apply_cursor_and_focus(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    new_char_idx: usize,
) {
    let mut state = output.state.clone();
    let ccursor = egui::text::CCursor::new(new_char_idx);
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
    state.store(ctx, output.response.id);
    ctx.memory_mut(|mem| mem.request_focus(output.response.id));
    ctx.request_repaint();
}

/// Rendert das VS-Code-Autocomplete-Popup direkt unter dem Cursor im Code-Editor.
/// Gibt `true` zurück, wenn ein Vorschlag oder ein Auto-Close-Tag in `content` eingefügt wurde.
pub fn render_autocomplete(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    content: &mut String,
    lang: &str,
    enabled: bool,
    selected_idx: &mut usize,
    dismissed_prefix: &mut String,
    lsp_items: &[CompletionItem],
) -> bool {
    if !enabled || (!output.response.has_focus() && !output.response.lost_focus()) {
        return false;
    }

    let Some(primary_cursor) = output.cursor_range.map(|cr| cr.primary).or_else(|| {
        output
            .state
            .cursor
            .char_range()
            .map(|cr| output.galley.from_ccursor(cr.primary))
    }) else {
        return false;
    };

    let mut cursor_char = primary_cursor.ccursor.index;
    let typed_char: Option<char> = ctx.input(|i| {
        i.events.iter().rev().find_map(|ev| match ev {
            egui::Event::Text(t) if t.chars().count() == 1 => t.chars().next(),
            _ => None,
        })
    });

    // 1. Auto-Close-Tag bei '>' in HTML/JSX/TSX/Vue/Svelte/XML/Astro
    if typed_char == Some('>') && is_markup_lang(lang) {
        if let Some(new_pos) = try_auto_close_html_tag(content, cursor_char) {
            apply_cursor_and_focus(ctx, output, new_pos);
            *selected_idx = 0;
            dismissed_prefix.clear();
            return true;
        }
    }

    // 2. Commit-Zeichen (';', '(', '.', ',') direkt aus dem laufenden Tippfluss annehmen
    if let Some(ch) = typed_char {
        let is_commit = match ch {
            '(' | '.' | ',' => true,
            ';' => uses_semicolon(lang),
            _ => false,
        };
        if is_commit && cursor_char > 0 {
            let cur_byte = char_idx_to_byte_idx(content, cursor_char);
            let prev_byte = char_idx_to_byte_idx(content, cursor_char - 1);
            if content[prev_byte..cur_byte].starts_with(ch) {
                let before_ch = &content[..prev_byte];
                let word_start = find_word_start_byte(before_ch);
                let prev_prefix = &content[word_start..prev_byte];

                if prev_prefix.chars().count() >= 2 && dismissed_prefix != prev_prefix {
                    let items = get_completions(lang, content, prev_prefix, lsp_items);
                    let chosen = items.get(*selected_idx).or_else(|| items.first());
                    if let Some(item) = chosen {
                        if item
                            .label
                            .to_ascii_lowercase()
                            .starts_with(&prev_prefix.to_ascii_lowercase())
                        {
                            let mut replace_start = word_start;
                            if replace_start > 0
                                && content.as_bytes()[replace_start - 1] == b'<'
                                && item.insert_text.starts_with('<')
                            {
                                replace_start -= 1;
                            }
                            let replaced_chars = content[replace_start..cur_byte].chars().count();

                            let mut final_insert = item.insert_text.clone();
                            let mut cursor_back_offset = 0usize;
                            match ch {
                                ';' => {
                                    if !final_insert.ends_with(';') {
                                        final_insert.push(';');
                                    }
                                }
                                '(' => {
                                    if final_insert.ends_with("()") {
                                        cursor_back_offset = 1;
                                    } else if !final_insert.ends_with('(') {
                                        final_insert.push('(');
                                    }
                                }
                                '.' => {
                                    if !final_insert.ends_with('.') {
                                        final_insert.push('.');
                                    }
                                }
                                ',' => {
                                    if !final_insert.ends_with(',') {
                                        final_insert.push(',');
                                    }
                                }
                                _ => {}
                            }

                            let insert_chars = final_insert.chars().count();
                            content.replace_range(replace_start..cur_byte, &final_insert);

                            let new_char_idx = cursor_char
                                .saturating_sub(replaced_chars)
                                + insert_chars.saturating_sub(cursor_back_offset);
                            apply_cursor_and_focus(ctx, output, new_char_idx);

                            *selected_idx = 0;
                            if ch == '.' {
                                dismissed_prefix.clear();
                            } else {
                                *dismissed_prefix = final_insert;
                            }
                            return true;
                        }
                    }
                }
            }
        }
    }

    let tab_pressed = ctx.input(|i| i.key_pressed(egui::Key::Tab));
    if tab_pressed && cursor_char > 0 {
        let prev_byte = char_idx_to_byte_idx(content, cursor_char - 1);
        let cur_byte = char_idx_to_byte_idx(content, cursor_char);
        if &content[prev_byte..cur_byte] == "\t" {
            content.replace_range(prev_byte..cur_byte, "");
            cursor_char -= 1;
        }
    }
    let cursor_byte = char_idx_to_byte_idx(content, cursor_char);

    let before = &content[..cursor_byte];
    let word_start_byte = find_word_start_byte(before);
    let prefix = &content[word_start_byte..cursor_byte];

    let member_trigger = !lsp_items.is_empty()
        && (before.ends_with('.') || before.ends_with("::") || before.ends_with("->"));
    let tag_trigger = is_markup_lang(lang) && before.ends_with('<');
    let manual_trigger = ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Space));

    if manual_trigger || member_trigger || tag_trigger {
        dismissed_prefix.clear();
    }

    if prefix.is_empty() && !manual_trigger && !member_trigger && !tag_trigger {
        dismissed_prefix.clear();
        return false;
    }
    if !dismissed_prefix.is_empty()
        && dismissed_prefix == prefix
        && !manual_trigger
        && !member_trigger
        && !tag_trigger
    {
        return false;
    }

    let items = get_completions(lang, content, prefix, lsp_items);
    if items.is_empty() {
        return false;
    }

    if *selected_idx >= items.len() {
        *selected_idx = 0;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *dismissed_prefix = prefix.to_string();
        return false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
        *selected_idx = (*selected_idx + 1) % items.len();
    }
    if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
        *selected_idx = if *selected_idx == 0 {
            items.len() - 1
        } else {
            *selected_idx - 1
        };
    }

    let mut accept_idx: Option<usize> = None;
    if tab_pressed {
        accept_idx = Some(*selected_idx);
    }

    let cursor_rect = output.galley.pos_from_cursor(&primary_cursor);
    let popup_pos = output.galley_pos + egui::vec2(cursor_rect.left(), cursor_rect.bottom() + 2.0);

    egui::Area::new(egui::Id::new("codecraft_editor_autocomplete"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(BG_POPUP)
                .stroke(Stroke::new(1.0_f32, BORDER_POPUP))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(Margin::same(4.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 4.0),
                    blur: 12.0,
                    spread: 1.0,
                    color: Color32::from_black_alpha(140),
                })
                .show(ui, |ui| {
                    ui.set_min_width(320.0);
                    egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                        for (idx, item) in items.iter().enumerate() {
                            let is_sel = idx == *selected_idx;
                            let (rect, resp) =
                                ui.allocate_exact_size(egui::vec2(330.0, 22.0), egui::Sense::click());
                            if ui.is_rect_visible(rect) {
                                if is_sel {
                                    ui.painter()
                                        .rect_filled(rect, egui::Rounding::same(2.0), BG_SELECT);
                                } else if resp.hovered() {
                                    ui.painter()
                                        .rect_filled(rect, egui::Rounding::same(2.0), BG_HOVER);
                                }
                                let (badge, bcol) = item.kind.badge();
                                ui.painter().text(
                                    egui::pos2(rect.left() + 6.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    badge,
                                    egui::FontId::monospace(10.5),
                                    bcol,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.left() + 28.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &item.label,
                                    egui::FontId::monospace(12.0),
                                    if is_sel { Color32::WHITE } else { TEXT_BRIGHT },
                                );
                                ui.painter().text(
                                    egui::pos2(rect.right() - 8.0, rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    &item.detail,
                                    egui::FontId::proportional(10.5),
                                    if is_sel {
                                        Color32::from_rgb(200, 225, 255)
                                    } else {
                                        TEXT_MUTED
                                    },
                                );
                            }
                            if resp.hovered() {
                                *selected_idx = idx;
                            }
                            if resp.clicked() || resp.is_pointer_button_down_on() {
                                accept_idx = Some(idx);
                            }
                        }
                    });
                });
        });

    if let Some(idx) = accept_idx {
        if let Some(item) = items.get(idx) {
            let insert = item.insert_text.clone();
            let mut replace_start = word_start_byte;
            if replace_start > 0
                && content.as_bytes()[replace_start - 1] == b'<'
                && insert.starts_with('<')
            {
                replace_start -= 1;
            }
            let replaced_chars = content[replace_start..cursor_byte].chars().count();
            let insert_chars = insert.chars().count();
            content.replace_range(replace_start..cursor_byte, &insert);

            let new_char_idx = cursor_char.saturating_sub(replaced_chars) + insert_chars;
            apply_cursor_and_focus(ctx, output, new_char_idx);

            *selected_idx = 0;
            *dismissed_prefix = insert;
            return true;
        }
    }

    false
}
