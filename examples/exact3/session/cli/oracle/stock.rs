use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_session::api;
use serde_json::json;
include!("private/close.rs");

fn main() {
    let capture =
        |unsaved, refused, unconfirmed, within_ms, unstored_replies, why: Option<&str>| {
            let left = api::Ended {
                unsaved,
                refused,
                unconfirmed,
                within_ms,
                unstored_replies,
                store_close: why.map(String::from),
                ..Default::default()
            };
            println!("{}", json!([left, not_saved(&left)]));
        };
    for (n, r, u, t) in include!("private/closed.rs") {
        capture(n, r, u, t, 0, None);
    }
    for (n, r, u, t, replies, why) in [
        (1, 0, 1, 1, 1, None),
        (1, 0, 0, 0, 2, Some("")),
        (0, 0, 0, 0, 0, Some("a\nb\0💡")),
        (0, 0, 0, 0, 1, None),
        (3, 1, 1, 999, 1, Some("x")),
        (6, 2, 2, 1000, 3, Some("disk")),
        (1, 0, 0, 1001, 0, None),
        (1, 0, 0, u64::MAX, 0, None),
        (usize::MAX, usize::MAX, 0, u64::MAX, usize::MAX, Some("Ω")),
        (usize::MAX, 0, 0, u64::MAX - 615, 0, None),
    ] {
        capture(n, r, u, t, replies, why);
    }
    let mut seed = 0x7f3b2fc4_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    for _ in 0..24 {
        let r = next() % 5;
        let u = next() % 6;
        capture(
            r + u + next() % 257,
            r,
            u,
            next() as u64,
            next() % 17,
            [None, Some("failed"), Some("断"), Some("")][next() % 4],
        );
    }
}
