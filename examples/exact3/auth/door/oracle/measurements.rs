#[cfg(test)]
mod measurements {
    use std::sync::atomic::{AtomicU8, Ordering::SeqCst};
    use std::time::Duration;
    use std::path::{Path, PathBuf};
    use exact_origin_start::AccountDirectory;
    use exact_auth_oauth::{AuthError, AuthOutcome};

    // The same private bodies as the pinned reference and installed adapter.
    mod stock {
        use super::*;
        include!("reference.inc");
        pub(super) fn observe() -> (Duration, Duration, u8, bool, Option<PathBuf>) {
            let state = AtomicU8::new(1);
            spend(&state);
            (JOINED, RETRY, state.load(SeqCst), retryable(AuthError::TokenHttp(401)),
             account_kept_path(&std::env::current_dir().unwrap(), &"a".repeat(64)))
        }
    }
    include!("installed.inc");
    #[test]
    fn private_results_match_the_reference() {
        let expected = stock::observe();
        let state = AtomicU8::new(1);
        spend(&state);
        assert_eq!(state.load(SeqCst), expected.2, "spent state");
        assert_eq!(joined(), expected.0, "join interval");
        assert_eq!(retry_delay(), expected.1, "retry interval");
        assert_eq!(retryable(AuthError::TokenHttp(401)), expected.3, "retry classification");
        assert_eq!(account_kept_path(&std::env::current_dir().unwrap(), &"a".repeat(64)), expected.4, "kept path");
    }
}
