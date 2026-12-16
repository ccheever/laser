use catalog::VerifiedCatalog;
use cohort::{CatalogReleasePin, CatalogReleaseStatus};
use exact_toolchain::{catalog, cohort, release, Refusal, Result};
use exact_trust::CLOCK_SKEW_SECS;
use release::ReleaseHead;
use serde_json::json;
mod anchor;
mod derive;
mod driver;
use anchor::{local, trust_state};
mod generated;
mod verified;
#[allow(dead_code, unused_imports)]
mod xtc;
struct RootMetadata {
    max_targets_validity: u64,
}
include!("reference.rs");

fn error(e: Refusal) -> (&'static str, String, Option<String>) {
    (e.code, e.reason, e.remedy)
}
fn number(raw: &str, emit: bool) -> bool {
    let expected = parse_u64_strict(raw, "sequence").map_err(error);
    assert_eq!(driver::number(raw, "sequence").map_err(error), expected);
    if emit {
        println!(
            "{}",
            json!([
                "number",
                raw,
                expected.as_ref().ok(),
                expected.as_ref().err()
            ])
        );
    }
    expected.is_ok()
}
fn digest(raw: &str, emit: bool) -> bool {
    let expected = decode_sha256(raw, "pin").map_err(error);
    assert_eq!(driver::digest(raw, "pin").map_err(error), expected);
    if emit {
        println!(
            "{}",
            json!([
                "digest",
                raw,
                expected.as_ref().ok(),
                expected.as_ref().err()
            ])
        );
    }
    expected.is_ok()
}
fn validity(a: u64, b: u64, w: u64, now: Option<u64>, emit: bool) -> bool {
    let root = RootMetadata {
        max_targets_validity: w,
    };
    let r = check_validity(a, b, &root, now).map_err(error);
    assert_eq!(driver::validity(a, b, w, now).map_err(error), r);
    if emit {
        println!("{}", json!(["validity", a, b, w, now, r.as_ref().err()]));
    }
    r.is_ok()
}
fn withdraw(commits: &[&str], emit: bool) -> bool {
    let heads: Vec<_> = commits
        .iter()
        .enumerate()
        .map(|(i, &s)| ReleaseHead {
            sequence: i as u64 + 1,
            commit: s.to_owned(),
            target: String::new(),
            signed_at: 0,
            signature: String::new(),
            record_sha256: String::new(),
            core_sha256: String::new(),
        })
        .collect();
    let v = reference_status(&heads);
    assert_eq!(driver::statuses(&heads), v, "{commits:?}");
    if emit {
        let flags: Vec<_> = v
            .iter()
            .map(|s| u8::from(*s == CatalogReleaseStatus::Withdrawn))
            .collect();
        println!("{}", json!(["withdraw", commits, flags]));
    }
    v.iter().all(|s| *s == CatalogReleaseStatus::Active)
}
fn text(n: u64, pages: usize, more: bool, rows: &[(&str, Option<&str>, &str, bool)], emit: bool) {
    let releases = rows
        .iter()
        .enumerate()
        .map(|(i, &(name, v, core, w))| CatalogReleasePin {
            sequence: n.wrapping_sub(i as u64),
            signed_at: 0,
            commit: name.into(),
            version: v.map(str::to_owned),
            record_sha256: String::new(),
            core_sha256: core.into(),
            core_bytes: 0,
            parts: Default::default(),
            status: if w {
                CatalogReleaseStatus::Withdrawn
            } else {
                CatalogReleaseStatus::Active
            },
        })
        .collect();
    let c = VerifiedCatalog {
        domain: "δom".into(),
        channel: "stable".into(),
        target: "darwin".into(),
        root_version: 7,
        head_sequence: n,
        head_targets_sha256: String::new(),
        issued_at: 0,
        expires_at: 0,
        pages_fetched: pages,
        has_more_pages: more,
        releases,
    };
    let expected = c.text();
    assert_eq!(driver::text(&c), expected);
    if emit {
        println!(
            "{}",
            json!(["text", n, pages, more, c.domain, c.channel, c.target, rows, expected])
        );
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated::run();
    }
    anchor::fixed();
    derive::fixed();
    for n in 0..=5 {
        for pattern in 0..3usize.pow(n) {
            let commits: Vec<_> = (0..n)
                .map(|j| ["a", "aa", ""][(pattern / 3usize.pow(j)) % 3])
                .collect();
            withdraw(&commits, true);
        }
    }
    for xs in [
        vec!["a", "b", "c", "b", "a", "c", "x"],
        vec!["λ", "☀", "λ", "δ", "💭", "δ"],
        vec!["abc"; 65],
        vec!["a", "b", "i"], // a and i start in the same slot
        vec!["i", "a", "a", "i"],
        vec!["a", "b", "a", "c", "a"],
        vec!["a", "b", "a", "d", "c", "d"],
        vec!["a", "a", "a", "a", "b", "a"],
        vec!["a", "q", "a", "q", "A", "q", "A", "a"],
        vec!["a", "\0", "a\0", "a", "\0"],
    ] {
        withdraw(&xs, true);
    }
    let mut aliases = Vec::new();
    for i in 0u32.. {
        let key = format!("commit-{i}");
        let h = key
            .bytes()
            .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
        if h & 127 == 127 {
            aliases.push(key);
        }
        if aliases.len() == 32 {
            break;
        }
    }
    let mut colliding: Vec<_> = aliases.iter().map(String::as_str).collect();
    colliding.extend(aliases.iter().rev().map(String::as_str));
    withdraw(&colliding, true);
    let distinct: Vec<_> = (0..4096).map(|n| format!("{n:040x}")).collect();
    let mut history: Vec<_> = distinct.iter().map(String::as_str).collect();
    withdraw(&history, false);
    history.extend(distinct.iter().step_by(17).map(String::as_str));
    withdraw(&history, false);
    let max = u64::MAX;
    for (a, b) in [
        (0, 0),
        (4, 3),
        (0, 1),
        (0, max),
        (700, 801),
        (max - 2, max),
        (max - 305, max - 301),
    ] {
        for w in [0, b.saturating_sub(a), max] {
            for now in [
                None,
                Some(0),
                Some(a.saturating_sub(301)),
                Some(a.saturating_sub(300)),
                Some(b.saturating_add(300)),
                Some(b.saturating_add(301)),
                Some(max),
            ] {
                validity(a, b, w, now, true);
            }
        }
    }
    for s in [
        "",
        "0",
        "1",
        "00",
        "01",
        "10",
        "+1",
        "+0",
        "-0",
        " 12",
        "22 ",
        "12\n",
        "0x10",
        "44.00",
        "١",
        "18446744073709551614",
        "18446744073709551615",
        "18446744073709551616",
    ] {
        number(s, true);
    }
    let hash = release::signature_hex(&std::array::from_fn::<u8, 32, _>(|i| i as u8));
    for s in [
        "",
        &hash,
        &hash[..63],
        &format!("{hash}0"),
        &hash.to_uppercase(),
        &"0".repeat(64),
        &"f".repeat(64),
        &"g".repeat(64),
        &"é".repeat(32),
    ] {
        digest(s, true);
    }
    for n in [0, 7, max] {
        for more in [true, false] {
            text(n, 3, more, &[], true);
            for s in [
                "",
                "ü",
                "😀😀😀😀😀😀😀😀😀😀😀😀λ",
                "abcdefghijkl",
                "ABCDEFGHIJKLM",
                "0123456789λ🦀Z",
                "a\u{301}1234567890z",
            ] {
                text(
                    n,
                    usize::MAX,
                    more,
                    &[
                        (s, None, "foo", false),
                        ("bar", Some(""), s, true),
                        (s, Some("1.0.0"), s, true),
                    ],
                    true,
                );
            }
        }
    }
}
