use crate::commands::Command;
use crate::model::CodeCraftModel;
use eframe::egui;

use super::*;
use super::editor_ops::{
    active_editor_id, active_group_tab_indices, byte_to_char_idx,
    char_to_byte_idx, get_editor_char_range, set_editor_char_range,
};

fn word_under_cursor(text: &str, byte_pos: usize) -> Option<String> {
    let b = byte_pos.min(text.len());
    let ws = text[..b]
        .rfind(|c: char| !c.is_alphanumeric() && c != '_')
        .map(|i| i + 1)
        .unwrap_or(0);
    let we = text[b..]
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .map(|r| b + r)
        .unwrap_or(text.len());
    if ws < we {
        Some(text[ws..we].to_string())
    } else {
        None
    }
}

pub fn jump_to_line_1based(m: &mut CodeCraftModel, ctx: &egui::Context, line_1based: usize) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let target_line = line_1based.saturating_sub(1);
    let mut byte_off = 0usize;
    for (idx, line) in text.split('\n').enumerate() {
        if idx == target_line {
            break;
        }
        byte_off += line.len() + 1;
    }
    let char_pos = byte_to_char_idx(&text, byte_off.min(text.len()));
    set_editor_char_range(ctx, id, char_pos, char_pos);
}

pub fn open_view_browser(m: &mut CodeCraftModel) {
    let active_path = active_group_tab_indices(m)
        .and_then(|(_, t_idx)| m.tabs.get(t_idx))
        .and_then(|t| t.path.clone());
    toggle_live_server(m, active_path.as_deref());
}

pub fn go_last_edit_location(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((target_tab, char_idx)) = m.last_edit_location else {
        m.status_message = m.strings.tr("No recent edit location.", "Keine letzte Bearbeitungsposition vorhanden.").to_string();
        return;
    };
    if target_tab >= m.tabs.len() {
        return;
    }
    m.active_tab = target_tab;
    m.welcome_active = false;
    let mut target_group = m.active_group;
    for (g_idx, g) in m.groups.iter_mut().enumerate() {
        if let Some(pos) = g.tabs.iter().position(|&i| i == target_tab) {
            g.active_tab = pos;
            m.active_group = g_idx;
            target_group = g_idx;
            break;
        }
    }
    let id = egui::Id::new(("group_editor", target_group, target_tab));
    let clamped = char_idx.min(m.tabs[target_tab].content.chars().count());
    set_editor_char_range(ctx, id, clamped, clamped);
}

pub fn go_to_matching_bracket(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let chars: Vec<char> = m.tabs[t_idx].content.chars().collect();
    if chars.is_empty() {
        return;
    }
    let (sc, _) = get_editor_char_range(ctx, id, &m.tabs[t_idx].content);
    let pairs = [('(', ')'), ('{', '}'), ('[', ']')];

    let check_idx = if sc < chars.len() && pairs.iter().any(|&(o, c)| chars[sc] == o || chars[sc] == c) {
        Some(sc)
    } else if sc > 0 && pairs.iter().any(|&(o, c)| chars[sc - 1] == o || chars[sc - 1] == c) {
        Some(sc - 1)
    } else {
        None
    };

    let Some(pos) = check_idx else {
        m.status_message = m.strings.tr("Place cursor next to a bracket.", "Cursor direkt neben eine Klammer setzen.").to_string();
        return;
    };

    let ch = chars[pos];
    if let Some(&(_, close)) = pairs.iter().find(|&&(o, _)| o == ch) {
        let mut depth = 0i32;
        for (i, &c) in chars.iter().enumerate().skip(pos) {
            if c == ch {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    set_editor_char_range(ctx, id, i, i + 1);
                    return;
                }
            }
        }
    } else if let Some(&(open, _)) = pairs.iter().find(|&&(_, c)| c == ch) {
        let mut depth = 0i32;
        for i in (0..=pos).rev() {
            if chars[i] == ch {
                depth += 1;
            } else if chars[i] == open {
                depth -= 1;
                if depth == 0 {
                    set_editor_char_range(ctx, id, i, i + 1);
                    return;
                }
            }
        }
    }
    m.status_message = m.strings.tr("No matching bracket found.", "Keine passende Klammer gefunden.").to_string();
}

