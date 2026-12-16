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
    audit_frame();
    partitions();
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
    raw_vector("bytes", names);
}

fn raw_vector(tag: &str, names: &[&[u8]]) {
    use std::os::unix::ffi::OsStrExt;
    let mut session = CompileSession::new();
    let (_, expected) = session.observe_source_paths(|s| {
        for p in names {
            s.record_input_lookup(Path::new(std::ffi::OsStr::from_bytes(p)));
        }
    });
    let mut blob = String::new();
    println!(
        "pub fn test_cli_observe_{tag}() -> bool:\n\tfacets no_gc, fuel\n\tvar ids: FixedArray[u32, {}]=fixed_new()\n\tvar offsets: FixedArray[u32, {}]=fixed_new()",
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
            .position(|p| *p == entry.as_os_str().as_bytes())
            .unwrap();
        println!("\tif ids[{i}]!={index}: return false");
    }
    println!("\treturn true\n");
}

// Audit F7, seed 2. The expected representatives come from the pinned session.
fn audit_frame() {
    raw_vector(
        "audit",
        &[
            b"w/d1/f0.contract",
            b"w/d0/f0.contract",
            b"w/d2/f0.contract",
            b"w/d0/f0.contract",
            b"w/d0/f0.contract",
            b"w/d1/f0.contract",
            b"w/d2/f0.contract",
            b"w/d0/f0.contract",
            b"w/d3/./f0.contract",
            b"w/d1/./f0.contract",
            b"w/d3/./f0.contract",
            b"w/d2/./f0.contract",
            b"w/d0/f0.contract/",
            b"w/d1/f0.contract",
            b"w/d2/f0.contract",
            b"w/d2//f0.contract",
            b"w/d1//f0.contract",
            b"w/d1//f0.contract",
            b"w/d1/./f0.contract",
            b"w/d0/f0.contract",
            b"w/d1//f0.contract",
            b"w/d2/./f0.contract",
            b"w/d1//f0.contract",
            b"w/d0//f0.contract",
            b"w/d1//f0.contract",
            b"w/d1//f0.contract",
            b"w/d1/./f0.contract",
            b"w/d0/./f0.contract",
            b"w/d2/./f0.contract",
            b"w/d0/./f0.contract",
            b"w/d1//f0.contract",
            b"w/d2/f0.contract",
            b"w/d2/f0.contract",
            b"w/d2/./f0.contract",
            b"w/d0/f0.contract",
            b"w/d2/./f0.contract",
        ],
    );
}

fn partitions() {
    use std::os::unix::ffi::OsStrExt;
    // Distinct IDs per spelling. Compare the first raw spelling remaining
    // in each sorted run, including a nonzero start for a nested frame.
    let names = [
        "a", "a/", "b", "b/", "c", "c/", "d", "d/", "e", "e/", "f", "f/", "g", "g/",
    ];
    for n in [32, 33, 63, 64, 127, 512] {
        let mut session = CompileSession::new();
        let (_, expected) = session.observe_source_paths(|s| {
            for i in 0..n {
                s.record_input_lookup(Path::new(
                    names[((i * i * 13 + i * 5 + i / 3) % 14) as usize],
                ));
            }
        });
        println!("pub fn test_cli_ties_{n}() -> bool:");
        println!("\tvar paths: FixedArray[u32,{}]=fixed_new()", n + 1);
        println!("\tvar ends: FixedArray[u32,15]=fixed_new()");
        println!("\tpaths[0]=99");
        println!("\tfor i in 0..<14: ends[i+1]=ends[i]+1+i%2");
        println!("\tfor i in 0..<{n}: paths[i+1]=(i*i*13+i*5+i/3)%14");
        println!(
            "\tlet size=cli_session_observe_paths(edit paths: paths.as_mut_slice(), start: 1, used: {}, blob: b\"{}\", offsets: ends.as_slice())",
            n + 1,
            names.concat()
        );
        println!(
            "\tif size!={} or paths[0]!=99: return false",
            expected.len() + 1
        );
        for (i, path) in expected.iter().enumerate() {
            let id = names
                .iter()
                .position(|s| s.as_bytes() == path.as_os_str().as_bytes())
                .unwrap();
            println!("\tif paths[{}]!={id}: return false", i + 1);
        }
        println!("\treturn true\n");
    }
}
