use super::{find_next_range, should_mark_dirty, with_suppressed_changes, Document};
use std::{
    cell::Cell,
    env, fs,
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

fn unique_temp_path(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!(
        "ferricpad_test_{}_{}_{}_{}",
        std::process::id(),
        stamp,
        count,
        label
    ))
}

struct TempFile(PathBuf);

impl TempFile {
    fn new(label: &str) -> Self {
        Self(unique_temp_path(label))
    }

    fn path(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn title_reflects_untitled_and_modified_state() {
    let mut doc = Document::default();
    assert_eq!(doc.title(), "Untitled - FerricPad");

    assert!(doc.mark_dirty());
    assert!(!doc.mark_dirty());
    assert_eq!(
        doc.title(),
        format!("*Untitled - {}", env!("CARGO_PKG_NAME"))
    );

    doc.filepath = Some(PathBuf::from("notes.txt"));
    doc.dirty = false;
    assert_eq!(
        doc.title(),
        format!("notes.txt - {}", env!("CARGO_PKG_NAME"))
    );

    doc.dirty = true;
    assert_eq!(
        doc.title(),
        format!("*notes.txt - {}", env!("CARGO_PKG_NAME"))
    );
}

#[test]
fn title_preserves_unicode_file_name() {
    let doc = Document {
        filepath: Some(PathBuf::from("résumé 世界.txt")),
        dirty: false,
    };
    assert_eq!(
        doc.title(),
        format!("résumé 世界.txt - {}", env!("CARGO_PKG_NAME"))
    );
}

#[test]
fn save_and_open_roundtrip_uses_temp_file() {
    let temp = TempFile::new("roundtrip.txt");
    let path = temp.path();
    let contents = "line one\nrésumé 世界\nemoji 🚀\n";

    let mut doc = Document {
        dirty: true,
        ..Default::default()
    };
    doc.save_as(path, contents).expect("save should succeed");
    assert!(!doc.dirty);
    assert_eq!(doc.filepath.as_deref(), Some(path.as_path()));
    assert_eq!(
        fs::read_to_string(path).expect("saved file should be readable"),
        contents
    );

    let mut reopened = Document {
        dirty: true,
        ..Default::default()
    };
    let read_back = reopened.open(path).expect("open should succeed");
    assert_eq!(read_back, contents);
    assert!(!reopened.dirty);
    assert_eq!(reopened.filepath.as_deref(), Some(path.as_path()));
}

#[test]
fn failed_save_preserves_document_state() {
    let bad_path = unique_temp_path("missing_save_parent").join("file.txt");
    let original = PathBuf::from("original.txt");

    let mut doc = Document {
        filepath: Some(original.clone()),
        dirty: true,
    };
    assert!(doc.save_as(&bad_path, "changed").is_err());
    assert_eq!(doc.filepath.as_deref(), Some(original.as_path()));
    assert!(doc.dirty);

    let mut doc = Document {
        filepath: Some(bad_path.clone()),
        dirty: true,
    };
    assert!(doc.save("changed").is_err());
    assert_eq!(doc.filepath.as_deref(), Some(bad_path.as_path()));
    assert!(doc.dirty);
}

#[test]
fn failed_open_preserves_document_state() {
    let missing = unique_temp_path("missing_open.txt");
    let original = PathBuf::from("keep.txt");
    let mut doc = Document {
        filepath: Some(original.clone()),
        dirty: true,
    };

    assert!(doc.open(&missing).is_err());
    assert_eq!(doc.filepath.as_deref(), Some(original.as_path()));
    assert!(doc.dirty);
}

#[test]
fn save_overwrites_existing_file_with_unicode_and_crlf() {
    let temp = TempFile::new("overwrite.txt");
    let path = temp.path();
    fs::write(path, "old contents").expect("initial file should be writable");

    let contents = "résumé 世界\r\nsecond line 🚀\r\n";
    let mut doc = Document {
        filepath: Some(path.clone()),
        dirty: true,
    };
    doc.save(contents)
        .expect("save should overwrite existing file");
    assert!(!doc.dirty);
    assert_eq!(doc.filepath.as_deref(), Some(path.as_path()));
    assert_eq!(
        fs::read_to_string(path).expect("saved file should be readable"),
        contents
    );
}

#[test]
fn failed_open_invalid_utf8_preserves_document_identity() {
    let temp = TempFile::new("invalid_utf8.txt");
    let path = temp.path();
    fs::write(path, [0xff, 0xfe, 0xfd]).expect("invalid bytes should be writable");

    let original = PathBuf::from("original.txt");
    let mut doc = Document {
        filepath: Some(original.clone()),
        dirty: true,
    };

    assert!(doc.open(path).is_err());
    assert_eq!(doc.filepath.as_deref(), Some(original.as_path()));
    assert!(doc.dirty);
}

#[test]
fn modify_callback_ignores_selection_and_restyle_only_changes() {
    assert!(!should_mark_dirty(0, 0, false));
    assert!(should_mark_dirty(1, 0, false));
    assert!(should_mark_dirty(0, 1, false));
    assert!(!should_mark_dirty(1, 0, true));
    assert!(!should_mark_dirty(0, 1, true));
}

#[test]
fn suppressed_changes_restores_flag() {
    let suppress = Rc::new(Cell::new(false));
    let observed = with_suppressed_changes(&suppress, || suppress.get());
    assert!(observed);
    assert!(!suppress.get());
}

#[test]
fn find_next_range_handles_search_offsets_and_unicode() {
    let text = "aé世界x世界";

    assert_eq!(find_next_range(text, "世界", 0), Some((3, 9)));
    assert_eq!(find_next_range(text, "世界", 3), Some((3, 9)));
    assert_eq!(find_next_range(text, "世界", 4), Some((10, 16)));
    assert_eq!(find_next_range(text, "世界", 10), Some((10, 16)));
    assert_eq!(find_next_range(text, "世界", 11), None);
    assert_eq!(find_next_range(text, "é", 2), None);
    assert_eq!(find_next_range(text, "世界", 999), None);
    assert_eq!(find_next_range(text, "", 0), None);
    assert_eq!(find_next_range("hello", "ll", 0), Some((2, 4)));
}
