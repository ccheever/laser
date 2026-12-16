use exact_toolchain::{Status, Update};
use serde_json::json;

fn main() {
    for (index, status) in [Status::Current, Status::Available, Status::Updated]
        .into_iter()
        .enumerate()
    {
        for (age, ahead, warn) in [
            (0, 0, false),
            (259200, 0, false),
            (259201, 0, true),
            (0, 300, false),
            (0, 301, false),
            (0, u64::MAX, true),
            (u64::MAX, 0, true),
        ] {
            let u = Update {
                status,
                previous: "old-λ".into(),
                toolchain: "a\n\"b".into(),
                commit: "c\\d".into(),
                sequence: u64::MAX,
                head_age_seconds: age,
                head_future_seconds: ahead,
                head_age_warning: warn,
            };
            println!(
                "{}",
                json!([index, serde_json::to_string(&u).unwrap(), u.text()])
            );
        }
    }
}
