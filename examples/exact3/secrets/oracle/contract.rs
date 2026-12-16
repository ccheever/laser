// Public projections absent from the upstream test inventory.
use exact_secrets::*;
use std::time::{Duration, Instant};

#[test]
fn error_and_wait() {
    let bad = check_app_name(".internal").unwrap_err();
    assert_eq!(bad.prefix(), "secret EINVAL: ");
    assert_eq!(bad.to_string(), "secret EINVAL: choose a name without a leading period");
    let e = SecretError::from(std::io::Error::from(std::io::ErrorKind::InvalidData));
    assert!(matches!(e,SecretError::InvalidData(_)));
    let mut count = 0;
    let start = Instant::now();
    let answer = wait_for_lease(start+Duration::from_secs(30),||{
        count+=1;
        Ok((count==5).then_some(42))
    }).unwrap();
    assert_eq!(answer,42);
    assert!(start.elapsed() >= Duration::from_millis(40));
    assert!(verify_android_backup_exclusion("<!--").unwrap_err().to_string().contains("unterminated"));
}

#[test]
fn public_oauth_constructor() {
    let tmp = tempfile::tempdir().unwrap();
    let backend = LoggedFileBackend::new(tmp.path().join("secrets"), Default::default());
    let store = backend.oauth_store();
    if cfg!(any(windows, target_vendor = "apple", target_os = "android")) {
        assert!(matches!(store, Err(SecretError::Unavailable(_))));
    } else {
        store.unwrap();
    }
}
