
pub const EXTRA_LANGUAGES: &[(&str, &str, &str)] = &[
    ("Java (Swing)", "java", "//"),
    ("JavaScript (DOM)", "js", "//"),
    ("TypeScript (DOM)", "ts", "//"),
    ("Svelte", "svelte", "<!--"),
    ("Angular (HTML)", "html", "<!--"),
    ("Ruby (Tk)", "rb", "#"),
    ("Zig", "zig", "//"),
    ("C (GTK)", "c", "//"),
    ("Lua (LOVE2D)", "lua", "--"),
    ("Bash / Dialog", "sh", "#"),
    ("PowerShell (WinForms)", "ps1", "#"),
    ("Perl (Tk)", "pl", "#"),
    ("R (Shiny)", "R", "#"),
    ("Elixir (LiveView)", "ex", "#"),
    ("Scala (ScalaFX)", "scala", "//"),
    ("Haskell (Brick)", "hs", "--"),
    ("Nim (Nigui)", "nim", "#"),
    ("Julia (Gtk)", "jl", "#"),
    ("SQL (Schema/View)", "sql", "--"),
    ("JSON Schema", "json", "//"),
    ("YAML Spec", "yaml", "#"),
];

pub fn comment_prefix_for_custom(lang: &str) -> &'static str {
    EXTRA_LANGUAGES
        .iter()
        .find(|(name, ext, _)| name.eq_ignore_ascii_case(lang) || ext.eq_ignore_ascii_case(lang))
        .map(|(_, _, c)| *c)
        .unwrap_or("//")
}

pub fn extension_for_custom(lang: &str) -> &'static str {
    EXTRA_LANGUAGES
        .iter()
        .find(|(name, ext, _)| name.eq_ignore_ascii_case(lang) || ext.eq_ignore_ascii_case(lang))
        .map(|(_, ext, _)| *ext)
        .unwrap_or("txt")
}
