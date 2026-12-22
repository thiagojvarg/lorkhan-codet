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
        let mut byte_end = 0;
        let mut char_end = 0;
        for (byte_start, matched) in haystack.match_indices(needle) {
            let start_char = char_end + haystack[byte_end..byte_start].chars().count();
            let end_char = start_char + matched.chars().count();
            matches.push(SearchMatch {
                start_char,
                end_char,
            });
            byte_end = byte_start + matched.len();
            char_end = end_char;
        }
    } else {
        let needle_chars: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
        let mut lowered = Vec::new();
        // Only original character boundaries may delimit a match.
        let mut boundaries = vec![Some(0)];
        for (index, ch) in haystack.chars().enumerate() {
            let lower: Vec<char> = ch.to_lowercase().collect();
            for (part, c) in lower.iter().enumerate() {
                lowered.push(*c);
                boundaries.push(if part + 1 == lower.len() {
                    Some(index + 1)
                } else {
                    None
                });
            }
        }
        let mut i = 0;
        while i + needle_chars.len() <= lowered.len() {
            let end = i + needle_chars.len();
            if let (Some(start_char), Some(end_char)) = (boundaries[i], boundaries[end])
                && lowered[i..end] == needle_chars
            {
                matches.push(SearchMatch {
                    start_char,
                    end_char,
                });
                i = end;
            } else {
                i += 1;
            }
        }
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
    fn unicode_matches_keep_original_character_offsets() {
        let mut b = TextBuffer::from_text("İx İx");
        assert_eq!(
            find_in_buffer(&b, "x", &SearchOptions::default())[0].start_char,
            1
        );
        assert_eq!(replace_all(&mut b, "İ", "A", &SearchOptions::default()), 2);
        assert_eq!(b.text(), "Ax Ax");
        assert!(find_in_buffer(&b, "", &SearchOptions::default()).is_empty());
    }

    #[test]
    fn replace_all_works() {
        let mut b = TextBuffer::from_text("foo bar foo");
        let n = replace_all(&mut b, "foo", "x", &SearchOptions::default());
        assert_eq!(n, 2);
        assert_eq!(b.text(), "x bar x");
    }
}
