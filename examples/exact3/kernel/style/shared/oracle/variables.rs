use exact_kernel_style::style::{scale, theme};

fn main() {
    for (index, (_, column)) in scale::COLUMNS.into_iter().enumerate() {
        let all = scale::names().collect::<Vec<_>>().join(", ");
        for expr in [
            "",
            "space.md",
            "calc(space.md + 2 * space.xs)",
            "space.sm space.sm SPACE.SM",
            "clamp(0px,radius.full,20px)",
            "xspace.md space.md- space.mdβ _space.md",
            &all,
        ] {
            let answer = scale::substitute(expr, column).expect("scale substitution");
            print!("{index:02x}{:02x}{:02x}", expr.len() & 255, expr.len() >> 8);
            for b in expr.bytes().chain(answer.bytes()) {
                print!("{b:02x}");
            }
            println!();
        }
    }
    let table = theme::kinded([
        ("card.pad", " space.md ", false, theme::Kind::Length, false),
        ("space.md", " 4px ", false, theme::Kind::Length, true),
        ("token1", "1", false, theme::Kind::Number, false),
        ("token30", "2", false, theme::Kind::Number, false),
    ]);
    let _scope = theme::bind(&table);
    let (_, names) = theme::recorded(|| {
        assert_eq!(theme::measure("card.pad", |_, varying| !varying), None);
        assert_eq!(
            theme::measure("card.pad", |_, _| true).unwrap().1.as_ref(),
            " 4px "
        );
        assert!(theme::measure("token1", |_, _| true).is_some());
        assert!(theme::measure("token30", |_, _| true).is_some());
        assert!(theme::measure("token1", |_, _| true).is_some());
    });
    assert!(names
        .iter()
        .map(AsRef::as_ref)
        .eq(["card.pad", "space.md", "token1", "token30"]));
    assert_eq!(theme::take_named(), 0);
    assert_eq!(theme::name_bit("token1"), 1 << 57);
    assert_eq!(theme::name_bit("token1"), theme::name_bit("token30"));
}
