use contract::CompileSession;
use std::path::Path;
const PATHS: [&str; 5] = [
    "app.contract",
    "helper.contract",
    "items.json",
    "mark.contract",
    "screen_42.contract",
];
fn observe(index: usize, input: &[usize], cut: usize) {
    let mut s = CompileSession::new();
    let record = |s: &mut CompileSession, i: usize| s.record_input_lookup(Path::new(PATHS[i]));
    record(&mut s, 4);
    let (inner, outer) = s.observe_source_paths(|s| {
        for &i in &input[..cut] {
            record(s, i);
        }
        s.observe_source_paths(|s| {
            for &i in &input[cut..] {
                record(s, i);
            }
            Err::<(), _>("refused")
        })
        .1
    });
    println!(
        "pub fn test_cli_observe_{index}() -> bool:\n\tfacets no_gc, fuel\n\tvar p: FixedArray[u32, 16]=fixed_new()"
    );
    println!(
        "\tvar n=cli_compile_session_record_input_lookup(edit paths: p.as_mut_slice(), used: 0, path: 4, active: false)"
    );
    println!("\tif n!=0: return false");
    for i in input {
        println!(
            "\tn=cli_compile_session_record_input_lookup(edit paths: p.as_mut_slice(), used: n, path: {i}, active: true)"
        );
    }
    for (start, expected) in [(cut, inner), (0, outer)] {
        println!(
            "\tn=cli_compile_session_observe_source_paths(edit paths: p.as_mut_slice(), start: {start}, used: n)"
        );
        println!("\tif n!={}: return false", start + expected.len());
        for (i, path) in expected.iter().enumerate() {
            let id = PATHS.iter().position(|p| Path::new(p) == path).unwrap();
            println!("\tif p[{}]!={id}: return false", start + i);
        }
    }
    println!("\treturn true\n");
}
fn main() {
    raw_paths();
    let test = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/incremental_session.rs"
    ));
    for p in PATHS {
        assert!(test.contains(p));
    }
    let mut seed = 173u32;
    for n in 0..=16 {
        let paths: Vec<_> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed as usize >> 12) % PATHS.len()
            })
            .collect();
        observe(n, &paths, n / 2);
    }
}

fn raw_paths() {
    use std::os::unix::ffi::OsStrExt;
    let names: &[&[u8]] = &[
        b"helper.contract",
        b".",
        b"./helper.contract",
        b"a",
        b"a/b",
        b"/",
        b"//abs",
        b"",
        b"../d",
        b"..",
        b"a//./b/",
        b"\xff",
        b"...",
        b"/./abs/",
        b"a/../b",
        b"\0",
        b"b",
        b"a/././",
        b".//../d",
        b"abc",
    ];
    let mut session = CompileSession::new();
    let (_, expected) = session.observe_source_paths(|s| {
        for p in names {
            s.record_input_lookup(Path::new(std::ffi::OsStr::from_bytes(p)));
        }
    });
    let mut blob = String::new();
    println!(
        "pub fn test_cli_observe_bytes() -> bool:\n\tfacets no_gc, fuel\n\tvar ids: FixedArray[u32, {}]=fixed_new()\n\tvar offsets: FixedArray[u32, {}]=fixed_new()",
        names.len(),
        names.len() + 1
    );
    let mut end = 0;
    for (i, name) in names.iter().enumerate() {
        for x in *name {
            blob.push_str(&format!("\\x{x:02x}"))
        }
        end += name.len();
        println!("\tids[{i}]={i}\n\toffsets[{}]={end}", i + 1);
    }
    println!(
        "\tlet n=cli_session_observe_paths(edit paths: ids.as_mut_slice(), start: 0, used: {}, blob: b\"{blob}\", offsets: offsets.as_slice())",
        names.len()
    );
    println!("\tif n!={}: return false", expected.len());
    for (i, entry) in expected.iter().enumerate() {
        let index = names
            .iter()
            .position(|p| Path::new(std::ffi::OsStr::from_bytes(p)) == entry)
            .unwrap();
        println!("\tif ids[{i}]!={index}: return false");
    }
    println!("\treturn true\n");
}
