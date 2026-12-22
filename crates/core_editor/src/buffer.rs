use ropey::Rope;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Position {
    pub line: usize, // 0-based
    pub col: usize,  // 0-based char offset within line
}

impl Position {
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
    pub fn zero() -> Self {
        Self { line: 0, col: 0 }
    }
}

#[derive(Debug, Clone)]
pub struct TextBuffer {
    rope: Rope,
    dirty: bool,
}

impl TextBuffer {
    pub fn from_text(text: &str) -> Self {
        Self {
            rope: Rope::from_str(text),
            dirty: false,
        }
    }

    pub fn new() -> Self {
        Self::from_text("")
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines().max(1)
    }

    pub fn line(&self, line_idx: usize) -> String {
        let len = self.line_len_chars(line_idx);
        if len == 0 {
            return String::new();
        }
        let start = self.rope.line_to_char(line_idx);
        self.rope.slice(start..start + len).to_string()
    }

    pub fn line_len_chars(&self, line_idx: usize) -> usize {
        if line_idx >= self.rope.len_lines() {
            return 0;
        }
        let line = self.rope.line(line_idx);
        let mut len = line.len_chars();
        if len > 0 && line.char(len - 1) == '\n' {
            len -= 1;
            if len > 0 && line.char(len - 1) == '\r' {
                len -= 1;
            }
        }
        len
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// Compare the buffer with a string without allocating a full copy of the rope.
    pub fn equals_str(&self, text: &str) -> bool {
        self.rope.chars().eq(text.chars())
    }

    pub fn text_slice(&self, char_start: usize, char_end: usize) -> String {
        let end = char_end.min(self.rope.len_chars());
        let start = char_start.min(end);
        self.rope.slice(start..end).to_string()
    }

    pub fn pos_to_char(&self, pos: Position) -> usize {
        let max_line = self.rope.len_lines().saturating_sub(1);
        let line = pos.line.min(max_line);
        let line_start = self.rope.line_to_char(line);
        let line_len = self.line_len_chars(line);
        let col = pos.col.min(line_len);
        line_start + col
    }

    pub fn char_to_pos(&self, char_idx: usize) -> Position {
        let char_idx = char_idx.min(self.rope.len_chars());
        let line = self.rope.char_to_line(char_idx);
        let line_start = self.rope.line_to_char(line);
        let col = char_idx - line_start;
        Position::new(line, col)
    }

    pub fn clamp_pos(&self, pos: Position) -> Position {
        let max_line = self.rope.len_lines().saturating_sub(1);
        let line = pos.line.min(max_line);
        let col = pos.col.min(self.line_len_chars(line));
        Position::new(line, col)
    }

    pub fn insert(&mut self, char_idx: usize, text: &str) -> usize {
        let idx = char_idx.min(self.rope.len_chars());
        self.rope.insert(idx, text);
        self.dirty = true;
        text.chars().count()
    }

    pub fn remove(&mut self, char_start: usize, char_end: usize) -> String {
        let end = char_end.min(self.rope.len_chars());
        let start = char_start.min(end);
        if start == end {
            return String::new();
        }
        let removed = self.rope.slice(start..end).to_string();
        self.rope.remove(start..end);
        self.dirty = true;
        removed
    }

    pub fn replace_range(&mut self, char_start: usize, char_end: usize, text: &str) -> String {
        let removed = self.remove(char_start, char_end);
        self.insert(char_start.min(self.rope.len_chars()), text);
        removed
    }

    pub fn line_start_char(&self, line: usize) -> usize {
        let max_line = self.rope.len_lines().saturating_sub(1);
        self.rope.line_to_char(line.min(max_line))
    }

    pub fn end_pos(&self) -> Position {
        let last_line = self.rope.len_lines().saturating_sub(1);
        Position::new(last_line, self.line_len_chars(last_line))
    }
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_insert_remove() {
        let mut b = TextBuffer::from_text("hello\nworld");
        assert_eq!(b.line_count(), 2);
        assert_eq!(b.line(0), "hello");
        let idx = b.pos_to_char(Position::new(1, 0));
        b.insert(idx, "rust ");
        assert_eq!(b.line(1), "rust world");
        let s = b.pos_to_char(Position::new(1, 0));
        let e = b.pos_to_char(Position::new(1, 5));
        let removed = b.remove(s, e);
        assert_eq!(removed, "rust ");
        assert_eq!(b.text(), "hello\nworld");
    }

    #[test]
    fn equals_str_matches_without_mutating_dirty_state() {
        let b = TextBuffer::from_text("hello\nworld");
        assert!(b.equals_str("hello\nworld"));
        assert!(!b.equals_str("hello"));
        assert!(!b.is_dirty());
    }

    #[test]
    fn pos_char_roundtrip() {
        let b = TextBuffer::from_text("a\nbc\ndef");
        for (line, col) in [(0, 0), (0, 1), (1, 0), (1, 2), (2, 3)] {
            let p = Position::new(line, col);
            let c = b.pos_to_char(p);
            let p2 = b.char_to_pos(c);
            assert_eq!(p, p2);
        }
    }
}
