use exact_toolchain::{release, Refusal, Result, Status, Update};
use exact_trust::TargetsMetadata;
use release::{signature_hex, ReleaseHead, ReleaseReceipt};
use serde_json::json;
use state::io;
mod app;
mod cache;
mod driver;
mod exchange;
mod generated;
mod state;
#[allow(dead_code, unused_imports)]
mod xtc;
include!("reference.rs");
fn receipt(
    old: u64,
    saved: &str,
    date: Option<u64>,
    seq: u64,
    signed: u64,
    hash: &str,
    emit: bool,
) -> bool {
    let r = ReleaseReceipt {
        sequence: seq,
        head_sha256: hash.into(),
        signed_at: signed,
    };
    let v = SavedReceipt {
        sequence: old,
        head_sha256: saved.into(),
        signed_at: date,
    };
    let expected = v.matches(&r);
    let tag = match &expected {
        Ok(b) => u32::from(*b),
        Err(e) => match e.code {
            "toolchain.receipt-invalid" => 2,
            "toolchain.head-stale" => 3,
            _ => panic!(),
        },
    };
    assert_eq!(tag, driver::receipt(old, saved, date, &r));
    if emit {
        println!(
            "{}",
            json!(["receipt", old, saved, date, seq, signed, hash, tag])
        );
    }
    expected.is_ok()
}
fn head_template(seq: u64, signed: u64, core: &str) -> ReleaseHead {
    ReleaseHead {
        sequence: seq,
        signed_at: signed,
        target: "darwin".into(),
        commit: "abcdef".into(),
        core_sha256: core.into(),
        record_sha256: String::new(),
        signature: String::new(),
    }
}
fn age(now: u64, signed: u64, current: bool, prior: &str, core: &str, emit: bool) -> bool {
    let r = ref_age(now, head_template(8, signed, core), current, prior.into())
        .ok()
        .map(|u| {
            (
                u.head_age_seconds,
                u.head_future_seconds,
                u.head_age_warning,
            )
        });
    assert_eq!(driver::age(now, signed, current, prior, core), r);
    if emit {
        println!("{}", json!(["age", now, signed, current, prior, core, r]));
    }
    r.is_some()
}
fn text(status: u32, previous: &str, tool: &str, age: u64, ahead: u64, warn: bool, emit: bool) {
    let u = Update {
        status: match status {
            0 => Status::Current,
            1 => Status::Available,
            2 => Status::Updated,
            _ => unreachable!(),
        },
        previous: previous.into(),
        toolchain: tool.into(),
        commit: String::new(),
        sequence: 9,
        head_age_seconds: age,
        head_future_seconds: ahead,
        head_age_warning: warn,
    };
    let expected = u.text();
    assert_eq!(driver::text(&u), expected);
    if emit {
        println!(
            "{}",
            json!(["text", status, previous, tool, age, ahead, warn, expected])
        );
    }
}
fn head(n: u64, h: [u8; 32], k: [u8; 32], fault: u32, at: usize, emit: bool) -> bool {
    let mut a = head_template(n, 5, &signature_hex(&k));
    a.record_sha256 = signature_hex(&h);
    let mut t = TargetsMetadata {
        domain: "".into(),
        channel: "".into(),
        sequence: n,
        issued_at: 0,
        expires_at: 0,
        target: a.target.clone(),
        commit: a.commit.clone(),
        manifest_sha256: h,
        manifest_bytes: 0,
        core_sha256: Some(k),
        qualification_sha256: None,
    };
    match fault {
        0 => {}
        1 => t.sequence ^= 1,
        2 => a.commit.push('x'),
        3 => t.target.push('y'),
        4 => a.commit = "abCdef".into(),
        5 => a.target = "Darwin".into(),
        6 => t.manifest_sha256[at % 32] ^= 1,
        7 => t.core_sha256.as_mut().unwrap()[at % 32] ^= 16,
        8 => t.core_sha256 = None,
        9 => a.record_sha256.truncate(63),
        10 => a.core_sha256.push('0'),
        11 => a.core_sha256.make_ascii_uppercase(),
        12 => a.record_sha256.make_ascii_uppercase(),
        _ => unreachable!(),
    }
    let err = |r: Result<()>| r.err().map(|e| (e.code, e.reason, e.remedy));
    let expected = err(exact_toolchain::trust_bridge::verify_head_against_targets(
        &a, &t,
    ));
    assert_eq!(err(driver::head(&a, &t)), expected);
    if emit {
        println!(
            "{}",
            json!([
                "head",
                n,
                t.sequence,
                a.commit,
                t.commit,
                a.target,
                t.target,
                a.record_sha256,
                t.manifest_sha256,
                a.core_sha256,
                t.core_sha256,
                expected
            ])
        );
    }
    expected.is_none()
}
fn main() {
    #[cfg(unix)]
    if std::env::args().nth(1).as_deref()==Some("live-load"){return state::live();}
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated::run();
    }
    state::fixed();
    state::load_vectors();
    exchange::fixed();
    let max = u64::MAX;
    let h = "09af".repeat(16);
    let diff = format!("{}e", &h[..63]);
    for old in [0, 1, 2, max] {
        for saved in [
            &h,
            h.get(..63).unwrap(),
            &diff,
            &h.to_uppercase(),
            &format!("{h}0"),
        ] {
            for date in [None, Some(0), Some(7)] {
                for seq in [0, old, old.saturating_add(1)] {
                    receipt(old, saved, date, seq, 7, &h, true);
                }
            }
        }
    }
    for c in [b'/', b':', b'\x60', b'g', b'0', b'9', b'a', b'f'] {
        let mut v = h.as_bytes().to_vec();
        v[63] = c;
        let saved = String::from_utf8(v).unwrap();
        receipt(5, &saved, Some(0), 5, 0, &saved, true);
    }
    for short in ["", &h[..63], &format!("{h}0")] {
        receipt(1, &h, Some(0), 1, 0, short, true);
    }
    for (a, b) in [
        (0, 0),
        (0, max),
        (max, 0),
        (max, max),
        (100, 101),
        (259199, 0),
        (259200, 0),
        (259201, 0),
    ] {
        for current in [true, false] {
            for prior in ["x", "xy", "y", ""] {
                age(a, b, current, prior, "x", true);
            }
        }
    }
    for status in 0..3 {
        for warn in [true, false] {
            for ahead in [0, 1, 299, 300, 301, max] {
                for age in [0, 259200, 259201, max] {
                    text(status, "sha256:old☂", "sha256:new", age, ahead, warn, true);
                }
            }
        }
    }
    text(1, "", "", 0, 0, false, true);
    for n in [0, 7, max] {
        for fault in 0..=12 {
            head(
                n,
                std::array::from_fn(|i| i as u8),
                [0xaf; 32],
                fault,
                n as usize,
                true,
            );
        }
    }
    for f in 0..32 {
        for id in [[1, 2, 1, 2], [0, 0, 0, 0], [3, 2, 1, 2], [1, 3, 1, 2]] {
            cache::trial(f, [2, 3, 4, 3], id, true);
        }
    }
    for lens in [
        [0; 4],
        [1, 0, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 1, 0],
        [0, 0, 0, 1],
    ] {
        for f in [0, 4, 25, 29] {
            cache::trial(f, lens, [max; 4], true);
        }
    }
}
