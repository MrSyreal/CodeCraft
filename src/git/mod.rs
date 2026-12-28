mod diff;
mod history;
pub mod merge;
mod ops;

#[allow(unused_imports)]
pub use diff::{build_hunk_patch, build_side_by_side_rows, diff_lines, hunk_contains_line, parse_unified_diff};

#[derive(Clone, Debug)]
pub struct GitChange {
    pub status: String,
    pub path: String,
    pub staged: bool,
}

#[derive(Clone, Debug)]
pub struct GitDiffHunk {
    pub header: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct GitDiffView {
    pub file_path: String,
    pub staged: bool,
    pub file_header: Vec<String>,
    pub hunks: Vec<GitDiffHunk>,
}

#[derive(Clone, Debug, Default)]
pub struct GitState {
    pub is_repo: bool,
    pub branch: String,
    pub branches: Vec<String>,
    pub new_branch_name: String,
    pub stash_count: usize,
    pub staged_changes: Vec<GitChange>,
    pub unstaged_changes: Vec<GitChange>,
    pub commit_msg: String,
    pub last_output: String,
    pub show_clone_dialog: bool,
    pub clone_url: String,
    pub clone_target: String,
    pub active_diff: Option<GitDiffView>,
    pub unified_diff_mode: bool,
    pub show_merge_view: bool,
    pub history_target_ref: String,
    pub reflog_entries: Vec<String>,
}

