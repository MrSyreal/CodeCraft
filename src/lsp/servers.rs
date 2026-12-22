



pub(super) struct ServerSpec {
    pub(super) display_name: &'static str,
    pub(super) commands: &'static [(&'static str, &'static [&'static str])],
    pub(super) lsp_lang_id: &'static str,
}

pub(super) fn server_spec_for_slug(slug: &str) -> Option<ServerSpec> {
    Some(match slug {
        "rust" => ServerSpec {
            display_name: "rust-analyzer",
            commands: &[("rust-analyzer", &[])],
            lsp_lang_id: "rust",
        },
        "python" => ServerSpec {
            display_name: "pyright / pylsp",
            commands: &[
                ("pyright-langserver", &["--stdio"]),
                ("basedpyright-langserver", &["--stdio"]),
                ("pylsp", &[]),
            ],
            lsp_lang_id: "python",
        },
        "c" => ServerSpec {
            display_name: "clangd",
            commands: &[("clangd", &[])],
            lsp_lang_id: "c",
        },
        "cpp" => ServerSpec {
            display_name: "clangd",
            commands: &[("clangd", &[])],
            lsp_lang_id: "cpp",
        },
        "javascript" | "jsx" => ServerSpec {
            display_name: "typescript-language-server",
            commands: &[("typescript-language-server", &["--stdio"])],
            lsp_lang_id: "javascript",
        },
        "typescript" | "tsx" => ServerSpec {
            display_name: "typescript-language-server",
            commands: &[("typescript-language-server", &["--stdio"])],
            lsp_lang_id: "typescript",
        },
        "go" => ServerSpec {
            display_name: "gopls",
            commands: &[("gopls", &[])],
            lsp_lang_id: "go",
        },
        "zig" => ServerSpec {
            display_name: "zls",
            commands: &[("zls", &[])],
            lsp_lang_id: "zig",
        },
        "lua" => ServerSpec {
            display_name: "lua-language-server",
            commands: &[("lua-language-server", &[])],
            lsp_lang_id: "lua",
        },
        "bash" | "zsh" => ServerSpec {
            display_name: "bash-language-server",
            commands: &[("bash-language-server", &["start"])],
            lsp_lang_id: "shellscript",
        },
        "html" => ServerSpec {
            display_name: "vscode-html-language-server",
            commands: &[("vscode-html-language-server", &["--stdio"])],
            lsp_lang_id: "html",
        },
        "css" | "scss" | "less" => ServerSpec {
            display_name: "vscode-css-language-server",
            commands: &[("vscode-css-language-server", &["--stdio"])],
            lsp_lang_id: "css",
        },
        "json" | "jsonc" => ServerSpec {
            display_name: "vscode-json-language-server",
            commands: &[("vscode-json-language-server", &["--stdio"])],
            lsp_lang_id: "json",
        },
        _ => return None,
    })
}

