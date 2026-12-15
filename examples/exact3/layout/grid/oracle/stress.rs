extern crate alloc;
mod adapter {
    include!("adapter/named_lines.rs");
}
use adapter::GridLineNames as K;
use exact_layout_grid::GridLineNames as Rust;
fn main() {
    let mut total = 0;
    let mut seed = 37u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 12) as usize
    };
    let pieces = [
        "",
        "\u{3000}",
        " ",
        "]",
        "[x]",
        "[x y]",
        "[n n]",
        "[y]",
        "1fr",
        "[a]",
        "a",
        "[a-start]",
        "[a-end]",
        "minmax(1fr, 2px)",
        "repeat(2,[x] 1fr [n])",
        "repeat(auto-fit, 1fr [x])",
        "repeat(+2,1px)",
        "ø",
        "\t",
        "\u{b}",
        "\n",
        "[auto]",
        "none",
        "subgrid",
        "(",
        ")",
        "[",
        "\0",
    ];
    for _ in 0..6000 {
        let s = (0..next() % 10)
            .map(|_| pieces[next() % pieces.len()])
            .collect::<String>();
        let n = next() % 4;
        let r = Rust::split_repeated_template(&s, n);
        let k = K::split_repeated_template(&s, n);
        assert_eq!(format!("{r:?}"), format!("{k:?}"), "{s:?} {n}");
        total += 1;
    }
    let t = "[a y] repeat(4,[x x] 1fr [y] 1fr [a]) [y] 10px [a-end]";
    let (_, r) = Rust::split_repeated_template(t, 4).unwrap();
    let (_, k) = K::split_repeated_template(t, 4).unwrap();
    let words = [
        "-2147483648",
        "2147483647",
        "4294967295",
        "4294967296",
        "-1",
        "1",
        "2",
        "0",
        "+0",
        "+1",
        "1.2",
        "x",
        "a",
        "a-start",
        "n",
        "y",
        "auto",
        "foo",
        "none",
        "span",
        "+",
        "01",
        "a b",
        "1 span",
        "span a",
        "span 2",
        "span y 1",
        "2 x",
        "x -2",
        "y span",
        "span +1 x",
        "--",
        "",
        "SPAN",
        "span -2147483648 y",
    ];
    for &a in &words {
        for &b in &words {
            for &n in &[0, 15, i32::MAX as usize, usize::MAX] {
                for unknown in [true, false] {
                    let p = [a, b];
                    assert_eq!(
                        r.resolve_pair(p, n, unknown),
                        k.resolve_pair(p, n, unknown),
                        "{p:?} {n}"
                    );
                    total += 1;
                }
            }
        }
    }
    for _ in 0..8000 {
        let vals = [
            i32::MIN,
            i32::MIN + 1,
            -2,
            -1,
            0,
            1,
            2,
            3,
            4,
            7,
            8,
            i32::MAX - 2,
            i32::MAX - 1,
            i32::MAX,
        ];
        let n = vals[next() % vals.len()];
        let anchor = vals[next() % vals.len()];
        let count = vals[next() % vals.len()];
        let forward = next() % 2 == 1;
        assert_eq!(
            r.resolve_span_from(anchor, count, "x", forward, n),
            k.resolve_span_from(anchor, count, "x", forward, n)
        );
        total += 1;
    }
    println!("{total}");
}
