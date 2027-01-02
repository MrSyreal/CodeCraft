


pub(super) fn embedded_json(slug: &str) -> Option<&'static str> {
    Some(match slug {
        "qml" => include_str!("../../../assets/completions/qml.json"),
        "coffeescript" => include_str!("../../../assets/completions/coffeescript.json"),
        "svg" => include_str!("../../../assets/completions/svg.json"),
        "rtf" => include_str!("../../../assets/completions/rtf.json"),
        "rust" => include_str!("../../../assets/completions/rust.json"),
        "c" => include_str!("../../../assets/completions/c.json"),
        "cpp" => include_str!("../../../assets/completions/cpp.json"),
        "zig" => include_str!("../../../assets/completions/zig.json"),
        "nim" => include_str!("../../../assets/completions/nim.json"),
        "odin" => include_str!("../../../assets/completions/odin.json"),
        "v" => include_str!("../../../assets/completions/v.json"),
        "crystal" => include_str!("../../../assets/completions/crystal.json"),
        "objc" => include_str!("../../../assets/completions/objc.json"),
        "objcpp" => include_str!("../../../assets/completions/objcpp.json"),
        "asm" => include_str!("../../../assets/completions/asm.json"),
        "wat" => include_str!("../../../assets/completions/wat.json"),
        "python" => include_str!("../../../assets/completions/python.json"),
        "julia" => include_str!("../../../assets/completions/julia.json"),
        "r" => include_str!("../../../assets/completions/r.json"),
        "matlab" => include_str!("../../../assets/completions/matlab.json"),
        "fortran" => include_str!("../../../assets/completions/fortran.json"),
        "cobol" => include_str!("../../../assets/completions/cobol.json"),
        "javascript" => include_str!("../../../assets/completions/javascript.json"),
        "jsx" => include_str!("../../../assets/completions/jsx.json"),
        "typescript" => include_str!("../../../assets/completions/typescript.json"),
        "tsx" => include_str!("../../../assets/completions/tsx.json"),
        "html" => include_str!("../../../assets/completions/html.json"),
        "css" => include_str!("../../../assets/completions/css.json"),
        "scss" => include_str!("../../../assets/completions/scss.json"),
        "sass" => include_str!("../../../assets/completions/sass.json"),
        "less" => include_str!("../../../assets/completions/less.json"),
        "vue" => include_str!("../../../assets/completions/vue.json"),
        "svelte" => include_str!("../../../assets/completions/svelte.json"),
        "astro" => include_str!("../../../assets/completions/astro.json"),
        "prisma" => include_str!("../../../assets/completions/prisma.json"),
        "graphql" => include_str!("../../../assets/completions/graphql.json"),
        "java" => include_str!("../../../assets/completions/java.json"),
        "kotlin" => include_str!("../../../assets/completions/kotlin.json"),
        "scala" => include_str!("../../../assets/completions/scala.json"),
        "groovy" => include_str!("../../../assets/completions/groovy.json"),
        "csharp" => include_str!("../../../assets/completions/csharp.json"),
        "fsharp" => include_str!("../../../assets/completions/fsharp.json"),
        "vb" => include_str!("../../../assets/completions/vb.json"),
        "swift" => include_str!("../../../assets/completions/swift.json"),
        "dart" => include_str!("../../../assets/completions/dart.json"),
        "go" => include_str!("../../../assets/completions/go.json"),
        "php" => include_str!("../../../assets/completions/php.json"),
        "ruby" => include_str!("../../../assets/completions/ruby.json"),
        "perl" => include_str!("../../../assets/completions/perl.json"),
        "lua" => include_str!("../../../assets/completions/lua.json"),
        "gdscript" => include_str!("../../../assets/completions/gdscript.json"),
        "tcl" => include_str!("../../../assets/completions/tcl.json"),
        "awk" => include_str!("../../../assets/completions/awk.json"),
        "vim" => include_str!("../../../assets/completions/vim.json"),
        "haskell" => include_str!("../../../assets/completions/haskell.json"),
        "elixir" => include_str!("../../../assets/completions/elixir.json"),
        "erlang" => include_str!("../../../assets/completions/erlang.json"),
        "clojure" => include_str!("../../../assets/completions/clojure.json"),
        "ocaml" => include_str!("../../../assets/completions/ocaml.json"),
        "elm" => include_str!("../../../assets/completions/elm.json"),
        "lisp" => include_str!("../../../assets/completions/lisp.json"),
        "bash" => include_str!("../../../assets/completions/bash.json"),
        "zsh" => include_str!("../../../assets/completions/zsh.json"),
        "fish" => include_str!("../../../assets/completions/fish.json"),
        "powershell" => include_str!("../../../assets/completions/powershell.json"),
        "batch" => include_str!("../../../assets/completions/batch.json"),
        "sql" => include_str!("../../../assets/completions/sql.json"),
        "plsql" => include_str!("../../../assets/completions/plsql.json"),
        "solidity" => include_str!("../../../assets/completions/solidity.json"),
        "verilog" => include_str!("../../../assets/completions/verilog.json"),
        "vhdl" => include_str!("../../../assets/completions/vhdl.json"),
        "glsl" => include_str!("../../../assets/completions/glsl.json"),
        "wgsl" => include_str!("../../../assets/completions/wgsl.json"),
        "hlsl" => include_str!("../../../assets/completions/hlsl.json"),
        "json" => include_str!("../../../assets/completions/json.json"),
        "jsonc" => include_str!("../../../assets/completions/jsonc.json"),
        "yaml" => include_str!("../../../assets/completions/yaml.json"),
        "toml" => include_str!("../../../assets/completions/toml.json"),
        "xml" => include_str!("../../../assets/completions/xml.json"),
        "ini" => include_str!("../../../assets/completions/ini.json"),
        "dotenv" => include_str!("../../../assets/completions/dotenv.json"),
        "terraform" => include_str!("../../../assets/completions/terraform.json"),
        "nix" => include_str!("../../../assets/completions/nix.json"),
        "dockerfile" => include_str!("../../../assets/completions/dockerfile.json"),
        "makefile" => include_str!("../../../assets/completions/makefile.json"),
        "cmake" => include_str!("../../../assets/completions/cmake.json"),
        "protobuf" => include_str!("../../../assets/completions/protobuf.json"),
        "nginx" => include_str!("../../../assets/completions/nginx.json"),
        "gitignore" => include_str!("../../../assets/completions/gitignore.json"),
        "markdown" => include_str!("../../../assets/completions/markdown.json"),
        "latex" => include_str!("../../../assets/completions/latex.json"),
        "rst" => include_str!("../../../assets/completions/rst.json"),
        "asciidoc" => include_str!("../../../assets/completions/asciidoc.json"),
        "diff" => include_str!("../../../assets/completions/diff.json"),
        "plaintext" => include_str!("../../../assets/completions/plaintext.json"),
        _ => return None,
    })
}


