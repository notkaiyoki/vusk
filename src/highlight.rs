//! Syntax highlighting powered by `syntect`.

use syntect::easy::HighlightLines;
use syntect::highlighting::{Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;
use std::sync::OnceLock;

/// Lazily-initialized, shared syntax definitions and theme.
static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
static THEME: OnceLock<Theme> = OnceLock::new();

fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn theme() -> &'static Theme {
    THEME.get_or_init(|| {
        let mut set = ThemeSet::load_defaults();
        set.themes
            .remove("base16-ocean.dark")
            .or_else(|| set.themes.remove("InspiredGitHub"))
            .unwrap_or_else(|| Theme::default())
    })
}

/// A single highlighted span: byte range and an egui color.
#[derive(Clone, Copy)]
pub struct HighlightSpan {
    pub start: usize,
    pub end: usize,
    pub color: egui::Color32,
}

/// Highlight a whole document, returning per-line spans.
///
/// The outer `Vec` is indexed by line number; each inner `Vec` holds the
/// colored spans for that line, with byte offsets relative to the line start.
pub fn highlight_document(code: &str, extension: &str) -> Vec<Vec<HighlightSpan>> {
    let ss = syntax_set();
    let syntax = ss
        .find_syntax_by_extension(extension)
        .or_else(|| Some(ss.find_syntax_plain_text()));

    let mut result: Vec<Vec<HighlightSpan>> = Vec::new();

    let Some(syntax) = syntax else {
        return result;
    };

    let mut h = HighlightLines::new(syntax, theme());
    for line in LinesWithEndings::from(code) {
        let mut spans = Vec::new();
        let mut offset = 0usize;
        if let Ok(ranges) = h.highlight_line(line, ss) {
            for (style, text) in ranges {
                let color = egui::Color32::from_rgb(
                    style.foreground.r,
                    style.foreground.g,
                    style.foreground.b,
                );
                spans.push(HighlightSpan {
                    start: offset,
                    end: offset + text.len(),
                    color,
                });
                offset += text.len();
            }
        }
        result.push(spans);
    }

    result
}
