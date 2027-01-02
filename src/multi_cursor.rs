//! Zusätzliche Cursor über dem Primärcursor von egui TextEdit (Option 1).
//! Reine Logik ohne UI. Edits werden in aufsteigender Reihenfolge angewendet
//! und mit einem laufenden Versatz korrigiert, damit die Positionen stimmen.

/// Ein Cursor mit optionaler Auswahl. Positionen sind Zeichenindizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub pos: usize,
    pub anchor: usize,
}

impl Cursor {
    pub fn at(pos: usize) -> Self {
        Self { pos, anchor: pos }
    }

    fn range(&self) -> (usize, usize) {
        (self.pos.min(self.anchor), self.pos.max(self.anchor))
    }
}

/// Alle Cursor. Sortiert nach Position, ohne doppelte Positionen.
/// Der Primärcursor (erster Eintrag beim Anlegen) bleibt erhalten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorSet {
    cursors: Vec<Cursor>,
}

impl CursorSet {
    pub fn new(primary: Cursor) -> Self {
        Self { cursors: vec![primary] }
    }

    pub fn len(&self) -> usize {
        self.cursors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cursors.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Cursor> {
        self.cursors.iter()
    }

    /// Fügt einen Cursor hinzu. Eine bereits belegte Position wird ignoriert.
    pub fn add(&mut self, c: Cursor) {
        if !self.cursors.iter().any(|x| x.pos == c.pos) {
            self.cursors.push(c);
            self.cursors.sort_by_key(|x| x.pos);
        }
    }

    /// Entfernt alle Zusatzcursor und behält den ersten.
    pub fn collapse_to_first(&mut self) {
        self.cursors.truncate(1);
    }

    /// Fügt `text` an jedem Cursor ein. Ersetzt auch Auswahlen.
    pub fn insert_text(&mut self, content: &mut String, text: &str) {
        self.apply(content, text);
    }

    /// Löscht die Auswahl oder das Zeichen vor jedem Cursor.
    pub fn backspace(&mut self, content: &mut String) {
        let mut ranges = Vec::with_capacity(self.cursors.len());
        for c in &self.cursors {
            let (s, e) = c.range();
            if s != e {
                ranges.push((s, e));
            } else if s > 0 {
                ranges.push((s - 1, s));
            } else {
                ranges.push((0, 0));
            }
        }
        self.replace_ranges(content, &ranges, "");
    }

    /// Bewegt alle Cursor um `delta` Zeichen. Der Puffer bleibt unverändert.
    pub fn move_by(&mut self, delta: isize, len: usize) {
        for c in &mut self.cursors {
            let p = (c.pos as isize + delta).clamp(0, len as isize) as usize;
            *c = Cursor::at(p);
        }
        self.normalize();
    }

    fn apply(&mut self, content: &mut String, text: &str) {
        let ranges: Vec<(usize, usize)> = self.cursors.iter().map(|c| c.range()).collect();
        self.replace_ranges(content, &ranges, text);
    }

    /// Ersetzt die Bereiche in aufsteigender Reihenfolge. `ranges` ist nach
    /// Startposition sortiert und ohne Überlappung. Jeder Cursor landet
    /// hinter seinem eingefügten Text.
    fn replace_ranges(&mut self, content: &mut String, ranges: &[(usize, usize)], text: &str) {
        let text_len = text.chars().count();
        let mut delta: isize = 0;
        let mut new_cursors = Vec::with_capacity(ranges.len());
        let mut sorted: Vec<(usize, usize)> = ranges.to_vec();
        sorted.sort_by_key(|r| r.0);
        for (s, e) in sorted {
            let start = (s as isize + delta) as usize;
            let end = (e as isize + delta) as usize;
            replace_char_range(content, start, end, text);
            let removed = e - s;
            delta += text_len as isize - removed as isize;
            new_cursors.push(Cursor::at(start + text_len));
        }
        self.cursors = new_cursors;
        self.normalize();
    }

    /// Sortiert und entfernt doppelte Positionen.
    fn normalize(&mut self) {
        self.cursors.sort_by_key(|c| c.pos);
        self.cursors.dedup_by_key(|c| c.pos);
    }
}

/// Ersetzt den Zeichenbereich [start, end) durch `text`.
fn replace_char_range(content: &mut String, start: usize, end: usize, text: &str) {
    let bs = char_to_byte(content, start);
    let be = char_to_byte(content, end);
    content.replace_range(bs..be, text);
}

fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_at(positions: &[usize]) -> CursorSet {
        let mut s = CursorSet::new(Cursor::at(positions[0]));
        for &p in &positions[1..] {
            s.add(Cursor::at(p));
        }
        s
    }

    #[test]
    fn insert_at_two_cursors() {
        let mut text = "ab\ncd".to_string();
        let mut s = set_at(&[0, 3]);
        s.insert_text(&mut text, "X");
        assert_eq!(text, "Xab\nXcd");
        let pos: Vec<usize> = s.iter().map(|c| c.pos).collect();
        assert_eq!(pos, vec![1, 5]);
    }

    #[test]
    fn insert_at_five_cursors() {
        let mut text = "aaaaaaaaaa".to_string();
        let mut s = set_at(&[0, 2, 4, 6, 8]);
        s.insert_text(&mut text, "-");
        assert_eq!(text, "-aa-aa-aa-aa-aa");
        let pos: Vec<usize> = s.iter().map(|c| c.pos).collect();
        assert_eq!(pos, vec![1, 4, 7, 10, 13]);
    }

    #[test]
    fn insert_twenty_cursors_same_line() {
        let mut text = "x".repeat(50);
        let positions: Vec<usize> = (0..20).map(|i| i * 2).collect();
        let mut s = set_at(&positions);
        s.insert_text(&mut text, "+");
        assert_eq!(text.matches('+').count(), 20);
        assert_eq!(text.chars().count(), 70);
        assert_eq!(s.len(), 20);
    }

    #[test]
    fn backspace_at_two_cursors() {
        let mut text = "abcd".to_string();
        let mut s = set_at(&[2, 4]);
        s.backspace(&mut text);
        assert_eq!(text, "ac");
    }

    #[test]
    fn backspace_at_start_is_noop() {
        let mut text = "abc".to_string();
        let mut s = set_at(&[0]);
        s.backspace(&mut text);
        assert_eq!(text, "abc");
    }

    #[test]
    fn selection_is_replaced() {
        let mut text = "hello world".to_string();
        let mut s = CursorSet::new(Cursor { pos: 5, anchor: 0 });
        s.insert_text(&mut text, "X");
        assert_eq!(text, "X world");
        assert_eq!(s.iter().next().unwrap().pos, 1);
    }

    #[test]
    fn move_clamps_and_dedups() {
        let mut s = set_at(&[0, 1, 2]);
        s.move_by(1, 2);
        assert!(s.iter().all(|c| c.pos <= 2));
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn collapse_keeps_one() {
        let mut s = set_at(&[1, 5, 9]);
        s.collapse_to_first();
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn unicode_insert() {
        let mut text = "äö\nüß".to_string();
        let mut s = set_at(&[0, 3]);
        s.insert_text(&mut text, "é");
        assert_eq!(text, "éäö\néüß");
    }
}
