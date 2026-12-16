include!(env!("BENCH"));
#[path = "adapter/variant.rs"]
mod k;
include!(concat!(
    env!("RUST_TREE"),
    "/engine/core-products/tests/support/selection_cases.rs"
));
fn main() {
    let mut cases = CASES.to_vec();
    cases.extend([
        ("empty", "", "a", "b"),
        ("overlap", "aaa", "aa", "xxx"),
        ("same", "xy", "xy", ""),
        ("tail", "xx", "xxx", "a"),
        ("unicode", "🚆x🚆", "🚆", "a"),
    ]);
    let arg = std::env::args().nth(1);
    if arg.is_none() {
        for (i, &(_, s, f, r)) in cases.iter().enumerate() {
            println!(
                "pub fn test_cp_{i}() -> bool:\n  return cp_case(s:{},f:{},r:{},expected:{})",
                bytes(s),
                bytes(f),
                bytes(r),
                bytes(&s.replace(f, r))
            );
        }
    } else if arg.as_deref() == Some("compare") {
        let skip = std::env::var_os("SKIP_K").is_some();
        let mut count = 0;
        for (_, s, f, r) in cases {
            let actual = if skip {
                String::new()
            } else {
                k::variant(s, f, r)
            };
            assert_eq!(s.replace(f, r), actual);
            count += 1;
        }
        let mut seed = 17u32;
        for _ in 0..1000000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let s = format!("{seed:x}😀0");
            let f = ["a", "0", "😀", "ff", "123"][(seed >> 10) as usize % 5];
            let r = ["", "⚡", "00"][seed as usize % 3];
            assert_eq!(s.replace(f, r), k::variant(&s, f, r), "{s:?} {f:?} {r:?}");
            count += 1;
        }
        println!("matched {count} replacements");
    } else {
        bench(5000, |use_k, i| {
            let (_, s, f, r) = CASES[i % CASES.len()];
            std::hint::black_box(if use_k {
                k::variant(s, f, r)
            } else {
                s.replace(f, r)
            });
        });
    }
}
