use pretty_assertions::assert_eq;
use sigmaos_unlink::{do_unlink, errno_str, quoteaf};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sigunlink-{}-{}", std::process::id(), tag));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn b(p: &Path) -> Vec<u8> {
    p.as_os_str().as_bytes().to_vec()
}

#[test]
fn do_unlink_removes_file() {
    // Arrange
    let dir = scratch("file");
    let f = dir.join("f");
    fs::write(&f, b"x").unwrap();
    // Act
    do_unlink(&b(&f)).unwrap();
    // Assert
    assert!(!f.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn do_unlink_removes_symlink_not_target() {
    // Arrange
    let dir = scratch("symlink");
    let target = dir.join("target");
    let link = dir.join("link");
    fs::write(&target, b"x").unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    // Act
    do_unlink(&b(&link)).unwrap();
    // Assert
    assert!(!link.exists());
    assert!(target.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn do_unlink_missing_gives_enoent() {
    // Arrange / Act
    let err = do_unlink(b"/nonexistent-sigunlink").unwrap_err();
    // Assert
    assert_eq!(err, libc::ENOENT);
    assert_eq!(errno_str(err), b"No such file or directory");
}

#[test]
fn do_unlink_directory_fails() {
    // Arrange
    let dir = scratch("dir");
    // Act
    let err = do_unlink(&b(&dir)).unwrap_err();
    // Assert — kernel refuses to unlink a directory.
    assert!(err == libc::EISDIR || err == libc::EPERM);
    assert!(dir.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn quoteaf_always_single_quotes() {
    // Arrange / Act / Assert
    assert_eq!(quoteaf(b"plain"), b"'plain'");
    assert_eq!(quoteaf(b"a b"), b"'a b'");
    assert_eq!(quoteaf(b"it's"), b"\"it's\"");
}
