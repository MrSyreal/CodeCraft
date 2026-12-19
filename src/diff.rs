use similar::{ChangeTag, TextDiff};

#[derive(Clone, Debug)]
pub struct DiffLine {
    pub sign: char, // '+', '-', ' '
    pub text: String,
}

pub fn compute_diff(old_text: &str, new_text: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old_text, new_text);
    let mut lines = Vec::new();
    for change in diff.iter_all_changes() {
        let sign = match change.tag() {
            ChangeTag::Delete => '-',
            ChangeTag::Insert => '+',
            ChangeTag::Equal => ' ',
        };
        lines.push(DiffLine {
            sign,
            text: change.value().trim_end_matches('\n').to_string(),
        });
    }
    lines
}
