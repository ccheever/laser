// Built inside the two scratch workspaces, with the oracle's sample appended.
use exact_plan::{asm::Asm, builder::PlanBuilder, *};
use std::{hint::black_box, time::Instant};
fn main() {
    let which = std::env::args().nth(1).unwrap();
    let p = sample();
    let mut theme = PlanBuilder::new(1, 1);
    theme.theme_entry("ink", "", "red");
    let old = theme.finish().unwrap();
    let mut next = old.clone();
    next.strings.set(old.theme[0].value.0 as usize, "blue");
    let run = || match which.as_str() {
        "validate" => black_box(&p).validate_semantics().unwrap(),
        "redecode" => drop(black_box(black_box(&p).redecode().unwrap())),
        "design" => drop(black_box(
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
    assert_eq!(edited.str(edited.theme[0].value), "blue");
    println!("{ns}");
}
