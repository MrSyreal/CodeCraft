
use crate::completions::*;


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
        "Plain Text" => "plaintext",
        _ => "plaintext",
    }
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

