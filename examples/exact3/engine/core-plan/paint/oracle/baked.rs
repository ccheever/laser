use exact_core::style_ir::{
    literal::{value, Literal},
    StylePropId as P,
};
use exact_core_plan::{baked, Declaration as D, StyleValue as V};
use exact_plan::{builder::PlanBuilder, Value};

pub fn emit() {
    for s in [
        "",
        "unset",
        "UNSET",
        "inherit",
        "initial",
        " initial\u{a0}",
        "\u{2002}unset\u{2003}",
        "none",
        "1em",
        "0%",
        " inheritx",
        "0",
        "1fr",
        "red",
        "unset\u{0}",
    ] {
        let hex = s
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        for theme in [false, true] {
            let mut builder = PlanBuilder::new(0, 0);
            if theme {
                builder.theme_token(s, "", "20px", 1, &[]);
            }
            let plan = builder.plan();
            let clear = baked::scalar_clear(plan, Some(s));
            println!("clear\t{hex}\t{theme}\t{clear}");
        }
        let raw = Value::str(s);
        let scalar = value(P::MARGIN_LEFT, Literal::Str(s)).is_some();
        let cleared = exact_core::style_ir::literal::clears(s);
        for (tag, d) in [
            (0, D::Set(V::Length(0))),
            (1, D::Clear),
            (2, D::EmptyShadow),
        ] {
            println!(
                "table\t{tag}\t{scalar}\ttrue\t{cleared}\t{}",
                baked::needs_table(P::MARGIN_LEFT, &raw, &d)
            );
        }
    }
    for (v, scalar) in [(Value::Bool(true), false), (Value::Number(12.), true)] {
        for (tag, d) in [
            (0, D::Set(V::Length(0))),
            (1, D::Clear),
            (2, D::EmptyShadow),
        ] {
            println!(
                "table\t{tag}\t{scalar}\tfalse\tfalse\t{}",
                baked::needs_table(P::MARGIN_LEFT, &v, &d)
            );
        }
    }
}
