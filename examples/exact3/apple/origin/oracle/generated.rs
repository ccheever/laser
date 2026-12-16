// Link the original session dependency for location parsing. Run separately
// from the three-arm vectors so the Rust oracle has no effect on K output.
use std::borrow::Cow;
#[path = "abi/ao.rs"]
mod k;
mod window;

fn main() {
    for split in 1..=3 {
        for seq in [
            "🌍".as_bytes(),
            b"\xf0\x9f\x8cX",
            b"\xe2\x98",
            b"\xe0\x80\xff",
        ] {
            let mut raw = vec![b'x'; window::WINDOW - split];
            raw.extend_from_slice(seq);
            assert_eq!(
                window::encode(&raw, false, window::WINDOW),
                String::from_utf8_lossy(&raw).as_bytes()
            );
        }
    }
    let mut seed = 0xbadecafeu32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let schemes = [
        "http:",
        "HTTPS:",
        "exact3://",
        "a:b:",
        "X:/",
        "/",
        "a/b:",
        "",
        ":",
        "x:",
        "HttP:",
        "hTtPs:",
        "x.y-z:",
    ];
    let parts = [
        "", "/", "a", "?#", "?a=b", "%2e", ".", "..", "#a", "é", "筆", " ", "\r\n", "\\x", "\0",
        "a/b", ":", "%a9", "//", "a=b&c=d",
    ];
    let mut scratch = [0u32; 4096];
    let mut dst = [0u8; 512];
    let mut raw = Vec::new();
    let mut checked = 0;
    let mut rewritten = 0;
    let mut invalid = 0;
    for index in 0..1_000_000 {
        raw.clear();
        raw.extend_from_slice(schemes[random() as usize % schemes.len()].as_bytes());
        for _ in 0..random() % 10 {
            raw.extend_from_slice(parts[random() as usize % parts.len()].as_bytes());
        }
        let url = std::str::from_utf8(&raw).unwrap();
        let app = schemes[index % schemes.len()];
        let key = exact_store_file_host::collection_partition(app, url);
        for upper in [false, true] {
            let half = k::ao_partition(app.as_bytes(), &raw, upper).unwrap();
            assert_eq!(
                half,
                (key >> if upper { 64 } else { 0 }) as u64,
                "{index}: {url:?}"
            );
        }
        let expected = exact_apple_session::strip_app_scheme(url);
        let strip = k::ao_scheme(&raw).unwrap();
        assert_eq!(strip, matches!(expected, Cow::Owned(_)), "{index}: {url:?}");
        if strip {
            let n = k::ea_location_of(&raw, &mut scratch, &mut dst).unwrap();
            assert!(n >= 0, "{index}: {url:?}");
            assert_eq!(&dst[..n as usize], expected.as_bytes(), "{index}: {url:?}");
            rewritten += 1;
        }
        let limit = 4 + index % 20;
        let need = k::ao_message(&raw, &mut dst).unwrap();
        let c = url.replace('\0', "�") + "\0";
        assert_eq!(&dst[..need as usize], c.as_bytes(), "{index}: {url:?}");
        assert_eq!(
            window::encode(&raw, true, limit),
            c.as_bytes(),
            "{index} {limit} {raw:?}"
        );
        let pos = random() as usize % (raw.len() + 1);
        raw.insert(pos, index as u8);
        assert_eq!(
            window::encode(&raw, false, limit),
            String::from_utf8_lossy(&raw).as_bytes(),
            "{index} {limit} {raw:?}"
        );
        let path = k::ao_path(&raw, &mut dst).unwrap();
        assert_eq!(
            &dst[..path as usize],
            String::from_utf8_lossy(&raw).as_bytes(),
            "{index}: {raw:?}"
        );
        let word = std::str::from_utf8(&raw)
            .map(|_| raw.len() as u64)
            .unwrap_or_else(|e| {
                invalid += 1;
                e.valid_up_to() as u64 | (e.error_len().unwrap_or(0) as u64) << 32
            });
        assert_eq!(k::ao_read(&raw).unwrap(), word, "{index}: {raw:?}");
        if let Err(error) = std::str::from_utf8(&raw) {
            let expected = format!("{error}; supply UTF-8");
            let n = k::ao_diagnostic(7, word, b"", b"", &mut dst).unwrap();
            assert_eq!(&dst[..n as usize], expected.as_bytes(), "{index}: {raw:?}");
        }
        let start = random() as usize % (raw.len() + 2);
        let n = random() as usize % (raw.len() + 1);
        let ok = raw
            .get(start..start + n)
            .is_some_and(|b| std::str::from_utf8(b).is_ok());
        assert_eq!(
            k::ao_image(
                raw.get(start..).and_then(|b| b.get(..n)).unwrap_or_default(),
                raw.len() as u64,
                start as u32,
                n as u32,
            ).unwrap(),
            ok,
            "{index}: {raw:?} {start} {n}"
        );
        checked += 1;
    }
    println!(
        "{checked} {rewritten} {invalid} {} {} {}",
        floats(),
        diagnostics(),
        registers()
    );
}

