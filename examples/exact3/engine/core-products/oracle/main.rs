include!(env!("METRIC"));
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
        for (i, &(name, source, fragment, replacement)) in CASES.iter().enumerate() {
            for (j, suffix) in ["with", "without"].iter().enumerate() {
                let cursor = 7 + 2 * i + j;
                let text = if j == 0 {
                    source.to_owned()
                } else {
                    source.replace(fragment, replacement)
                };
                let link = format!("{name}.{suffix}.rs");
                let plan = if j == 0 {
                    format!("{name}.plan")
                } else {
                    String::new()
                };
                let action = match name {
                    "display-length" => 4,
                    "offset-basis" => 7,
                    "metric" => 6 - j,
                    "theme" if j == 0 => 3,
                    _ => 2,
                };
                println!("pub fn test_job_{cursor}() -> bool:\n  return cp_expect(cursor:{cursor},expected:{},binary:{},links:{},directive:b\"\",job:{action})",
                         bytes(&text),bytes(&plan),bytes(&link));
            }
        }
        for (i, (name, source)) in [
            ("hello", "../../apps/hello/app.contract"),
            (
                "opacity-only",
                "../core-engine/tests/fixtures/opacity-only.contract",
            ),
            ("colour", "../core-link/tests/fixtures/colour.contract"),
            ("list", "fixtures/list-product.contract"),
            (
                "display-fill",
                "../core-plan/tests/fixtures/display-length-fill.contract",
            ),
            (
                "display-nested",
                "../core-plan/tests/fixtures/display-length-nested.contract",
            ),
            ("route", "fixtures/route-product.contract"),
        ]
        .into_iter()
        .enumerate()
        {
            println!("pub fn test_job_{i}() -> bool:\n  return cp_expect(cursor:{i},expected:{},binary:{},links:{},directive:{},job:1)",
                     bytes(source),bytes(&format!("{name}.plan")),bytes(&format!("{name}.links.rs")),bytes(&format!("cargo:rerun-if-changed={source}")));
        }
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
            assert_eq!(s.replace(f, r), r9_answer(actual, || s.replace(f, r)));
            count += 1;
        }
        let mut seed = 17u32;
        for _ in 0..generated(1000000) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let s = format!("{seed:x}😀0");
            let f = ["a", "0", "😀", "ff", "123"][(seed >> 10) as usize % 5];
            let r = ["", "⚡", "00"][seed as usize % 3];
            assert_eq!(s.replace(f, r), r9_answer(k::variant(&s, f, r), || s.replace(f,r)), "{s:?} {f:?} {r:?}");
            count += 1;
        }
        let probe = [
            0.,
            -0.,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::from_bits(0x7fc00123),
            f32::from_bits(1),
            f32::MIN_POSITIVE,
            f32::MAX,
            -1.25,
        ];
        let mut comparisons = 0;
        for size in probe
            .into_iter()
            .chain((0..generated(100000)).map(|i| f32::from_bits(i.wrapping_mul(2654435761))))
        {
            for text in ["", "a", "🚆", "abcde"] {
                let first = Run {
                    style: Style { font_size: size },
                    text,
                };
                let expected = original_measure(&Measurement { runs: &[first] });
                for (axis, want) in expected.into_iter().enumerate() {
                    let got = k::ffi::cp_metric(size, text.len() as u32, axis as u32).unwrap();
                    assert_eq!(
                        r9_answer(got, || want).to_bits(),
                        want.to_bits(),
                        "{size:?} {axis} {text:?}"
                    );
                    comparisons += 1;
                }
            }
        }
        println!("matched {comparisons} metric components");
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
