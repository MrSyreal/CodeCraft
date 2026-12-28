#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictChoice {
    Current,
    Incoming,
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeConflict {
    pub start_line: usize,
    pub end_line: usize,
    pub current: Vec<String>,
    pub base: Vec<String>,
    pub incoming: Vec<String>,
}

pub fn has_conflicts(content: &str) -> bool {
    content.contains("<<<<<<<") && content.contains("=======") && content.contains(">>>>>>>")
}

pub fn find_conflicts(content: &str) -> Vec<MergeConflict> {
    let lines: Vec<&str> = content.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        if lines[i].starts_with("<<<<<<<") {
            let start = i;
            i += 1;
            let mut current = Vec::new();
            let mut base = Vec::new();
            let mut incoming = Vec::new();
            let mut in_base = false;
            let mut in_incoming = false;
            let mut found_end = None;

            while i < lines.len() {
                let line = lines[i];
                if line.starts_with("|||||||") && !in_incoming {
                    in_base = true;
                } else if line.starts_with("=======") && !in_incoming {
                    in_base = false;
                    in_incoming = true;
                } else if line.starts_with(">>>>>>>") && in_incoming {
                    found_end = Some(i);
                    break;
                } else if in_incoming {
                    incoming.push(line.to_string());
                } else if in_base {
                    base.push(line.to_string());
                } else {
                    current.push(line.to_string());
                }
                i += 1;
            }

            if let Some(end) = found_end {
                out.push(MergeConflict {
                    start_line: start + 1,
                    end_line: end + 1,
                    current,
                    base,
                    incoming,
                });
            }
        }
        i += 1;
    }

    out
}

fn replacement_lines(conflict: &MergeConflict, choice: ConflictChoice) -> Vec<&str> {
    match choice {
        ConflictChoice::Current => conflict.current.iter().map(String::as_str).collect(),
        ConflictChoice::Incoming => conflict.incoming.iter().map(String::as_str).collect(),
        ConflictChoice::Both => conflict
            .current
            .iter()
            .chain(conflict.incoming.iter())
            .map(String::as_str)
            .collect(),
    }
}

pub fn resolve_conflict(content: &str, index: usize, choice: ConflictChoice) -> Option<String> {
    let conflicts = find_conflicts(content);
    let target = conflicts.get(index)?;
    let trailing_nl = content.ends_with('\n');
    let lines: Vec<&str> = content.lines().collect();

    let mut out: Vec<&str> = Vec::with_capacity(lines.len());
    out.extend_from_slice(&lines[..target.start_line - 1]);
    out.extend(replacement_lines(target, choice));
    if target.end_line < lines.len() {
        out.extend_from_slice(&lines[target.end_line..]);
    }

    let mut result = out.join("\n");
    if trailing_nl {
        result.push('\n');
    }
    Some(result)
}

pub fn resolve_all_conflicts(content: &str, choice: ConflictChoice) -> (String, usize) {
    let mut current = content.to_string();
    let mut count = 0;
    while let Some(next) = resolve_conflict(&current, 0, choice) {
        current = next;
        count += 1;
    }
    (current, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "top\n<<<<<<< HEAD\nlet a = 1;\n=======\nlet a = 2;\n>>>>>>> feat\nmid\n<<<<<<< HEAD\nx();\n||||||| base\nold();\n=======\ny();\n>>>>>>> feat\nend\n";

    #[test]
    fn parses_standard_and_diff3_conflicts() {
        assert!(has_conflicts(SAMPLE));
        let found = find_conflicts(SAMPLE);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].start_line, 2);
        assert_eq!(found[1].start_line, 8);
    }

    #[test]
    fn resolves_single_and_all_variants() {
        let cur = resolve_conflict(SAMPLE, 0, ConflictChoice::Current).unwrap();
        assert!(cur.contains("let a = 1;"));
        assert!(!cur.contains("let a = 2;"));
        assert_eq!(find_conflicts(&cur).len(), 1);

        let (both, n) = resolve_all_conflicts(SAMPLE, ConflictChoice::Both);
        assert_eq!(n, 2);
        assert!(!has_conflicts(&both));
        assert!(both.contains("let a = 1;\nlet a = 2;"));
        assert!(both.contains("x();\ny();"));
    }
}
