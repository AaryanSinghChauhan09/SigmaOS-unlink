//! unlink — remove a named file (never a directory).
#![forbid(unsafe_code)]

use std::fs;
use std::io;

/// Remove the file at `path`.
pub fn unlink(path: &str) -> io::Result<()> {
    fs::remove_file(path)
}
