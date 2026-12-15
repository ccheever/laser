use exact_toolchain::{
    trust_publish::{self as trust_publish, OriginCheckpoint},
    Refusal, Result,
};
use serde_json::{json, Value};
mod auth;
mod driver;
mod generated;
#[allow(dead_code, unused_imports)]
mod xtc;

const HEADER: &str = "exact-trust-v1-origin:active";
fn fixture() -> OriginCheckpoint {
    OriginCheckpoint {
        domain: "alpha".into(),
        channel: "stable".into(),
        root_version: 3,
        root_sha256: [0x10; 32],
        targets_seq: 91,
        targets_sha256: [0xef; 32],
        timestamp_seq_floor: 33,
        timestamp_sha256: Some([0xab; 32]),
        time_floor: 42,
    }
}
fn row(c: &OriginCheckpoint) -> Value {
    json!([
        c.domain,
        c.channel,
        c.root_version,
        c.root_sha256,
        c.targets_seq,
        c.targets_sha256,
        c.timestamp_seq_floor,
        c.timestamp_sha256,
        c.time_floor
    ])
}
fn format(header: &str, c: &OriginCheckpoint, emit: bool) -> String {
    let expected = trust_publish::format_checkpoint_payload(header, c);
    assert_eq!(driver::format(header, c), expected);
    if emit {
        println!("{}", json!(["format", header, row(c), expected]));
    }
    expected
}
fn check(header: &str, s: &[u8], emit: bool) -> bool {
    let expected = trust_publish::parse_checkpoint_with_header(s, header);
    let actual = driver::parse(s, header);
    let result = match (expected, actual) {
        (Ok((p, a, k)), Ok((q, b, l))) => {
            assert_eq!((p, &a, &k), (q, &b, &l));
            assert_eq!(p.as_ptr(), s.as_ptr());
            assert_eq!(q.as_ptr(), s.as_ptr());
            if !emit {
                return true;
            }
            let signatures = k
                .into_iter()
                .map(|(id, sig)| json!([id, sig.as_slice()]))
                .collect::<Vec<_>>();
            json!([p.len(), row(&a), signatures])
        }
        (Err(e), Err(f)) => {
            assert_eq!(
                (e.code, &e.reason, &e.remedy),
                (f.code, &f.reason, &f.remedy)
            );
            assert_eq!(e.code, "toolchain.trust-refused");
            assert_eq!(e.remedy, None);
            if !emit {
                return false;
            }
            json!(e.reason)
        }
        (a, b) => panic!("different checkpoint results: {a:?}, {b:?}"),
    };
    let raw = if s.len() > 8192 {
        assert!(s.iter().all(|&x| x == s[0]));
        json!([s[0], s.len()])
    } else {
        json!(exact_toolchain::release::signature_hex(s))
    };
    println!("{}", json!(["parse", header, raw, result]));
    result.is_array()
}

