use exact_toolchain::{release::signature_hex, trust_publish::OriginCheckpoint, Refusal, Result};
use exact_trust::FreshnessPolicy;
use serde::Deserialize;
use serde_json::json;
mod driver;
use driver as xtc_publish;
mod generated;
mod check_record;
mod check_pages;
mod check_reader;
mod check_signer;
mod check_install;
mod check_staged;
mod check_held;
mod check_headlog;
mod check_durable;
mod check_trustledger;
use exact_toolchain::trust_publish;
mod backup_cases;
mod legs;
use std::collections::BTreeSet;
include!("legs_driver.rs");
mod live_stage;
mod receipts;
mod stage_cases;
#[allow(dead_code, unused_imports)]
mod xtc;
#[derive(Clone)]
struct Head {
    sequence: u64,
    target: String,
}
include!("reference.rs");

fn error(e: Refusal) -> (&'static str, String, Option<String>) {
    (e.code, e.reason, e.remedy)
}
fn sequence(n: u64, emit: bool) -> bool {
    let want = next_sequence(n).map_err(error);
    assert_eq!(want, driver::next(n).map_err(error));
    if emit {
        println!(
            "{}",
            json!(["sequence", n, want.as_ref().ok(), want.as_ref().err()])
        );
    }
    want.is_ok()
}
fn frame(bytes: &[u8], emit: bool) -> bool {
    let want = line(bytes).unwrap_or(0);
    assert_eq!(xtc::xtc_ledger_line(bytes).unwrap() as usize, want);
    if emit {
        println!("{}", json!(["line", bytes, want]));
    }
    want != 0
}
fn row(rows: usize, n: u64, a: &str, b: &str, emit: bool) -> bool {
    let head = Head {
        sequence: n,
        target: b.into(),
    };
    let heads = vec![
        Head {
            sequence: 0,
            target: a.into()
        };
        rows
    ];
    let want = accept(&heads, head);
    assert_eq!(
        xtc::xtc_ledger_accept(rows as u64, n, a.as_bytes(), b.as_bytes()).unwrap(),
        want
    );
    if emit {
        println!("{}", json!(["accept", rows, n, a, b, want]));
    }
    want
}
fn age(s: &str, emit: bool) -> bool {
    let want = parse_positive_canonical_u64(s, "age").map_err(error);
    assert_eq!(
        want.as_ref().copied().unwrap_or(0),
        xtc::xtc_publish_age(s.as_bytes()).unwrap()
    );
    if emit {
        println!(
            "{}",
            json!(["age", s, want.as_ref().ok(), want.as_ref().err()])
        );
    }
    want.is_ok()
}
fn freshness(s: &str, emit: bool) -> bool {
    let want = parse_freshness(s).map_err(error);
    assert_eq!(driver::freshness(s).map_err(error), want);
    let (tag, val) = match want.as_ref() {
        Ok(FreshnessPolicy::Automated { max_age_secs }) => (1, *max_age_secs),
        Ok(FreshnessPolicy::SignedHead { max_age_secs }) => (2, *max_age_secs),
        Err((_, s, _)) if s.starts_with("invalid automated") => (1, 0),
        Err((_, s, _)) if s.starts_with("invalid signed-head") => (2, 0),
        Err(_) => (0, 0),
    };
    if emit {
        println!("{}", json!(["freshness", s, tag, val, want.as_ref().err()]));
    }
    want.is_ok()
}
fn dispatch(args: &[String], emit: bool) -> bool {
    let want = action(args);
    assert_eq!(driver::action(args), want, "{args:?}");
    if emit {
        println!("{}", json!(["action", args, want]));
    }
    want != 0
}
fn checkpoint(v: [u64; 4], h: [u8; 3], stamp: bool) -> OriginCheckpoint {
    OriginCheckpoint {
        domain: "example".into(),
        channel: "stable".into(),
        root_version: v[0],
        root_sha256: [h[0]; 32],
        targets_seq: v[1],
        targets_sha256: [h[1]; 32],
        timestamp_seq_floor: v[2],
        timestamp_sha256: stamp.then_some([h[2]; 32]),
        time_floor: v[3],
    }
}
fn high(prev: &OriginCheckpoint, next: &OriginCheckpoint, emit: bool) -> bool {
    let want = floor(prev, next).map_err(error);
    assert_eq!(driver::floor(prev, next).map_err(error), want);
    if emit {
        let tag = match want.as_ref() {
            Ok(()) => 0,
            Err((_, s, _)) => {
                1 + [
                    "domain/channel",
                    "root_version rollback",
                    "root equivocation",
                    "targets_seq rollback",
                    "targets equivocation",
                    "timestamp_seq_floor rollback",
                    "timestamp equivocation",
                    "time_floor rollback",
                ]
                .iter()
                .position(|k| s.contains(k))
                .unwrap()
            }
        };
        let wire = |c: &OriginCheckpoint| {
            let mut hashes = Vec::from(c.root_sha256);
            hashes.extend(c.targets_sha256);
            if let Some(h) = c.timestamp_sha256 {
                hashes.extend(h);
            }
            json!([
                c.domain,
                c.channel,
                [
                    c.root_version,
                    c.targets_seq,
                    c.timestamp_seq_floor,
                    c.time_floor
                ],
                hashes
            ])
        };
        println!(
            "{}",
            json!(["floor", wire(prev), wire(next), tag, want.as_ref().err()])
        );
    }
    want.is_ok()
}
fn hex_check(s: &str, n: usize, emit: bool) -> bool {
    let want = hex(s, n);
    assert_eq!(xtc::xtc_qualify_hex(s.as_bytes(), n as u64).unwrap(), want);
    if emit {
        println!("{}", json!(["hex", s, n, want]));
    }
    want
}
fn command(c: &Command, emit: bool) -> bool {
    let want = execution(c);
    let artifact = c.execution == ExecutionKind::Artifacts;
    let digest = c.artifact_sha256.as_deref().unwrap_or("");
    assert_eq!(
        xtc::xtc_qualify_command(
            c.command.as_bytes(),
            c.status.as_bytes(),
            artifact,
            c.exit_code.is_some(),
            c.exit_code == Some(0),
            c.artifact_sha256.is_some(),
            digest.as_bytes()
        )
        .unwrap(),
        want
    );
    if emit {
        println!(
            "{}",
            json!([
                "command",
                c.command,
                c.status,
                artifact,
                c.exit_code,
                c.artifact_sha256,
                want
            ])
        );
    }
    want
}
fn backup(d: &str, c: &str, emit: bool) -> bool {
    let want = domain_channel_sha256(d, c);
    assert_eq!(driver::backup(d, c), want);
    if emit {
        println!("{}", json!(["backup", d, c, want]));
    }
    true
}
fn name(id: [u8; 16], emit: bool) -> bool {
    let want = stage(id);
    assert_eq!(driver::name(&id), want);
    if emit {
        println!("{}", json!(["name", id, want]));
    }
    true
}
fn bridge(now: u64, signed_at: u64, emit: bool) -> bool {
    let want = clock(now, signed_at);
    assert_eq!(xtc::xtc_publish_clock(now, signed_at).unwrap(), want);
    if emit {
        println!("{}", json!(["clock", now, signed_at, want]));
    }
    true
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("stage-control") {
        return stage_cases::control();
    }
    if std::env::args().nth(1).as_deref() == Some("live-stage") {
        return live_stage::run();
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated::run();
    }
    legs::fixed();
    for n in [0, 1, 2, 4294967295, 1 << 63, u64::MAX - 1, u64::MAX] {
        sequence(n, true);
    }
    for i in [0, 1, 2, 510, 511, 512, 513, 514] {
        let mut v = vec![b'X'; i];
        frame(&v, true);
        v.push(10);
        frame(&v, true);
        v.extend(b"x\n");
        frame(&v, true);
    }
    for rows in [0, 1, 9] {
        for n in [0, 1, 2, 10, u64::MAX] {
            for t in ["x", "xy", "xz", "xy\0"] {
                row(rows, n, "xy", t, true);
            }
        }
    }
    for s in [
        "",
        "0",
        "01",
        "00",
        "1",
        "2",
        "9",
        "86400",
        "18446744073709551615",
        "18446744073709551616",
        "-1",
        "+1",
        " 1",
        "2 ",
        "1\n",
        "1\0",
        "１",
        "1_0",
        "12a",
    ] {
        age(s, true);
        for prefix in ["automated:", "signed-head:", "signed-Head:", ""] {
            freshness(&format!("{prefix}{s}"), true);
        }
    }
    for flag in [
        "",
        "--trust-init",
        "--trust-rotate-root",
        "--repair-head",
        "--backup",
        "--withdraw",
        "--repair-head!",
        "--trust-bridge",
    ] {
        for n in 0..=11 {
            for i in [3, 4, 6, 12] {
                let mut args = vec![String::from("é"); n];
                if n > 0 {
                    args[0] = flag.into();
                }
                if i < n {
                    args[i] = "--trust-bridge".into();
                }
                if (i < n || i == 12) && (n > 0 || flag.is_empty()) {
                    dispatch(&args, true);
                }
            }
        }
    }
    for stamp in [false, true] {
        let old = checkpoint([5; 4], [1, 2, 3], stamp);
        for new_stamp in [false, true] {
            for cut in 0..=14 {
                let mut new = checkpoint([5; 4], [1, 2, 3], new_stamp);
                match cut {
                    0 => new.domain.push('x'),
                    1 => new.channel = "stable2".into(),
                    2 => new.domain = "eXample".into(),
                    3 => new.channel = "stablE".into(),
                    4 => new.root_version = 4,
                    5 => new.root_sha256[31] ^= 1,
                    6 => new.targets_seq = 4,
                    7 => new.targets_sha256[0] ^= 1,
                    8 => new.timestamp_seq_floor = 4,
                    9 => new.timestamp_sha256 = Some([4; 32]),
                    10 => new.time_floor = 4,
                    11 => new = checkpoint([6; 4], [4; 3], new_stamp),
                    12 => new = checkpoint([4; 4], [9; 3], new_stamp),
                    13 => new = checkpoint([5; 4], [9; 3], new_stamp),
                    _ => {}
                }
                high(&old, &new, true);
            }
        }
    }
    for s in [
        "", "09af", "/", "0", "9", ":", "\x60", "a", "f", "g", "F", "é",
    ] {
        hex_check(s, s.len(), true);
        hex_check(s, s.len() + 1, true);
    }
    for execution in [
        ExecutionKind::Artifacts,
        ExecutionKind::DeclaredBuild,
        ExecutionKind::Undeclared,
        ExecutionKind::Shell,
        ExecutionKind::PreviousCargo,
    ] {
        for exit_code in [None, Some(0), Some(1)] {
            for artifact_sha256 in [
                None,
                Some("a".repeat(64)),
                Some("A".repeat(64)),
                Some("0".repeat(63)),
            ] {
                let mut c = Command {
                    command: "cargo".into(),
                    units: vec![],
                    status: "passed".into(),
                    exit_code,
                    execution,
                    artifact_sha256,
                    capability_scope: String::new(),
                };
                if command(&c, true) {
                    for status in ["pass", "passed!", "failed"] {
                        c.status = status.into();
                        command(&c, true);
                    }
                    c.status = "passed".into();
                    c.command.clear();
                    command(&c, true);
                }
            }
        }
    }
    for d in [
        "",
        "example",
        "a\0b",
        "é",
        &"x".repeat(54),
        &"w".repeat(62),
        &"y".repeat(119),
    ] {
        for c in ["", "stable", "𐀀"] {
            backup(d, c, true);
        }
    }
    for i in 0..16u8 {
        name(std::array::from_fn(|j| i + 16 * j as u8), true);
    }
    for now in [0, 1, 5, u64::MAX] {
        for signed in [0, 1, 6, u64::MAX] {
            bridge(now, signed, true);
        }
    }
    for unix in [false, true] {
        for success in [false, true] {
            let mut buf = [0; 64];
            let tag = xtc::xtc_publish_main(unix, success, &mut buf).unwrap();
            let text = if unix { "" } else { UNSUPPORTED };
            let code = if unix && success { 0 } else { EXIT };
            assert_eq!(tag, code + 256 * text.len() as u32);
            assert_eq!(&buf[..text.len()], text.as_bytes());
            println!("{}", json!(["main", unix, success, code, text]));
        }
    }
    receipts::vectors();
    stage_cases::vectors();
    backup_cases::vectors();
}
