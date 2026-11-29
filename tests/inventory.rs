use std::path::{Path, PathBuf};

#[test]
fn inventories_synthetic_fixture() {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let messages = open_mail::inventory(&directory).expect("fixture directory");
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0].path.file_name(),
        Some(std::ffi::OsStr::new("demo.eml"))
    );
    assert!(messages[0].bytes > 0);
}

#[test]
fn rejects_missing_directory() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("nonexistent-fixture-directory");
    assert!(open_mail::inventory(&directory).is_err());
}
