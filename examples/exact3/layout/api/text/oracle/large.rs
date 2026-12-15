// Physical sizes and boundaries from the second independent review.
use exact_layout::ShapeParagraph;

fn main() {
    let count = 430_000_000;
    let p = ShapeParagraph::from("a".repeat(count));
    let out = format!("{p:?}");
    assert_eq!(out.len(), count + 2);
    assert_eq!(out.as_bytes()[0], b'"');
    assert_eq!(out.as_bytes()[count + 1], b'"');
    assert_eq!(&out[1..=count], p.as_str());
    println!("debug {}", out.len());
}
