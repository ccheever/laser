use std::hint::black_box;
use std::time::Instant;
#[path = "abi/options.rs"]
mod k;
mod build;

// Keep both representations materialized outside the timed loop.
fn pack(args: &[String]) -> Vec<u8> {
    args.iter().flat_map(|s| s.bytes().chain([0])).collect()
}

fn compare(args: &[String]) -> Option<[u32; 8]> {
    let expected = build::observe(args);
    let mut slots = [91; 8];
    let code = k::cli_build_options(&pack(args), &mut slots).unwrap();
    assert_eq!(code, if expected.is_some() { 0 } else { 2 }, "{args:?}");
    assert_eq!(slots, expected.unwrap_or([91; 8]), "{args:?}");
    expected
}

fn generated(seed: &mut u64) -> Vec<String> {
    let mut pick = |n: usize| {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 32) as usize % n
    };
    let flags = [
        "--json", "--errors-only", "--map", "--stdin", "--dev", "--skip-typecheck",
        "--dep-root", "--stdin-as", "-o", "--entry", "--surface", "--target",
        "x", "--bogus", "--help", "", "a\n\u{1}", "ø",
    ];
    let values = ["web","linux","gui","terminal","ios","windows","android","tvos","macos",
                  "","a","-","--json","a\nb","🥨"];
    let mut args = Vec::new();
    if pick(3) != 0 { args.push("a.contract".to_owned()); }
    for _ in 0..pick(12) {
        let f = pick(flags.len());
        args.push(flags[f].into());
        if (6..12).contains(&f) && pick(5) != 0 {
            args.push(values[pick(values.len())].into());
        }
    }
    for arg in &mut args {
        if arg.is_empty() { arg.reserve(1); }
    }
    args
}

fn bench(rows: &[Vec<String>]) {
    let flat: Vec<_> = rows.iter().map(|a| pack(a)).collect();
    let rust = || {
        let start = Instant::now();
        for _ in 0..2000 {
            for row in rows { black_box(build::timed(black_box(row))); }
        }
        start.elapsed().as_nanos()
    };
    let laser = || {
        let mut dst = [0; 8];
        let start = Instant::now();
        for _ in 0..2000 {
            for row in &flat {
                black_box(k::cli_build_options(black_box(row), &mut dst).unwrap());
                black_box(&dst);
            }
        }
        start.elapsed().as_nanos()
    };
    for row in rows { compare(row); }
    rust();
    laser();
    println!("build_options calls={} rust_result_bytes={} k_output_bytes={} rust_ns k_ns repeat_rust_ns",
        rows.len()*2000, build::width(), size_of::<[u32; 8]>());
    for i in 0..15 {
        let (r,k) = if i%2==0 { (rust(),laser()) } else { let n=laser(); (rust(),n) };
        println!("{r} {k} {}",rust());
    }
}

fn main() {
    let rows: Vec<Vec<String>> = serde_json::from_str(include_str!("args.json")).unwrap();
    match std::env::args().nth(1).as_deref() {
        Some("bench") => bench(&rows),
        Some("generated") => {
            let mut seed = 0x72ff386;
            let mut accepted = 0;
            let mut cases = 0;
            for _ in 0..1_000_000 {
                let args = generated(&mut seed);
                accepted += compare(&args).is_some() as usize;
                cases += 1;
            }
            println!("{cases} cases {accepted} accepted");
        }
        _ => for args in rows {
            let result = compare(&args);
            println!("{}\t{}",serde_json::to_string(&args).unwrap(),serde_json::to_string(&result).unwrap());
        },
    }
}
