//! Read-only inventory of explicitly selected local message files.
//! Not a MIME parser or mailbox transport.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub struct LocalMessage {
    pub path: PathBuf,
    pub bytes: u64,
}

/// Inventory regular .eml files without opening their contents.
/// Ignore symlinks and subdirectories.
pub fn inventory(directory: &Path) -> io::Result<Vec<LocalMessage>> {
    let mut messages = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("eml") {
            continue;
        }
        messages.push(LocalMessage {
            path,
            bytes: entry.metadata()?.len(),
        });
    }
    messages.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(messages)
}
