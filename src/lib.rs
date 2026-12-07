// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-xreader — document reader with MIME/extension handler registry.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReaderError {
    EmptyExt,
    EmptyCommand,
    Duplicate(String),
    NotFound(String),
    NoHandler(String),
}

impl fmt::Display for ReaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyExt => write!(f, "extension must not be empty"),
            Self::EmptyCommand => write!(f, "command must not be empty"),
            Self::Duplicate(e) => write!(f, "duplicate handler for: {e}"),
            Self::NotFound(e) => write!(f, "no handler for: {e}"),
            Self::NoHandler(p) => write!(f, "no handler found for file: {p}"),
        }
    }
}

impl std::error::Error for ReaderError {}

/// A file-type handler: extension -> open command template.
/// `{file}` is substituted with the document path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Handler {
    /// Lowercase extension without dot (e.g. "pdf", "epub").
    pub ext: String,
    /// Optional MIME type hint.
    pub mimetype: Option<String>,
    /// Command template; `{file}` placeholder.
    pub command: String,
    /// Human-readable reader name.
    pub reader_name: String,
}

impl Handler {
    pub fn new(ext: impl Into<String>, command: impl Into<String>) -> Result<Self, ReaderError> {
        let ext = ext.into().trim_start_matches('.').to_lowercase();
        let command = command.into();
        if ext.is_empty() {
            return Err(ReaderError::EmptyExt);
        }
        if command.trim().is_empty() {
            return Err(ReaderError::EmptyCommand);
        }
        Ok(Self {
            reader_name: ext.clone(),
            ext,
            mimetype: None,
            command,
        })
    }

    /// Render command for a file path.
    pub fn render(&self, file: &str) -> String {
        self.command.replace("{file}", file)
    }
}

/// Registry of document handlers.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ReaderRegistry {
    handlers: BTreeMap<String, Handler>,
}

impl ReaderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, h: Handler) -> Result<(), ReaderError> {
        if self.handlers.contains_key(&h.ext) {
            return Err(ReaderError::Duplicate(h.ext));
        }
        self.handlers.insert(h.ext.clone(), h);
        Ok(())
    }

    pub fn get(&self, ext: &str) -> Result<&Handler, ReaderError> {
        self.handlers
            .get(&ext.trim_start_matches('.').to_lowercase())
            .ok_or_else(|| ReaderError::NotFound(ext.to_string()))
    }

    pub fn remove(&mut self, ext: &str) -> Result<Handler, ReaderError> {
        self.handlers
            .remove(&ext.trim_start_matches('.').to_lowercase())
            .ok_or_else(|| ReaderError::NotFound(ext.to_string()))
    }

    /// Resolve the handler for a filesystem path by extension.
    pub fn for_file(&self, path: &Path) -> Result<&Handler, ReaderError> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or_else(|| ReaderError::NoHandler(path.display().to_string()))?;
        self.get(ext)
            .map_err(|_| ReaderError::NoHandler(path.display().to_string()))
    }

    pub fn exts(&self) -> Vec<&str> {
        self.handlers.keys().map(String::as_str).collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_handler_aaa() {
        let mut r = ReaderRegistry::new();
        r.add(Handler::new("pdf", "zathura {file}").unwrap())
            .unwrap();
        assert_eq!(r.get("pdf").unwrap().command, "zathura {file}");
        assert_eq!(r.get(".PDF").unwrap().reader_name, "pdf");
    }

    #[test]
    fn test_for_file_resolves_ext_aaa() {
        let mut r = ReaderRegistry::new();
        r.add(Handler::new("epub", "foliate {file}").unwrap())
            .unwrap();
        let h = r.for_file(Path::new("/books/novel.epub")).unwrap();
        assert_eq!(h.render("/books/novel.epub"), "foliate /books/novel.epub");
    }

    #[test]
    fn test_no_extension_no_handler_aaa() {
        let r = ReaderRegistry::new();
        assert!(r.for_file(Path::new("/etc/hostname")).is_err());
        assert!(r.for_file(Path::new("/docs/file.unknown")).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut r = ReaderRegistry::new();
        let h = Handler::new("pdf", "x {file}").unwrap();
        r.add(h.clone()).unwrap();
        assert_eq!(r.add(h).unwrap_err(), ReaderError::Duplicate("pdf".into()));
    }

    #[test]
    fn test_json_roundtrip_aaa() {
        let mut r = ReaderRegistry::new();
        r.add(Handler::new("djvu", "djview4 {file}").unwrap())
            .unwrap();
        let back = ReaderRegistry::from_json(&r.to_json().unwrap()).unwrap();
        assert_eq!(back.exts(), vec!["djvu"]);
    }
}
