// Compiled against the unmodified crate and against the adapter. Both write
// the same rows: every public result, and each stream as Debug prints it.
use exact_data_crypto::{digest, format_uuid, AgentStream, Sha, MAX_RANDOM_BYTES};
use std::fmt::Write;

fn fnv(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3))
}

#[test]
fn public_rows() {
    let mut rows = String::new();
    let mut seed = 77u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    let labels = ["", "a", "typescript", "twelve bytes", "thirteen byte", "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30e9}", "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}"];
    let sizes = [0, 1, 55, 56, 63, 64, 65, 111, 112, 119, 120, 127, 128, 129, 1000, 65536];
    for i in 0..20_000 {
        let mut s = AgentStream::new((next() as u64) << 31 ^ next() as u64, labels[next() % labels.len()]);
        let _ = writeln!(rows, "{i} new {s:?}");
        for _ in 0..next() % 4 {
            let mut out = vec![0u8; sizes[next() % sizes.len()]];
            s.fill(&mut out);
            let pretty = format!("{:#?}", s.clone()).replace('\n', "|");
            let _ = writeln!(rows, "{i} fill {:016x} {s:?} {pretty}", fnv(&out));
        }
        let data: Vec<u8> = (0..sizes[next() % sizes.len()] + next() % 3).map(|_| next() as u8).collect();
        for sha in [Sha::Sha256, Sha::Sha384, Sha::Sha512] {
            let _ = writeln!(rows, "{i} {sha:?} {:?}", digest(sha, &data));
        }
        let mut id = [0u8; 16];
        s.fill(&mut id);
        let _ = writeln!(rows, "{i} uuid {}", format_uuid(id));
    }
    let _ = writeln!(rows, "max {MAX_RANDOM_BYTES}");
    // A destination and digest inputs longer than a 32-bit length, and the
    // lengths on each side of the adapter's first part. PUBLIC_LONG=0 leaves
    // them out (skipk.sh, for entries these rows do not reach).
    if std::env::var("PUBLIC_LONG").as_deref() != Ok("0") {
        long_rows(&mut rows);
    }
    let rows_count = rows.lines().count();
    std::fs::write(std::env::var("PUBLIC_OUT").unwrap(), rows).unwrap();
    println!("{rows_count} rows");
}

fn long_rows(rows: &mut String) {
    let mut s = AgentStream::new(5, "long");
    let mut out = vec![0u8; (1usize << 32) + 77];
    s.fill(&mut out);
    let _ = writeln!(rows, "long fill {:016x} {:?} {s:?}", fnv(&out), &out[out.len() - 80..]);
    for len in [1usize << 30, (1 << 30) + 1, (1 << 32) - 1, (1 << 32) + 77] {
        for sha in [Sha::Sha256, Sha::Sha384, Sha::Sha512] {
            let _ = writeln!(rows, "long {sha:?} {len} {:?}", digest(sha, &out[..len]));
        }
    }
}
