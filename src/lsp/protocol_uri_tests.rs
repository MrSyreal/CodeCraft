use super::*;
use std::path::{Path, PathBuf};

#[test]
fn handles_windows_and_encoded_file_uris() {
    assert_eq!(
        uri_to_path("file:///C:/Users/My%20App/main.rs"),
        Some(PathBuf::from("C:/Users/My App/main.rs"))
    );
    assert_eq!(
        uri_to_path("file:///tmp/my%20file.rs"),
        Some(PathBuf::from("/tmp/my file.rs"))
    );
    let uri = path_to_uri(Path::new("/tmp/my file.rs"));
    assert!(uri.starts_with("file:///") && uri.ends_with("my%20file.rs"));
}
