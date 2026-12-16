// Seeded generated registry and UTF-8 boundary comparison. Keep the small
// editable registry independent of the production literal.
use exact_apple_tool::build::seed_patches::*;
use k::ffi::{at_seed_paged_names,at_seed_wide_apply,at_seed_wide_text};
mod wide;
mod generated;
mod names;
mod wire;
mod k {
    include!(concat!(env!("SEEDS_WORK"), "/abi/seeds.rs"));
}
fn main() {
    let words = [
        "", "a", "aa", "aba", "\0", "\t", "\r\n", "\u{7f}", "🧩", "\u{301}", "\u{200d}", "β",
        "\"\\", "s", "\u{feff}",
    ];
    let mut r = 42u32;
    let mut next = || {
        r = r.wrapping_mul(1664525).wrapping_add(1013904223);
        r as usize
    };
    let mut buf = [0u8; 2048];
    let mut errors = 0;
    let mut total = 0;
    for i in 0..1_000_000 {
        let pick = words[next() % words.len()];
        let find = words[next() % words.len()];
        let source = format!(
            "{}{}{}",
            words[next() % words.len()],
            find.repeat(next() % 8),
            words[next() % words.len()]
        );
        let file = if i % 13 == 0 { "other" } else { "β" };
        let only = i % 3 != 0;
        let reg = SeedRegistry {
            schema_version: 1,
            retired_seeds: vec!["s".into(), words[next() % words.len()].into()],
            patches: vec![SeedPatch {
                file: "β".into(),
                seeds: vec![pick.into(), "s".into()],
                infrastructure: i % 2 == 0,
                find: find.into(),
                replace: words[next() % words.len()].into(),
            }],
        };
        let data = wire::wire(&reg).unwrap();
        let result = reg.apply_to_source(
            file,
            &source,
            if only {
                SeedSelection::Only(pick)
            } else {
                SeedSelection::All
            },
        );
        let failed = result.is_err();
        errors += usize::from(failed);
        let expected = result.unwrap_or_else(|e| e.to_string());
        let n = k::ffi::at_seed_registry_apply_to_source(
            &data,
            file.as_bytes(),
            source.as_bytes(),
            pick.as_bytes(),
            only,
            &mut buf,
        )
        .unwrap();
        assert_eq!(
            n,
            expected.len() as i64 + ((failed as i64) << 32),
            "{i} {reg:?} {source:?}"
        );
        assert_eq!(
            &buf[..expected.len()],
            expected.as_bytes(),
            "{i} {reg:?} {source:?}"
        );
        assert_eq!(
            k::ffi::at_seed_registry_contains_seed(&data, pick.as_bytes()).unwrap(),
            reg.contains_seed(pick)
        );
        let mut ids = [0];
        assert_eq!(k::ffi::at_seed_registry_files(&data, &mut ids).unwrap(), 1);
        let p = ids[0] as usize;
        assert_eq!(&data[p + 4..p + 6], "β".as_bytes());
        let mut raw = vec![i as u8];
        raw.extend((next() as u32).to_le_bytes());
        raw.truncate(next() % 6);
        let n =
            k::ffi::at_seed_registry_apply_to_source(&data, b"other", &raw, b"", false, &mut buf)
                .unwrap();
        assert_eq!(wide::valid(&raw,4), std::str::from_utf8(&raw).is_ok(), "{raw:?}");
        match std::str::from_utf8(&raw) {
            Ok(s) => {
                assert_eq!(n, s.len() as i64);
                assert_eq!(&buf[..s.len()], raw);
            }
            Err(_) => assert_eq!(n, -4294967296, "{raw:?}"),
        }
        total += 1;
    }
    println!("{total} {errors}");
    generated::run();
}
