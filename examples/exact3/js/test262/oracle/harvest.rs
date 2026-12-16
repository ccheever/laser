use exact_js_test262::suite::selected;
use std::{hint::black_box, path::Path, time::Instant};
include!(env!("T262_BINDINGS"));
include!("differential.rs");

fn walk(root: &Path, path: &Path, paths: &mut Vec<String>) {
    for entry in path.read_dir().unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            walk(root, &p, paths)
        } else {
            paths.push(p.strip_prefix(root).unwrap().to_str().unwrap().into());
        }
    }
}

fn bench(paths: &[String], k: bool) -> (u128, usize) {
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..500 {
        for path in black_box(paths) {
            count += if k {
                ffi::t262_selected(black_box(path.as_bytes())).unwrap()
            } else {
                selected(black_box(path))
            } as usize;
        }
    }
    (start.elapsed().as_nanos(), count)
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sample");
    let mut paths = Vec::new();
    walk(&root, &root, &mut paths);
    paths.sort();
    match std::env::args().nth(1).as_deref() {
        Some("diff") => return differential(&root, &paths, 1_000_000),
        Some("quick") => return differential(&root, &paths, 4096),
        Some("vectors") => return vectors(),
        _ => {}
    }
    if std::env::args().nth(1).is_some() {
        assert_eq!(bench(&paths, false).1, bench(&paths, true).1);
        println!("rust_ns,k_ns,repeat_rust_ns,selected");
        for i in 0..9 {
            let a = bench(&paths, i % 2 == 1);
            let b = bench(&paths, i % 2 == 0);
            let c = bench(&paths, false);
            assert_eq!(a.1, b.1);
            assert_eq!(a.1, c.1);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            println!("{},{},{},{}", r.0, k.0, c.0, r.1);
        }
        return;
    }
    paths.extend(
        [
            "",
            "test/.j",
            "test/.js",
            "test/staging/.js",
            "test/staging.js",
            "test/a_FIXTURE.js",
            "test/_FIXTURE.js",
            "test/fixture.js",
            "test/a.JS",
            "test/a.jsx",
            "test/a_FIXTUR.js",
        ]
        .map(String::from),
    );
    let mut seed = 262u32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        paths.push(format!(
            "test/{seed}{}.js",
            if seed & 4 == 0 { "_FIXTURE" } else { "" }
        ));
    }
    for p in paths {
        println!(
            "{}\t{}",
            selected(&p),
            if p.is_empty() { r#""""# } else { &p }
        );
    }
}
