//! Text transformations shared by editor commands. Indices are Unicode character offsets.
use std::ops::Range;

pub fn difference(old: &[char], new: &[char]) -> (Range<usize>, String) {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (
        prefix..old.len() - suffix,
        new[prefix..new.len() - suffix].iter().collect(),
    )
}

pub fn word_at(text: &[char], cursor: usize) -> Range<usize> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut start = cursor.min(text.len());
    let mut end = start;
    while start > 0 && is_word(text[start - 1]) {
        start -= 1;
    }
    while end < text.len() && is_word(text[end]) {
        end += 1;
    }
    start..end
}

pub fn occurrences(text: &[char], needle: &[char], from: usize) -> Vec<Range<usize>> {
    if needle.is_empty() || needle.len() > text.len() {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut i = from.min(text.len());
    while i + needle.len() <= text.len() {
        if &text[i..i + needle.len()] == needle {
            result.push(i..i + needle.len());
            i += needle.len();
        } else {
            i += 1;
        }
    }
    result
}

/// Repeat the primary edit at each cursor. Reject overlapping or out-of-bounds edits.
pub fn repeat_edit(
    old: &str,
    new: &str,
    ranges: &[Range<usize>],
) -> Option<(String, Vec<Range<usize>>)> {
    let chars: Vec<char> = old.chars().collect();
    let next: Vec<char> = new.chars().collect();
    let primary = ranges.first()?;
    let (edit, insert) = difference(&chars, &next);
    let offset = edit.start as isize - primary.start as isize;
    let removed = edit.len();
    let inserted = insert.chars().count();
    let mut edits = Vec::new();
    for range in ranges {
        let start = range.start.checked_add_signed(offset)?;
        let end = start.checked_add(removed)?;
        if end > chars.len()
            || edits
                .last()
                .is_some_and(|last: &Range<usize>| last.end > start || last.start == start)
        {
            return None;
        }
        edits.push(start..end);
    }
    let mut result = chars;
    for edit in edits.iter().rev() {
        result.splice(edit.clone(), insert.chars());
    }
    let mut shift = 0isize;
    let mut cursors = Vec::new();
    for edit in edits {
        let caret = edit.start.checked_add_signed(shift)? + inserted;
        cursors.push(caret..caret);
        shift += inserted as isize - removed as isize;
    }
    Some((result.into_iter().collect(), cursors))
}

/// A template uses a single | to mark the final caret position.
pub fn snippet(prefix: &str, language: &str) -> Option<(&'static str, usize)> {
    let template = match prefix {
        "html" if language == "html" => {
            "<!DOCTYPE html>\n<html lang=\"es\">\n<head>\n    <meta charset=\"UTF-8\">\n    <title>|</title>\n</head>\n<body>\n\n</body>\n</html>"
        }
        "div" if language == "html" => "<div>|</div>",
        "rule" if language == "css" => ".| {\n    \n}",
        "fn" if language == "rust" => "fn |() {\n    \n}",
        "fn" if matches!(language, "javascript" | "typescript" | "tsx") => {
            "function |() {\n    \n}"
        }
        "def" if language == "python" => "def |():\n    pass",
        "log" if matches!(language, "javascript" | "typescript" | "tsx") => "console.log(|);",
        "for" if language == "rust" => "for | in 0..10 {\n    \n}",
        _ => return None,
    };
    let caret = template[..template.find('|')?].chars().count();
    Some((template, caret))
}

pub fn configured_snippet(
    prefix: &str,
    language: &str,
    config: &crate::config::Config,
) -> Option<(String, usize)> {
    if let Some(template) = config
        .snippets
        .get(language)
        .and_then(|items| items.get(prefix))
    {
        let caret = template.split('|').next().unwrap_or("").chars().count();
        return Some((template.replacen('|', "", 1), caret));
    }
    let (template, caret) = snippet(prefix, language)?;
    Some((template.replacen('|', "", 1), caret))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldRegion {
    pub start_line: usize,
    pub end_line: usize,
}

/// Find indented bodies after common block openers. end_line is exclusive.
pub fn fold_regions(text: &str) -> Vec<FoldRegion> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut stack: Vec<(usize, usize, bool)> = Vec::new();
    let mut regions = Vec::new();
    let mut in_block_comment = false;
    for (line, content) in lines.iter().enumerate() {
        let mut code = *content;
        if in_block_comment {
            if let Some(idx) = code.find("*/") {
                in_block_comment = false;
                code = &code[idx + 2..];
            } else {
                continue;
            }
        }
        if let Some(idx) = code.find("/*") {
            if code[idx + 2..].contains("*/") {
                code = &code[..idx];
            } else {
                in_block_comment = true;
                code = &code[..idx];
            }
        }
        let trimmed_start = code.trim_start();
        if trimmed_start.is_empty()
            || trimmed_start.starts_with("//")
            || trimmed_start.starts_with('#')
            || trimmed_start.starts_with('*')
        {
            continue;
        }
        // Ignore trailing line comments when deciding whether the line opens a block.
        let trimmed_end = if let Some(idx) = code.find("//") {
            &code[..idx]
        } else {
            code
        };
        let trimmed_end = if let Some(idx) = trimmed_end.find('#') {
            &trimmed_end[..idx]
        } else {
            trimmed_end
        };
        let trimmed_end = trimmed_end.trim_end();
        if trimmed_end.is_empty() {
            continue;
        }
        // Only treat balanced single-line constructs as fold openers when they
        // end with an opening delimiter; `foo();` or `let a = [1];` are not.
        let indent = code.chars().take_while(|c| c.is_whitespace()).count();
        while stack.last().is_some_and(|(_, base, _)| indent <= *base) {
            let (start_line, _, body) = stack.pop().unwrap();
            if body {
                regions.push(FoldRegion {
                    start_line,
                    end_line: line,
                });
            }
        }
        for (_, _, body) in &mut stack {
            *body = true;
        }
        let last = trimmed_end.chars().last();
        let opens_block = matches!(last, Some('{' | '[' | '(' | ':'))
            && !(last == Some(':') && trimmed_end.ends_with("::"));
        if opens_block {
            stack.push((line, indent, false));
        }
    }
    for (start_line, _, body) in stack {
        if body {
            regions.push(FoldRegion {
                start_line,
                end_line: lines.len(),
            });
        }
    }
    regions.sort_by_key(|region| region.start_line);
    regions
}

pub struct FoldView {
    pub text: String,
    /// Display character boundaries mapped to source character boundaries.
    pub boundaries: Vec<usize>,
    pub protected: Vec<Range<usize>>,
    pub lines: Vec<usize>,
}

impl FoldView {
    pub fn new(
        source: &str,
        regions: &[FoldRegion],
        folded: &std::collections::HashSet<usize>,
    ) -> Self {
        let lines: Vec<&str> = source.split_inclusive('\n').collect();
        let mut starts = vec![0];
        for line in &lines {
            starts.push(starts.last().unwrap() + line.chars().count());
        }
        let mut view = Self {
            text: String::new(),
            boundaries: vec![0],
            protected: Vec::new(),
            lines: Vec::new(),
        };
        let mut line = 0;
        while line < lines.len() {
            view.lines.push(line);
            for c in lines[line].chars() {
                view.text.push(c);
                view.boundaries.push(view.boundaries.last().unwrap() + 1);
            }
            if folded.contains(&line)
                && let Some(region) = regions.iter().find(|r| r.start_line == line)
            {
                let end = region.end_line.min(lines.len());
                if end > line + 1 {
                    let begin = view.boundaries.len() - 1;
                    let placeholder = format!("    ⋯ {} líneas ocultas\n", end - line - 1);
                    view.text.push_str(&placeholder);
                    for _ in placeholder.chars() {
                        view.boundaries.push(starts[line + 1]);
                    }
                    *view.boundaries.last_mut().unwrap() = starts[end];
                    view.protected.push(begin..view.boundaries.len() - 1);
                    view.lines.push(line + 1);
                    line = end;
                    continue;
                }
            }
            line += 1;
        }
        if source.ends_with('\n') || source.is_empty() {
            view.lines.push(lines.len());
        }
        view
    }

    pub fn source_index(&self, display: usize) -> usize {
        self.boundaries[display.min(self.boundaries.len() - 1)]
    }

    pub fn display_index(&self, source: usize) -> usize {
        for protected in &self.protected {
            if self.boundaries[protected.start] <= source && source < self.boundaries[protected.end]
            {
                return protected.start.saturating_sub(1);
            }
        }
        self.boundaries
            .partition_point(|&i| i <= source)
            .saturating_sub(1)
    }

    pub fn apply_edit(&self, source: &str, changed: &str) -> Option<String> {
        let old: Vec<char> = self.text.chars().collect();
        let new: Vec<char> = changed.chars().collect();
        let (range, inserted) = difference(&old, &new);
        if self.protected.iter().any(|p| {
            (range.start < p.end && range.end > p.start)
                || (range.is_empty() && p.contains(&range.start))
        }) {
            return None;
        }
        let mut result: Vec<char> = source.chars().collect();
        let start = self.source_index(range.start);
        let end = self.source_index(range.end);
        if end > result.len() || start > end {
            return None;
        }
        result.splice(start..end, inserted.chars());
        Some(result.into_iter().collect())
    }
}

pub fn parse_binding(binding: &str) -> Option<(eframe::egui::Modifiers, eframe::egui::Key)> {
    use eframe::egui::{Key, Modifiers};
    let mut parts = binding.split('+').map(str::trim).peekable();
    let mut modifiers = Modifiers::NONE;
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            let key = if part.len() == 1 {
                part.to_uppercase()
            } else {
                part.to_owned()
            };
            return Key::from_name(&key).map(|key| (modifiers, key));
        }
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::COMMAND,
            "shift" => modifiers |= Modifiers::SHIFT,
            "alt" => modifiers |= Modifiers::ALT,
            _ => return None,
        }
    }
    None
}