fn find_symbol_def_byte(content: &str, sym: &str) -> Option<usize> {
    let patterns = [
        format!("fn {}(", sym),
        format!("fn {}<", sym),
        format!("struct {}", sym),
        format!("enum {}", sym),
        format!("trait {}", sym),
        format!("type {}", sym),
        format!("const {}", sym),
        format!("def {}(", sym),
        format!("class {}", sym),
        format!("function {}(", sym),
        format!("interface {}", sym),
        format!("impl {}", sym),
    ];
    for pat in &patterns {
        if let Some(pos) = content.find(pat.as_str()) {
            return Some(pos);
        }
    }
    None
}

pub fn go_to_definition(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let Some(sym) = word_under_cursor(&text, sb) else {
        m.status_message = m.strings.tr("No symbol under cursor.", "Kein Symbol unter dem Cursor.").to_string();
        return;
    };

    if let Some(def_b) = find_symbol_def_byte(&text, &sym) {
        let c = byte_to_char_idx(&text, def_b);
        set_editor_char_range(ctx, id, c, c);
        m.status_message = format!("{} {}", m.strings.tr("Definition found:", "Definition gefunden:"), sym);
        return;
    }

    let files = m.explorer_files.clone();
    for path in files {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Some(def_b) = find_symbol_def_byte(&content, &sym) {
                let line_1 = content[..def_b].matches('\n').count() + 1;
                execute_command(
                    m,
                    Command::OpenFile {
                        path: path.to_string_lossy().to_string(),
                    },
                    ctx,
                );
                jump_to_line_1based(m, ctx, line_1);
                m.status_message = format!(
                    "{} {}:{}",
                    m.strings.tr("Definition:", "Definition:"),
                    path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    line_1
                );
                return;
            }
        }
    }
    m.status_message = format!("{} {}", m.strings.tr("Definition not found:", "Definition nicht gefunden:"), sym);
}

pub fn go_to_references(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let Some(sym) = word_under_cursor(&text, sb) else {
        m.status_message = m.strings.tr("No symbol under cursor.", "Kein Symbol unter dem Cursor.").to_string();
        return;
    };
    let in_file = text.matches(&sym).count();
    selection_jump_occurrence(m, ctx, true);
    m.status_message = format!(
        "{} '{}' ({} {})",
        m.strings.tr("References for", "Verweise für"),
        sym,
        in_file,
        m.strings.tr("in current file", "in aktueller Datei")
    );
}

