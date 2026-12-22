use eframe::egui::Color32;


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

