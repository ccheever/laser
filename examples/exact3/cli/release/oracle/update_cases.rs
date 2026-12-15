#![allow(dead_code, unused_imports)]
use exact_op::{Arg, Request};
use serde_json::{json, Value};
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
mod update;
mod providers {
    pub use exact_toolchain::Refusal;
    use serde_json::{json, Value};
    use std::cell::{Cell, RefCell};
    use std::path::Path;
    thread_local! {
        pub static MODE:Cell<usize>=Cell::new(0);
        pub static TRACE:RefCell<Value>=RefCell::new(Value::Null);
    }
    pub fn ask(op: Value) -> Result<bool, Refusal> {
        TRACE.with(|t| assert!(t.replace(op).is_null(), "repeated effect"));
        use Refusal as R;
        let r = match MODE.get() {
            0 => return Ok(false),
            1 => return Ok(true),
            2 => R::new("unknown", "bad"),
            3 => R::with_remedy("vendor.custom", "α", "repair!"),
            4 => R::new("cli.unknown-verb", "unknown"),
            5 => R::with_remedy("cli.unexpected-argument", "bad argument", "check"),
            6 => R::with_remedy("toolchain.durability-uncertain", "interrupted", ""),
            7 => R::new("toolchain.app-cleanup-pending", "cleanup"),
            8 => R::new("toolchain.app-saved", "saved"),
            9 => R::with_remedy("cli.missing-verb", "🦀".repeat(230), "fix"),
            10 => R::new("", ""),
            _ => unreachable!(),
        };
        TRACE.with(|t| {
            let mut v = t.borrow_mut();
            v["error"] = json!([r.code, r.reason, r.remedy]);
        });
        Err(r)
    }
    pub fn update(
        cwd: &Path,
        origin: &Path,
        check: bool,
    ) -> Result<exact_toolchain::Update, Refusal> {
        let age = ask(json!({"update":[cwd,origin,check]}))?;
        Ok(exact_toolchain::Update {
            status: exact_toolchain::Status::Current,
            previous: "old".into(),
            toolchain: "new".into(),
            commit: "c".into(),
            sequence: 77,
            head_age_seconds: 3,
            head_future_seconds: 0,
            head_age_warning: age,
        })
    }
    pub mod catalog {
        use super::*;
        use exact_toolchain::catalog::VerifiedCatalog;
        pub fn list_releases(
            origin: &Path,
            anchor: &Path,
            pages: bool,
            write: bool,
        ) -> Result<VerifiedCatalog, Refusal> {
            ask(json!({"catalog":[origin,anchor,pages,write]}))?;
            Ok(VerifiedCatalog {
                domain: "domain".into(),
                channel: "channel".into(),
                target: "apple".into(),
                root_version: 2,
                head_sequence: 4,
                head_targets_sha256: "sha".into(),
                issued_at: 7,
                expires_at: 42,
                pages_fetched: 1,
                has_more_pages: false,
                releases: vec![],
            })
        }
    }
}
fn prepare(mask: usize, mode: usize) -> Request {
    providers::MODE.set(mode);
    for (bit, key, value) in [
        (16, "EXACT_TOOLCHAIN_TRUST_ROOT", "environment"),
        (32, "EXACT_TOOLCHAIN_ORIGIN", "origin"),
    ] {
        if mask & bit != 0 {
            std::env::set_var(key, value);
        } else if mask & 1 != 0 {
            std::env::remove_var(key);
        } else {
            std::env::set_var(key, "");
        }
    }
    Request {
        verb: "update",
        target: None,
        host: None,
        flags: [
            ("check", mask & 1 != 0),
            ("releases", mask & 2 != 0),
            ("all-pages", mask & 4 != 0),
        ]
        .into(),
        args: [(
            "trust-root",
            (mask & 8 != 0).then(|| Arg::Path("root.1.txt".into())),
        )]
        .into(),
        argv: vec![],
        cwd: "work".into(),
    }
}
fn main() {
    let inputs: Vec<_> = (0..64)
        .map(|m| (m, 0))
        .chain((1..=10).flat_map(|mode| [32, 33, 35, 63].map(|mask| (mask, mode))))
        .collect();
    if let Some(task) = std::env::args().nth(1) {
        let mut count = 0;
        let mut total = 0;
        for (mask, mode) in inputs {
            if (task == "flags") != (mask < 32) {
                continue;
            }
            let req = prepare(mask, mode);
            let start = std::time::Instant::now();
            for _ in 0..128 {
                std::hint::black_box(update::run(std::hint::black_box(&req)));
                providers::TRACE.with(|t| t.take());
                count += 1;
            }
            total += start.elapsed().as_nanos();
        }
        println!("{total} {count}");
        return;
    }
    for (mask, mode) in inputs {
        let o = update::run(&prepare(mask, mode));
        let trace = providers::TRACE.with(|t| t.take());
        println!(
            "{}",
            json!([
                mask,
                mode,
                trace,
                o.result,
                o.text,
                o.findings,
                o.next,
                o.artifacts
            ])
        )
    }
}