pub fn go_to_problem(m: &mut CodeCraftModel, ctx: &egui::Context, forward: bool) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Problems;

    // 1. Primär: Strukturierte Compiler-/Build-Diagnostics (dateiübergreifend)
    if !m.build_diagnostics.items.is_empty() {
        let active_info = active_editor_id(m).map(|(t_idx, id)| {
            let text = m.tabs[t_idx].content.clone();
            let (sc, _) = get_editor_char_range(ctx, id, &text);
            let sb = char_to_byte_idx(&text, sc);
            let cur_line = text[..sb].matches('\n').count() + 1;
            (m.tabs[t_idx].path.clone(), cur_line)
        });

        let items = &m.build_diagnostics.items;
        let chosen = if let Some((Some(cur_path), cur_line)) = active_info {
            if forward {
                items
                    .iter()
                    .find(|d| d.file == cur_path && d.line > cur_line)
                    .or_else(|| {
                        let last_same = items.iter().rposition(|d| d.file == cur_path);
                        last_same
                            .and_then(|idx| items.get(idx + 1))
                            .or_else(|| items.first())
                    })
            } else {
                items
                    .iter()
                    .rev()
                    .find(|d| d.file == cur_path && d.line < cur_line)
                    .or_else(|| {
                        let first_same = items.iter().position(|d| d.file == cur_path);
                        first_same
                            .and_then(|idx| idx.checked_sub(1).and_then(|p| items.get(p)))
                            .or_else(|| items.last())
                    })
            }
        } else if forward {
            items.first()
        } else {
            items.last()
        };

        if let Some(target) = chosen.cloned() {
            open_file_at_line(m, ctx, &target.file, Some(target.line));
            m.status_message = format!(
                "{}:{} — {}",
                target
                    .file
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                target.line,
                target.message
            );
            return;
        }
    }

    // 2. Fallback: Marker-Suche (TODO/FIXME/ERROR) im aktiven Tab
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let cur_line = text[..sb].matches('\n').count() + 1;

    let mut marker_lines: Vec<usize> = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if line.contains("TODO") || line.contains("FIXME") || line.contains("ERROR") || line.contains("todo!(") || line.contains("unimplemented!(") {
            marker_lines.push(idx + 1);
        }
    }
    if marker_lines.is_empty() {
        return;
    }
    let first_marker = marker_lines[0];
    let last_marker = marker_lines.last().copied().unwrap_or(first_marker);
    let next_line = if forward {
        marker_lines.iter().copied().find(|&l| l > cur_line).unwrap_or(first_marker)
    } else {
        marker_lines.iter().copied().rev().find(|&l| l < cur_line).unwrap_or(last_marker)
    };
    jump_to_line_1based(m, ctx, next_line);
}

pub fn go_to_git_change(m: &mut CodeCraftModel, ctx: &egui::Context, forward: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let Some(path) = m.tabs[t_idx].path.clone() else {
        m.status_message = m.strings.tr("File is not saved in a Git repository.", "Datei ist nicht in einem Git-Repository gespeichert.").to_string();
        return;
    };
    let workdir = m.workspace_root.clone().or_else(|| path.parent().map(|p| p.to_path_buf()));
    let Some(wd) = workdir else { return };

    let out = std::process::Command::new("git")
        .current_dir(wd)
        .args(["diff", "-U0", "--"])
        .arg(&path)
        .output();
    let Ok(out) = out else { return };
    let diff_txt = String::from_utf8_lossy(&out.stdout);

    let mut hunk_lines: Vec<usize> = Vec::new();
    for line in diff_txt.lines() {
        if line.starts_with("@@ ") {
            if let Some(plus_pos) = line.find('+') {
                let rest = &line[plus_pos + 1..];
                let num_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(n) = num_str.parse::<usize>() {
                    hunk_lines.push(n.max(1));
                }
            }
        }
    }
    if hunk_lines.is_empty() {
        m.status_message = m.strings.tr("No uncommitted Git changes in this file.", "Keine ungesicherten Git-Änderungen in dieser Datei.").to_string();
        return;
    }

    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let cur_line = text[..sb].matches('\n').count() + 1;

    let first_hunk = hunk_lines[0];
    let last_hunk = hunk_lines.last().copied().unwrap_or(first_hunk);
    let target = if forward {
        hunk_lines.iter().copied().find(|&l| l > cur_line).unwrap_or(first_hunk)
    } else {
        hunk_lines.iter().copied().rev().find(|&l| l < cur_line).unwrap_or(last_hunk)
    };
    jump_to_line_1based(m, ctx, target);
    m.status_message = format!("{} {}", m.strings.tr("Git change at line", "Git-Änderung in Zeile"), target);
}

pub fn open_file_at_line(
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    path: &std::path::Path,
    line_1based: Option<usize>,
) {
    execute_command(
        m,
        Command::OpenFile {
            path: path.to_string_lossy().to_string(),
        },
        ctx,
    );
    if let Some(ln) = line_1based {
        jump_to_line_1based(m, ctx, ln);
    }
    m.status_message = match line_1based {
        Some(ln) => format!(
            "{} {}:{}",
            m.strings.tr("Opened:", "Geöffnet:"),
            path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            ln
        ),
        None => format!(
            "{} {}",
            m.strings.tr("Opened:", "Geöffnet:"),
            path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        ),
    };
}

