// Built inside the two scratch workspaces, with the oracle's sample appended.
use exact_plan::{asm::Asm, builder::PlanBuilder, *};
use std::{hint::black_box, time::Instant};
fn owned_inputs() -> (Plan, Plan) {
    let build = |words: [&str; 2], colour: &str, slices: &[&str]| {
        let mut b = PlanBuilder::new(0, 0);
        for word in words {
            b.str(word);
        }
        let string = b.primitive(TypeKind::String);
        let code = b.constant(&Value::str("#112233"));
        b.derive("label", string, code);
        b.theme_token("ink", "", colour, 0, slices);
        b.finish().unwrap()
    };
    let a = build(["label", "#112233"], "#112233", &["#112233", "#112233"]);
    let b = build(["#112233", "label"], "#224466", &["#224466", "#6688aa"]);
    (a, b)
}
fn main() {
    let which = std::env::args().nth(1).unwrap();
    let p = sample();
    let mut theme = PlanBuilder::new(1, 1);
    theme.theme_entry("ink", "", "red");
    let old = theme.finish().unwrap();
    let mut next = old.clone();
    next.strings.set(old.theme[0].value.0 as usize, "blue");
    let (old, next) = if which == "design_owned" {
        owned_inputs()
    } else {
        (old, next)
    };
    let run = || match which.as_str() {
        "validate" => black_box(&p).validate_semantics().unwrap(),
        "redecode" => drop(black_box(black_box(&p).redecode().unwrap())),
        "design" | "design_owned" => drop(black_box(
            black_box(&old).with_design(black_box(&next)).unwrap(),
        )),
        _ => unreachable!(),
    };
    for _ in 0..100 {
        run();
    }
    let start = Instant::now();
    for _ in 0..2_000 {
        run();
    }
    let ns = start.elapsed().as_nanos();
    assert_eq!(p.redecode().unwrap(), p);
    let edited = old.with_design(&next).unwrap();
    if which == "design_owned" {
        assert!(matches!(edited, std::borrow::Cow::Owned(_)));
        assert_eq!(edited.code, old.code);
        assert_eq!(edited.str(edited.theme[0].value), "#224466");
        assert_eq!(edited.str(edited.theme_slices[1].value), "#6688aa");
    } else {
        assert!(matches!(edited, std::borrow::Cow::Borrowed(_)));
        assert_eq!(edited.str(edited.theme[0].value), "blue");
    }
    println!("{ns}");
}
