use super::*;

fn build(seq: u64, bytes: &[u8], core: &str) -> ReleaseHead {
    ReleaseHead {
        sequence: seq,
        commit: "d".repeat(40),
        target: "x86_64-unknown-linux-gnu".into(),
        signed_at: 0,
        signature: String::new(),
        record_sha256: exact_toolchain::digest(bytes),
        core_sha256: core.into(),
    }
}

pub fn trial(index: usize, variant: usize, seed: u64, emit: bool) -> bool {
    let core = format!("{seed:064x}");
    let bytes = serde_json::to_vec(&json!({
        "commit": "d".repeat(40),
        "target": "x86_64-unknown-linux-gnu",
        "hash": core,
        "parts": {},
        "archive_bytes": 12345
    }))
    .unwrap();
    let mut heads: Vec<_> = (1..=index + 1)
        .map(|i| build(i as u64, &bytes, &core))
        .collect();
    let last = &mut heads[index];
    let mut record = bytes.clone();
    match variant {
        0 => {}
        1 => last.sequence = 0,
        2 => last.sequence = u64::MAX,
        3 => last.sequence += 1,
        4 => last.record_sha256.clear(),
        5 => last.record_sha256.make_ascii_uppercase(),
        6 => record.push(b' '),
        7 => last.core_sha256.truncate(63),
        8 => last.core_sha256.push('0'),
        9 => last.core_sha256.replace_range(..1, "1"),
        10 => last.core_sha256.replace_range(63.., "G"),
        11 => last.record_sha256 = "f".repeat(64),
        12 => {
            last.sequence = 0;
            last.record_sha256.clear();
        }
        13 => {
            last.record_sha256.clear();
            last.core_sha256.clear();
        }
        14 => record.clear(),
        15 => {
            record.clear();
            last.record_sha256 = exact_toolchain::digest(&record);
        }
        16 => {}
        17 => last.target.clear(),
        18 => last.record_sha256.truncate(63),
        _ => unreachable!(),
    }
    let head = &heads[index];
    let read = |h: &ReleaseHead| {
        if !std::ptr::eq(head, h) {
            Ok(bytes.clone())
        } else if variant == 16 {
            Err(refuse("test.read", "callback failure"))
        } else {
            Ok(record.clone())
        }
    };
    let mut calls = Vec::new();
    let expected = catalog::derive_rows(&heads, |h| {
        calls.push(h.sequence);
        read(h)
    })
    .map(|rows| (rows[index].core_sha256.clone(), rows[index].core_bytes))
    .map_err(error);
    let mut observed = Vec::new();
    let actual = heads
        .iter()
        .enumerate()
        .map(|(i, h)| {
            driver::checked(i, h, &mut |h| {
                observed.push(h.sequence);
                read(h)
            })
        })
        .collect::<Result<Vec<_>>>()
        .map(|rows| (rows[index].core_hash().to_owned(), rows[index].core_bytes()))
        .map_err(error);
    assert_eq!(expected, actual, "variant {variant}");
    assert_eq!(calls, observed);
    if emit {
        // A failed callback or parse ends the Rust call without a completion to K.
        let parsed = release::CommitRecord::parse(&record, &head.commit, Some(&head.target));
        let parse_requested = calls.len() > index
            && variant != 16
            && exact_toolchain::digest(&record) == head.record_sha256;
        let response = if parse_requested {
            parsed.as_ref().ok().map(|r| r.core_hash())
        } else {
            None
        };
        println!(
            "{}",
            json!([
                "derive",
                index,
                head.sequence,
                head.record_sha256,
                head.core_sha256,
                calls,
                (variant != 16).then_some(&record),
                parse_requested,
                response,
                expected.as_ref().err()
            ])
        );
    }
    expected.is_ok()
}

pub fn fixed() {
    for index in [0, 1, 9] {
        for variant in 0..=18 {
            assert_eq!(trial(index, variant, 0xa36f, true), variant == 0);
        }
    }
}
