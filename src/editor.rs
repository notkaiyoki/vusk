//! Editor document model: open buffers, tabs, and text editing.

use std::collections::HashMap;
use std::path::PathBuf;

/// A single open document.
pub struct Document {
    pub path: PathBuf,
    pub content: String,
    pub dirty: bool,
    /// Cursor position as a byte offset into `content`.
    pub cursor: usize,
}

impl Document {
    pub fn new(path: PathBuf, content: String) -> Self {
        Self {
            path,
            content,
            dirty: false,
            cursor: 0,
        }
    }

    /// The file extension (lowercased, without the dot), used for highlighting.
    pub fn extension(&self) -> String {
        self.path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default()
    }

    /// The display name (file name only).
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("untitled")
            .to_owned()
    }

    /// Insert text at the cursor and advance the cursor.
    pub fn insert(&mut self, text: &str) {
        self.content.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.dirty = true;
    }

    /// Delete the character before the cursor (backspace).
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            let prev = self.content[..self.cursor]
                .chars()
                .next_back()
                .map(|c| c.len_utf8())
                .unwrap_or(0);
            self.cursor -= prev;
            self.content.drain(self.cursor..self.cursor + prev);
            self.dirty = true;
        }
    }

    /// Delete the character after the cursor (delete key).
    pub fn delete_forward(&mut self) {
        if self.cursor < self.content.len() {
            let next = self.content[self.cursor..]
                .chars()
                .next()
                .map(|c| c.len_utf8())
                .unwrap_or(0);
            self.content.drain(self.cursor..self.cursor + next);
            self.dirty = true;
        }
    }

    /// Insert a newline at the cursor.
    pub fn newline(&mut self) {
        self.insert("\n");
    }

    /// Move the cursor left by one character.
    pub fn cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.content[..self.cursor]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    /// Move the cursor right by one character.
    pub fn cursor_right(&mut self) {
        if self.cursor < self.content.len() {
            self.cursor = self.content[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.content.len());
        }
    }
}

/// The set of open documents and the active tab.
pub struct Editor {
    pub documents: HashMap<PathBuf, Document>,
    /// Ordered list of open tabs (paths).
    pub tabs: Vec<PathBuf>,
    pub active: Option<PathBuf>,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            documents: HashMap::new(),
            tabs: Vec::new(),
            active: None,
        }
    }

    /// Open a file (or focus it if already open).
    pub fn open(&mut self, path: PathBuf, content: String) {
        if !self.documents.contains_key(&path) {
            self.documents.insert(path.clone(), Document::new(path.clone(), content));
            self.tabs.push(path.clone());
        }
        self.active = Some(path);
    }

    /// Close a tab and its document.
    pub fn close(&mut self, path: &PathBuf) {
        self.documents.remove(path);
        self.tabs.retain(|p| p != path);
        if self.active.as_ref() == Some(path) {
            self.active = self.tabs.last().cloned();
        }
    }

    /// The active document, if any.
    pub fn active_doc(&self) -> Option<&Document> {
        self.active.as_ref().and_then(|p| self.documents.get(p))
    }

    /// The active document, mutably.
    pub fn active_doc_mut(&mut self) -> Option<&mut Document> {
        self.active.as_ref().and_then(|p| self.documents.get_mut(p))
    }
}
