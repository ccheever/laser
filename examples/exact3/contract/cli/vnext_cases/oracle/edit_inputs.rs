// Compare only the fixture contract: one file, ordered disjoint edits.
include!("abi/edits.rs");
use contract::edits::{TextReplacement, sha256_revision};
include!("edits_reference.rs");
fn main() {
    let mut seed = 0x1223_0003u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        usize::try_from(seed).unwrap()
    };
    let pool = ["a", "Ω", "a\0b", "\r\n", "🗂", "\\", "\u{feff}", "e\u{301}"];
    let mut src = String::new();
    let mut text = String::new();
    let mut rows = Vec::new();
    let mut edits = Vec::new();
    let mut dst = [0u8; 256];
    let mut cases = 0;
    let mut stale = 0;
    for i in 0..1_000_000 {
        src.clear();
        text.clear();
        rows.clear();
        edits.clear();
        for _ in 0..next() % 10 {
            let start = src.len();
            src.push_str(pool[next() % pool.len()]);
            let end = src.len();
            let tag = next() % 3;
            let a = text.len();
            if next() % 4 != 0 {
                text.push_str(pool[next() % pool.len()])
            };
            rows.extend([tag, start, end, a, text.len()].map(|v| u32::try_from(v).unwrap()));
            if tag == 0 {
                edits.push(TextReplacement {
                    start,
                    end,
                    text: text[a..].to_owned(),
                });
            }
        }
        src.push_str(pool[next() % pool.len()]);
        let mut expected = src.clone();
        let count = apply_replacements(&mut expected, std::mem::take(&mut edits));
        let revision = sha256_revision(&src);
        let result = ffi::cli_vnext_apply(
            src.as_bytes(),
            revision.as_bytes(),
            text.as_bytes(),
            &rows,
            &mut dst[..expected.len()],
        )
        .unwrap();
        let packed = (i64::try_from(count).unwrap() << 32) + i64::try_from(expected.len()).unwrap();
        assert_eq!(result, packed, "repair {i} {src:?} {text:?} {rows:?}");
        assert_eq!(
            &dst[..expected.len()],
            expected.as_bytes(),
            "repair {i} {src:?} {text:?} {rows:?}"
        );
        cases += 1;
        if count > 0 && i % 13 == 0 {
            let bad =
                ffi::cli_vnext_apply(src.as_bytes(), b"stale", text.as_bytes(), &rows, &mut [])
                    .unwrap();
            assert_eq!(bad, -3, "stale repair {i} {src:?} {text:?} {rows:?}");
            stale += 1;
        }
    }
    println!("{{\"apply\":{cases},\"stale\":{stale}}}");
}
