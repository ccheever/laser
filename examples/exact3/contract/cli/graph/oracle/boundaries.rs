#[allow(dead_code)]
#[path = "abi/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "abi/static_data.rs"]
mod files;
#[allow(dead_code)]
#[path = "abi/load.rs"]
mod load;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
// Unchanged candidate construction up to the filesystem predicate.
fn choices(base: &Path) -> Vec<String> {
    include!("candidates.in")
}
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 0x78652451u32;
    let mut rand = |m: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % m
    };
    let mut totals = [0usize; 5];
    let parts = [
        "", "a", ".", "/", "../", "x.json", ".mjs", ".js", "\0", "\n", "\u{1f}", "é", "🦀",
        "a/./b", "x.txt", "/a.md", "\\", "a.b", "..",
    ];
    for i in 0..n {
        let mut bytes = vec![];
        for _ in 0..rand(12) {
            bytes.extend_from_slice(parts[rand(parts.len())].as_bytes())
        }
        if i % 3 == 0 {
            bytes.push((i / 3) as u8)
        }
        if i % 5 == 0 {
            bytes.extend_from_slice(parts[rand(parts.len())].as_bytes())
        }
        let path = Path::new(OsStr::from_bytes(&bytes));
        let ext = match path.extension().and_then(|v| v.to_str()) {
            Some("json") => 1,
            Some("md" | "txt") => 2,
            _ => 4,
        };
        assert_eq!(
            files::cli_graph_extension(&bytes).unwrap(),
            ext,
            "extension {i} {bytes:?}"
        );
        totals[0] += 1;
        let text = path.to_string_lossy();
        let mut hash = [0u8; 64];
        assert_eq!(
            load::cli_graph_digest(text.as_bytes(), &mut hash).unwrap(),
            64
        );
        assert_eq!(
            &hash,
            contract::plan_digest(text.as_bytes()).as_bytes(),
            "digest {i} {bytes:?}"
        );
        totals[1] += 1;
        let options = choices(path);
        let mut dst = vec![0u8; text.len() + 10];
        let at = rand(options.len() + 1);
        let got = data::cli_graph_ts_candidate(text.as_bytes(), at as u32, &mut dst).unwrap();
        if let Some(choice) = options.get(at) {
            assert_eq!(got, choice.len() as i64, "length {i} {bytes:?} {at}");
            assert_eq!(
                &dst[..got as usize],
                choice.as_bytes(),
                "candidate {i} {bytes:?} {at}"
            );
        } else {
            assert_eq!(got, -4, "end {i} {bytes:?} {at}")
        }
        totals[2] += 1;
        let flags: Vec<u8> = bytes.iter().map(|b| b & 1).collect();
        let first = flags
            .iter()
            .position(|&b| b == 0)
            .map_or(u32::MAX, |v| v as u32);
        assert_eq!(
            files::cli_check_text_data_decls(&flags).unwrap(),
            first,
            "inline {i} {flags:?}"
        );
        totals[3] += 1;
        let limit = [
            0,
            1,
            16777215,
            16777216,
            16777217,
            u32::MAX as u64,
            u64::MAX,
            rand(33554432) as u64,
        ][rand(8)];
        let size = [
            0,
            1,
            16777215,
            16777216,
            16777217,
            limit,
            limit.saturating_add(1),
            u64::MAX,
        ][rand(8)];
        let expected = if size <= limit.min(16777216) {
            0
        } else if limit < 16777216 {
            9
        } else {
            10
        };
        assert_eq!(
            files::cli_graph_data_size(limit, size).unwrap(),
            expected,
            "size {i} {limit} {size}"
        );
        totals[4] += 1;
    }
    println!("{totals:?}");
}
