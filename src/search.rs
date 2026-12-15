//! In-document search.

/// A single search match.
pub struct Match {
    pub start: usize,
    pub end: usize,
}

/// Find all occurrences of `needle` in `haystack` (byte offsets).
pub fn find_all(haystack: &str, needle: &str) -> Vec<Match> {
    if needle.is_empty() {
        return Vec::new();
    }
    let mut matches = Vec::new();
    let mut offset = 0usize;
    while let Some(rel) = haystack[offset..].find(needle) {
        let start = offset + rel;
        let end = start + needle.len();
        matches.push(Match { start, end });
        offset = end;
    }
    matches
}