#[cfg(test)]
mod gui_target_coverage_tests {
    use super::embedded_json;
    use crate::gui_designer::model::GuiTarget;

    /// Slugs der GUI-Ziele ohne Vervollständigungsdatei. Bewusst hier gelistet,
    /// damit die Lücke sichtbar bleibt: Beim Hinzufügen einer Datei diesen Eintrag entfernen.
    const KNOWN_MISSING: &[&str] = &[];

    #[test]
    fn every_gui_target_slug_has_completion_asset_or_is_known_gap() {
        for t in GuiTarget::ALL {
            let slug = t.language_slug();
            if KNOWN_MISSING.contains(&slug) {
                continue;
            }
            assert!(embedded_json(slug).is_some(), "{:?} -> '{}' fehlt in embedded.rs", t, slug);
        }
    }

    #[test]
    fn known_gaps_are_really_missing() {
        for slug in KNOWN_MISSING {
            assert!(embedded_json(slug).is_none(), "'{}' existiert jetzt – aus KNOWN_MISSING entfernen", slug);
        }
    }
}

#[cfg(test)]
mod generator_vocab_tests {
    use super::embedded_json;

    /// Prüft, dass jeder Namensbezug (tk.X / ttk.X) aus dem Python/Tk-Generator
    /// in den Vervollständigungsdaten vorkommt.
    #[test]
    fn python_tk_generator_names_exist_in_completions() {
        let raw = embedded_json("python").expect("python.json fehlt");
        let v: serde_json::Value = serde_json::from_str(raw).expect("python.json ungültig");
        let labels: Vec<&str> = v["builtins"].as_array().unwrap()
            .iter().filter_map(|b| b["label"].as_str()).collect();
        for needed in ["tk.Tk","tk.Frame","tk.Label","tk.Button","tk.Entry",
                       "tk.Checkbutton","tk.BooleanVar","tk.Scale","ttk.Treeview","ttk.Separator"] {
            assert!(labels.contains(&needed), "'{}' fehlt in python.json", needed);
        }
    }
}

#[cfg(test)]
mod fyne_vocab_tests {
    use super::embedded_json;

    /// Jeder Fyne-Bezug aus dem Go/Fyne-Generator muss in go.json stehen.
    #[test]
    fn go_fyne_generator_names_exist_in_completions() {
        let raw = embedded_json("go").expect("go.json fehlt");
        let v: serde_json::Value = serde_json::from_str(raw).expect("go.json ungültig");
        let labels: Vec<&str> = v["builtins"].as_array().unwrap()
            .iter().filter_map(|b| b["label"].as_str()).collect();
        for needed in ["container.NewVBox","container.NewHBox","widget.NewLabel","widget.NewButton",
                       "widget.NewEntry","widget.NewCheck","widget.NewSlider","widget.NewSeparator",
                       "canvas.NewImageFromFile","fyne.CanvasObject"] {
            assert!(labels.contains(&needed), "'{}' fehlt in go.json", needed);
        }
    }
}

#[cfg(test)]
mod ratatui_vocab_tests {
    use super::embedded_json;

    /// Jeder Ratatui-Bezug aus dem Generator muss in rust.json stehen.
    #[test]
    fn rust_ratatui_generator_names_exist_in_completions() {
        let raw = embedded_json("rust").expect("rust.json fehlt");
        let v: serde_json::Value = serde_json::from_str(raw).expect("rust.json ungültig");
        let labels: Vec<&str> = v["builtins"].as_array().unwrap()
            .iter().filter_map(|b| b["label"].as_str()).collect();
        for needed in ["ratatui::Frame","ratatui::layout::Rect",
                       "ratatui::widgets::Paragraph::new","frame.render_widget"] {
            assert!(labels.contains(&needed), "'{}' fehlt in rust.json", needed);
        }
    }
}

#[cfg(test)]
mod all_targets_vocab_tests {
    use super::embedded_json;

    /// Jedes Sprachmodul hat eine eingebundene Vervollständigungsdatei.
    #[test]
    fn every_generator_slug_is_registered() {
        for slug in ["qml","svg","rtf","rust","html","tsx","javascript","python","cpp","dart","kotlin","go","java","powershell","markdown","latex","swift","csharp"] {
            assert!(embedded_json(slug).is_some(), "Slug '{}' nicht eingebunden", slug);
        }
    }
}
