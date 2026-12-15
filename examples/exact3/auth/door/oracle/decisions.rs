// Rust-only private functions are included unchanged from the pinned source
// in this example. The production K build never reads this file.
use exact_auth_oauth::{AuthError, AuthOutcome};
use exact_engine_api::FailureKind;
use std::sync::atomic::{AtomicU8, Ordering::SeqCst};
include!("original.inc");

pub fn cases() {
    use AuthError::*;
    for error in [
        StorageBusy,
        Storage,
        StorageUnavailable,
        StorageIndeterminate,
        Locked,
        TokenHttp(401),
        TokenHttp(429),
        TokenHttp(503),
        InvalidGrant,
        StaleGeneration,
        NoPendingSignIn,
        InvalidTokenResponse,
        ExpiredToken,
    ] {
        let o = AuthOutcome::from(error);
        println!(
            "error\t{}\t{}\t{}\t{}\t{}",
            o.code,
            unstored(error),
            matches!(error, TokenHttp(_)),
            o.retryable,
            retryable(error)
        );
    }
    for state in 0..8 {
        let atom = AtomicU8::new(state);
        let old = spend(&atom);
        assert_eq!(old, state);
        println!(
            "spent\t{state}\t{}\t{}",
            atom.load(SeqCst),
            state & CANCELLED != 0
        );
    }
    for name in [
        "authorization",
        "AUTHORIZATION",
        "CooKIe",
        "CookiE ",
        "x",
        "",
        "Åuthorization",
    ] {
        for value in ["", "v", "\x01", "x\x01y"] {
            let answer = credentialed(&[(name.into(), value.into())]);
            println!(
                "classified\t{}\t{}\t{answer}",
                crate::hex(name.as_bytes()),
                crate::hex(value.as_bytes())
            );
        }
    }
    for (i, kind) in [
        FailureKind::Network,
        FailureKind::Timeout,
        FailureKind::Refused,
        FailureKind::Status,
        FailureKind::Decode,
    ]
    .into_iter()
    .enumerate()
    {
        println!("scrub\t{i}\t{}", crate::hex(scrubbed(kind).as_bytes()));
    }
}
