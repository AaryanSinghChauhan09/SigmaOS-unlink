use pretty_assertions::assert_eq;
use sigmaos_unlink::unlink;
use std::fs;

#[test]
fn removes_file() {
    let p = std::env::temp_dir().join(format!("sigunlink-{}", std::process::id()));
    fs::write(&p, b"x").unwrap();
    unlink(p.to_str().unwrap()).unwrap();
    assert!(!p.exists());
}

#[test]
fn fails_on_missing() {
    assert!(unlink("/nonexistent-sigunlink").is_err());
}

#[test]
fn fails_on_directory() {
    let d = std::env::temp_dir().join(format!("sigunlink-d-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    assert!(unlink(d.to_str().unwrap()).is_err());
    let _ = fs::remove_dir_all(&d);
}
