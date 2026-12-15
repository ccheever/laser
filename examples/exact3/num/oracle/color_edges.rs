// External tests. These call only exact-color's public interface.
use exact_color::{parse, Parsed, Wide};

fn wide(s: &str) -> Wide {
    match parse(s) {
        Some(Parsed::Wide(v)) => v,
        other => panic!("expected wide color, got {other:?}"),
    }
}

#[test]
fn decimal_window() {
    let v = wide("color(srgb 3e23 0 0)");
    assert_eq!(v.c[0].to_bits(), 3e23f64.to_bits());
}

#[test]
fn seventeen_digits() {
    let mut v = wide("color(srgb 0 0 0)");
    v.c[0] = f64::from_bits(1.0f64.to_bits() + 1);
    assert_eq!(v.css(), "color(srgb 1.0000000000000002 0 0)");
}