// Exercise Debug escaping over the entire Rust scalar domain, including
// combining marks after an ordinary letter and unprintable code points.
fn diagnostics() -> usize {
    let mut buf = [0; 256];
    for &v in exact_engine_api::Verdict::ALL {
        let n = k::ao_diagnostic(14, v as u64, b"", b"", &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], format!("{v:?}").as_bytes());
    }
    use exact_location::Reason::*;
    let reasons = [
        Table,
        Syntax,
        Escape,
        Utf8,
        UnknownRoute,
        UnknownParameter,
        Duplicate,
        Missing,
        Type,
        Placement,
        Limit,
    ];
    let mut checked = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let error = exact_engine_api::Refusal {
            reason: reasons[checked % reasons.len()],
            detail: format!("{c}x{c}"),
            fix: "fix\n'\\\"\0",
        };
        let want = format!("{error:?}");
        let n = k::ao_diagnostic(
            15,
            error.reason as u64,
            error.detail.as_bytes(),
            error.fix.as_bytes(),
            &mut buf,
        )
        .unwrap();
        assert_eq!(&buf[..n as usize], want.as_bytes(), "U+{:04X}", c as u32);
        checked += 1;
    }
    checked
}

// Run each supported update on every projected state, even those a
// product built solely through origin's own setters cannot construct.
fn registers() -> usize {
    let mut checked = 0;
    for mask in 0..128 {
        for action in [0, 1, 5, 6] {
            let mut r = exact_apple_session::links::FixedRegistry::core();
            let mut row = [0u32; 7];
            for (i, field) in row.iter_mut().enumerate() {
                *field = (mask >> i) & 1;
            }
            r.open_at_creation = row[0] != 0;
            if row[1] != 0 {
                r.row_pairs = Some(exact_apple_session::default_row_pairs());
            }
            r.requests = row[2] != 0;
            r.account_requests = row[3] != 0;
            r.lists = row[4] != 0;
            r.list_seek = row[5] != 0;
            r.router = row[6] != 0;
            match action {
                0 => r.select_requests(),
                1 => r.select_account_requests(),
                5 => r.select_lists(),
                6 => r.select_seek(),
                _ => unreachable!(),
            }
            let install = k::ao_register(&mut row, action).unwrap();
            assert_eq!(install, if action >= 5 { 2 } else { 0 });
            if install == 2 {
                row[1] = 1;
            }
            let expected: [u32; 7] = [
                r.open_at_creation.into(),
                r.row_pairs.is_some().into(),
                r.requests.into(),
                r.account_requests.into(),
                r.lists.into(),
                r.list_seek.into(),
                r.router.into(),
            ];
            assert_eq!(row, expected, "mask={mask} action={action}");
            checked += 1;
        }
    }
    checked
}
