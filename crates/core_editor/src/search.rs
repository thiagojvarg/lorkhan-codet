use crate::buffer::TextBuffer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub start_char: usize,
    pub end_char: usize, // exclusive
}

#[derive(Debug, Clone, Default)]
pub struct SearchOptions {
    pub case_sensitive: bool,
}

pub fn find_in_buffer(buffer: &TextBuffer, needle: &str, opts: &SearchOptions) -> Vec<SearchMatch> {
    if needle.is_empty() {
        return Vec::new();
    }
    let haystack = buffer.text();
    let mut matches = Vec::new();

    if opts.case_sensitive {
        let mut start = 0usize;
        while let Some(pos) = haystack[start..].find(needle) {
            let abs = start + pos;
            let start_char = haystack[..abs].chars().count();
            let end_char = start_char + needle.chars().count();
            matches.push(SearchMatch {
                start_char,
                end_char,
            });
            // advance by one byte at char boundary after abs
            let mut next = abs + needle.len();
            if next == abs {
                next += 1;
            }
            if next > haystack.len() {
                break;
            }
            start = next;
        }
    } else {
        let needle_lower = needle.to_lowercase();
        let hay_lower = haystack.to_lowercase();
        // Map byte offsets in lowered string to char indices by scanning original.
        // Simpler: operate on char vectors for correctness with unicode case folding length differences?
        // For v1 UTF-8 common case, use lowercase char-by-char scan.
        let hay_chars: Vec<char> = haystack.chars().collect();
        let hay_lower_chars: Vec<char> = hay_lower.chars().collect();
        let needle_chars: Vec<char> = needle_lower.chars().collect();
        if needle_chars.is_empty() {
            return matches;
        }
        let mut i = 0usize;
        while i + needle_chars.len() <= hay_lower_chars.len() {
            if hay_lower_chars[i..i + needle_chars.len()] == needle_chars[..] {
                matches.push(SearchMatch {
                    start_char: i,
                    end_char: i + needle_chars.len(),
                });
                i += needle_chars.len().max(1);
            } else {
                i += 1;
            }
        }
        // suppress unused warning
        let _ = &hay_chars;
    }
    matches
}

pub fn replace_all(
    buffer: &mut TextBuffer,
    needle: &str,
    replacement: &str,
    opts: &SearchOptions,
) -> usize {
    let matches = find_in_buffer(buffer, needle, opts);
    if matches.is_empty() {
        return 0;
    }
    // replace from end to keep indices valid
    let count = matches.len();
    for m in matches.into_iter().rev() {
        buffer.replace_range(m.start_char, m.end_char, replacement);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_basic() {
        let b = TextBuffer::from_text("hola hola mundo");
        let ms = find_in_buffer(&b, "hola", &SearchOptions::default());
        assert_eq!(ms.len(), 2);
        assert_eq!(ms[0].start_char, 0);
        assert_eq!(ms[1].start_char, 5);
    }

    #[test]
    fn replace_all_works() {
        let mut b = TextBuffer::from_text("foo bar foo");
        let n = replace_all(&mut b, "foo", "x", &SearchOptions::default());
        assert_eq!(n, 2);
        assert_eq!(b.text(), "x bar x");
    }
}
