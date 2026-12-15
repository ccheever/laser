use exact_pkg_background::*;
use serde_json::json;

fn main() {
    let mut seed = 0xc0ffee_u64;
    for (id, ms) in [
        ("overflow", 1 << 63),
        ("", 0),
        (" ", 15000),
        ("\u{2000}\u{85}\t", u64::MAX),
        ("\u{200b}", 15000),
        ("x", 0),
        ("x", 14999),
        ("x", 15000),
        ("x", 15001),
        ("x", i64::MAX as u64),
        ("x", u64::MAX),
        ("notes-sync", 30000),
    ]
    .into_iter()
    .chain((0..12).map(|_| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ("🌕", seed)
    })) {
        let reg = SyncRegistration {
            task_id: id.into(),
            min_interval_ms: ms,
            constraints: TaskConstraints {
                unmetered: false,
                charging: false,
                discretionary: false,
            },
        };
        let msg = match validate_sync_registration(&reg) {
            Ok(()) => String::new(),
            Err(BackgroundError::InvalidConstraint(msg)) => msg,
            other => panic!("{other:?}"),
        };
        println!("{}", json!(["validate", id, ms, msg]));
    }
}
