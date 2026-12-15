extern crate alloc;
mod adapter {
    include!("adapter/named_lines.rs");
}
use adapter::GridLineNames as K;
use exact_layout_grid::GridLineNames as Rust;

fn main() {
    let mut n = 0;
    for template in [
        "[z a d] 1px [d w]",
        "[b b a] 3px [a z] x [d]",
        "1fr",
        "[x] 2px",
    ] {
        let (rs, r) = Rust::split_template(template).unwrap();
        let (ks, k) = K::split_template(template).unwrap();
        assert_eq!(rs, ks);
        for count in [0, 4, usize::MAX] {
            let a = r.clone().with_explicit_tracks(count);
            let b = k.clone().with_explicit_tracks(count);
            assert_eq!(format!("{a:?}"), format!("{b:?}"));
            assert_eq!(
                a.resolve_nth("x", 2, -3, true),
                b.resolve_nth("x", 2, -3, true)
            );
            assert_eq!(
                a.resolve_span_from(-1, 1, "x", true, -3),
                b.resolve_span_from(-1, 1, "x", true, -3)
            );
            n += 1;
        }
    }
    for word in ["x", "AUTO", "x-y", "", "_", "λ"] {
        assert_eq!(
            adapter::valid_name(word),
            exact_layout_grid::is_grid_line_name(word)
        );
        n += 1;
    }
    let boundary = "x ".repeat(4096);
    for text in [boundary.clone(), boundary + "x", "é".repeat(32769)] {
        let r = Rust::split_template(&text);
        let k = K::split_template(&text);
        assert_eq!(format!("{r:?}"), format!("{k:?}"));
        n += 1;
    }
    println!("{n}");
}
