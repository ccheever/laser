use exact_secrets::desktop::{JournaledFileFallback, SecretStoreError};
use std::fs;

// Used first by the Rust vector emitter, then as a separate integration
// probe in scratch after the unchanged test inventories have matched.
#[cfg_attr(test, test)]
pub fn publication() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("fallback");
    let fb = JournaledFileFallback::open(dir.clone()).unwrap();
    let pid = std::process::id();
    let name = |n| dir.join(format!(".secrets.slot1.json.{pid}.0.{n}.tmp"));
    for n in 0..64 {
        fs::write(name(n), b"kept").unwrap();
    }
    let error = fb.write("key", Some("first")).unwrap_err();
    assert!(
        matches!(error, SecretStoreError::Io { message } if message == "unable to allocate unique temporary slot file")
    );
    assert_eq!(fb.read("key").unwrap(), None);
    for n in 0..64 {
        assert_eq!(fs::read(name(n)).unwrap(), b"kept");
    }

    let journal = dir.join("fallback.journal.jsonl");
    fs::create_dir(&journal).unwrap();
    let error = fb.write("key", Some("second")).unwrap_err();
    assert!(matches!(error, SecretStoreError::Io { .. }));
    assert_eq!(fb.read("key").unwrap().as_deref(), Some("second"));
    fs::remove_dir(journal).unwrap();
    fb.write("key", None).unwrap();
    assert_eq!(fb.read("key").unwrap(), None);
    let events = fb.read_journal().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].seq, 2);
}