fn line(a: u8, b: u8) -> String {
    format!(
        "sig {} {}",
        format!("{a:02x}").repeat(32),
        format!("{b:02x}").repeat(64)
    )
}
fn fixed() {
    signed_case();
    let base = fixture();
    let payload = format(HEADER, &base, true);
    let signature = line(1, 2);
    let doc = format!("{payload}\n---\n{signature}");
    let altered = |s: &str| {
        check(HEADER, s.as_bytes(), true);
    };
    for c in [
        OriginCheckpoint {
            timestamp_sha256: None,
            ..fixture()
        },
        OriginCheckpoint {
            domain: "mañana \u{1f680}".into(),
            channel: "beta é".into(),
            ..fixture()
        },
        OriginCheckpoint {
            domain: "a\0b".into(),
            channel: "  ".into(),
            ..fixture()
        },
        OriginCheckpoint {
            root_version: 0,
            targets_seq: 0,
            timestamp_seq_floor: 0,
            time_floor: 0,
            ..fixture()
        },
        OriginCheckpoint {
            root_version: u64::MAX,
            targets_seq: u64::MAX,
            timestamp_seq_floor: u64::MAX,
            time_floor: u64::MAX,
            ..fixture()
        },
        OriginCheckpoint {
            domain: "".into(),
            ..fixture()
        },
        OriginCheckpoint {
            channel: "\n".into(),
            ..fixture()
        },
    ] {
        let p = format(HEADER, &c, true);
        altered(&format!("{p}\n---\n{signature}\n"));
    }
    for h in ["", "exact-trust-v1-signer", "a b", "é", HEADER] {
        let p = format(h, &base, true);
        let text = format!("{p}\n---\n{signature}\n");
        check(h, text.as_bytes(), true);
        check("bad", text.as_bytes(), true);
    }
    for s in ["", "---\n", "\n---\n", &payload, &doc] {
        altered(s);
    }
    for t in [
        vec![0xff],
        vec![b'x'; 65535],
        vec![0xff; 65536],
        vec![b'x'; 65536],
        vec![0xff; 65537],
        vec![b'x'; 65537],
    ] {
        check(HEADER, &t, true);
    }
    let mut bad = doc.as_bytes().to_vec();
    bad.push(0xfe);
    check(HEADER, &bad, true);
    altered(&doc.replace('\n', "\r\n"));
    altered(&doc.replace("\n---\n", "\n---\n---\n"));
    altered(&doc.replacen("domain ", "extra value\ndomain ", 1));
    altered(&doc.replace("\nchannel stable", ""));
    for (i, item) in payload.lines().enumerate().skip(1) {
        let (key, v) = item.split_once(' ').unwrap();
        for replacement in [
            key.to_owned(),
            format!("{key} "),
            format!("other {v}"),
            format!("{key}\t{v}"),
        ] {
            altered(&doc.replacen(item, &replacement, 1));
        }
        let malformed = if i >= 3 && i % 2 == 1 {
            vec![
                "00",
                "01",
                "0a",
                "-1",
                "+1",
                " 2",
                "2 ",
                "12.5",
                "18446744073709551616",
                "000000000000000000000000",
            ]
        } else if i >= 4 {
            vec!["none", "None", "00", " ", "zz", "0"]
        } else {
            vec![" other", "É", "x\ry"]
        };
        for field in malformed {
            altered(&doc.replacen(item, &format!("{key} {field}"), 1));
        }
        if i >= 4 && i % 2 == 0 {
            for suffix in [
                "AG", "GA", "AA", "A0", "0A", "F0", "0F", "0C", "C0", "zz", "0!", "!0",
            ] {
                altered(&doc.replacen(item, &format!("{key} {}{suffix}", "00".repeat(31)), 1));
            }
        }
    }
    for n in [1usize, 2, 15, 16, 17] {
        let block = (0..n)
            .map(|i| line(i as u8, 255 - i as u8))
            .collect::<Vec<_>>()
            .join("\n");
        for tail in ["", "\n", "\n\n"] {
            altered(&format!("{payload}\n---\n{block}{tail}"));
        }
    }
    for sig in [
        "",
        "\n",
        "sig",
        "sig ",
        "sig  ",
        "sig 01",
        "sig 0 00",
        "sig   c",
        "sig\tabcd",
        "bad",
    ] {
        altered(&format!("{payload}\n---\n{sig}"));
    }
    for s in [
        signature.to_uppercase(),
        format!("sig {} {}", "ab".repeat(32), "AA".repeat(64)),
        format!("sig {} {}", "AB".repeat(32), "00".repeat(64)),
        format!("{signature}x"),
        signature.replace("02", "gg"),
        signature.replace("01", "xx"),
        format!("{signature}\n{signature}"),
    ] {
        altered(&format!("{payload}\n---\n{s}"));
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("generated") {
        generated::run();
        auth::generated();
    } else {
        fixed();
        auth::fixed();
    }
}

// Same policy and release inputs as confined_and_http. Fixed fixture
// seeds replace its random keys so the bytes are reproducible.
fn signed_case() {
    use exact_toolchain::{trust_publish::*, ReleaseHead};
    use exact_trust::FreshnessPolicy;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let key = |v: u8| Ed25519KeyPair::from_seed_unchecked(&[v; 32]).unwrap();
    let public = |k: &Ed25519KeyPair| -> [u8; 32] { k.public_key().as_ref().try_into().unwrap() };
    let (r, t, ts) = (key(11), key(19), key(23));
    let now = 1_780_000_000;
    let root = init_root(
        "exact.toolchain",
        "stable",
        FreshnessPolicy::Automated {
            max_age_secs: 86_400,
        },
        30 * 86_400,
        now,
        now + 365 * 86_400,
        &[&r],
        &[public(&t)],
        &[public(&ts)],
        1,
        1,
        1,
    )
    .unwrap();
    let head = ReleaseHead {
        sequence: 1,
        signed_at: now,
        target: "aarch64-apple-darwin".into(),
        commit: "a".repeat(40),
        record_sha256: "b".repeat(64),
        core_sha256: "c".repeat(64),
        signature: "0".repeat(128),
    };
    let (targets, stamp) = sign_targets_and_timestamp(
        &root,
        &head,
        512,
        Some(&"d".repeat(64)),
        1,
        now,
        &[&t],
        &[&ts],
    )
    .unwrap();
    let cp = sign_origin_checkpoint(&root, &targets, stamp.as_deref(), 0, 0, &[&t]).unwrap();
    assert!(check(HEADER, &cp, true));
    auth::origin(
        &exact_trust::parse_root(&root).unwrap().1,
        exact_trust::sha256_bytes(&root),
        &cp,
    );
    let (payload, row, _) = parse_checkpoint_with_header(&cp, HEADER).unwrap();
    assert_eq!(format(HEADER, &row, true), payload);
}
