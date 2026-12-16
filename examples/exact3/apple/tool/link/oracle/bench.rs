include!("abi/link.rs");
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> u128 {
    let mut count = 0;
    let start = Instant::now();
    for i in 0..800_000 {
        let (simulator, native_views, has_account_origin) = (
            black_box(i & 4 != 0),
            black_box(i & 2 != 0),
            black_box(i & 1 != 0),
        );
        let request = if k {
            at_link_entitle(simulator, native_views, has_account_origin).unwrap()
        } else {
            simulator && native_views && !has_account_origin
        };
        count += black_box(request) as usize;
    }
    let time = start.elapsed().as_nanos();
    assert_eq!(count, 100_000);
    time
}
fn main() {
    let check = |k| path_args("/checkout", "target path", "/iPhone.sdk", k);
    assert_eq!(check(true), check(false));
    for i in 0..22 {
        let (a, b) = if i % 2 == 0 {
            (paths(false), paths(true))
        } else {
            let b = paths(true);
            (paths(false), b)
        };
        if i > 0 {
            println!("source_paths {a} {b} {}", paths(false));
        }
        let (r, k) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let k = sample(true);
            (sample(false), k)
        };
        if i > 0 {
            println!("entitle {r} {k} {}", sample(false));
        }
    }
}

fn path_args(root: &str, out: &str, sdk: &str, k: bool) -> Vec<String> {
    let mut args = Vec::new();
    if k {
        let mut buf = [0; 512];
        let n = at_link_source_paths(root.as_bytes(), out.as_bytes(), sdk.as_bytes(), &mut buf)
            .unwrap();
        args.extend(
            buf[..n as usize]
                .split(|c| *c == 0)
                .map(|s| String::from_utf8(s.to_vec()).unwrap()),
        );
    } else {
        for (from, to) in [
            (root.to_owned(), "exact3"),
            (out.to_owned(), "exact3/generated/apple"),
            (sdk.to_owned(), "sdk"),
        ] {
            for flag in ["-file-prefix-map", "-debug-prefix-map"] {
                args.extend([flag.to_owned(), format!("{from}={to}")]);
            }
        }
        args.extend(["-file-compilation-dir".to_owned(), "exact3".to_owned()]);
    }
    args
}

fn paths(k: bool) -> u128 {
    let start = Instant::now();
    for _ in 0..10000 {
        black_box(path_args(
            black_box("/checkout"),
            black_box("target path"),
            black_box("/iPhone.sdk"),
            k,
        ));
    }
    start.elapsed().as_nanos()
}
