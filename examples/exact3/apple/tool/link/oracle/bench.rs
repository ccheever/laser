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
mod reference {
    include!("rust_probe.rs");
}

fn verify(s: &str, k: bool) -> Result<(), String> {
    if !k {
        return reference::scan(s);
    }
    let mut buf = [0; 1024];
    let n = at_link_verify(0, s.as_bytes(), &mut buf).unwrap();
    if n == 0 {
        Ok(())
    } else {
        Err(String::from_utf8(buf[..n as usize].to_vec()).unwrap())
    }
}

fn scan(s: &str, k: bool) -> u128 {
    let start = Instant::now();
    for _ in 0..250 {
        let _ = black_box(verify(black_box(s), k));
    }
    start.elapsed().as_nanos()
}

fn main() {
    let plain = "00000001002f00a0 T _ordinary_apple_component\n".repeat(128);
    let rejected = format!("{plain}00000001002f00d0 T _KeyboardHost\n");
    for (label, input) in [("clean", &plain), ("keyboard", &rejected)] {
        assert_eq!(verify(input, true), verify(input, false));
        for i in 0..22 {
            let (a, b) = if i % 2 == 0 {
                (scan(input, false), scan(input, true))
            } else {
                let b = scan(input, true);
                (scan(input, false), b)
            };
            if i > 0 {
                println!("{label} {a} {b} {}", scan(input, false));
            }
        }
    }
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
        let mut ends = [0; 14];
        let n = at_link_path_args(
            false,
            root.as_bytes(),
            out.as_bytes(),
            sdk.as_bytes(),
            &mut ends,
            &mut buf,
        )
        .unwrap();
        assert_eq!(n, i64::from(ends[13]));
        let mut pos = 0;
        for end in ends {
            args.push(String::from_utf8(buf[pos..end as usize].to_vec()).unwrap());
            pos = end as usize + 1;
        }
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