pub fn consume_binding(ctx: &eframe::egui::Context, binding: &str) -> bool {
    let Some((modifiers, key)) = parse_binding(binding) else {
        return false;
    };
    ctx.input_mut(|input| {
        input.modifiers.matches_exact(modifiers) && input.consume_key(modifiers, key)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeats_unicode_edits() {
        let (text, cursors) = repeat_edit("á á", "é á", &[0..1, 2..3]).unwrap();
        assert_eq!(text, "é é");
        assert_eq!(cursors, vec![1..1, 3..3]);
        assert_eq!(
            word_at(&"hola_mundo!".chars().collect::<Vec<_>>(), 4),
            0..10
        );
    }
    #[test]
    fn folds_without_losing_hidden_text() {
        let source = "fn f() {\n    hello();\n}\nnext\n";
        let regions = fold_regions(source);
        let view = FoldView::new(source, &regions, &[0].into_iter().collect());
        assert!(view.text.contains("líneas ocultas"));
        assert!(!view.text.contains("hello"));
        assert!(
            view.apply_edit(source, &view.text.replace("ocultas", "borradas"))
                .is_none()
        );
        assert_eq!(
            view.apply_edit(source, &view.text.replace("next", "last"))
                .unwrap(),
            "fn f() {\n    hello();\n}\nlast\n"
        );
    }
    #[test]
    fn folding_ignores_comments_and_lifetimes() {
        let source = "// fn fake() {\nfn real() {\n    let s = \"{\";\n}\nlet x = [1, 2];\n";
        let regions = fold_regions(source);
        assert!(regions.iter().all(|r| r.start_line != 0));
        assert!(regions.iter().any(|r| r.start_line == 1 && r.end_line == 3));
        let regions = fold_regions("/*\nfn fake() {\n*/\nfn real() {\n    x();\n}\n");
        assert!(regions.iter().all(|r| r.start_line != 1));
    }

    #[test]
    fn bindings_validate_modifiers_and_keys() {
        assert!(parse_binding("Ctrl+Shift+L").is_some());
        assert!(parse_binding("Ctrl+Backslash").is_some());
        assert!(parse_binding("Hyper+L").is_none());
        assert!(parse_binding("Ctrl+Unknown").is_none());
    }
    #[test]
    fn snippets_mark_caret() {
        let (template, caret) = snippet("div", "html").unwrap();
        assert_eq!(caret, 5);
        assert_eq!(template.replace('|', ""), "<div></div>");
    }
}
