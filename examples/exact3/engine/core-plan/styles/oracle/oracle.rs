use exact_plan::{Plan, builder::PlanBuilder};
use exact_core_plan::THEME;

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn plan(word: &str, kind: u8) -> Plan {
    let mut builder = PlanBuilder::new(1, 1);
    builder.theme_token("none", "", word, kind, &[]);
    builder.finish().unwrap()
}

fn main() {
    original::extra();
    let fixture = include_str!(concat!(env!("RUST_TREE"), "/engine/core-plan/tests/hello/bound_display.rs"));
    let entry = fixture.split("unused.theme_entry(\"none\", \"\", \"").nth(1).unwrap().split('"').next().unwrap();
    for word in [entry, "#0AaFf9", "#12345678", "#12345", "#1234567", "#123456789", "#000000g0", "0000000",
        " #000000", "", "light-dark(#123456,#abcdef)", "light-dark( #12345678 ,\u{2002}#FfFfFf )",
        "light-dark(#123456,#123456", "light-dark(#123456)", "light-dark(,#abcdef)",
        "light-dark(#123456,)", "light-dark(#abcdef,#123456,)", "light-Dark(#abcdef,#123456)"] {
        for kind in [0, 1] {
            let p = plan(word, kind);
            for name in ["none", "nope"] {
                let answer = (THEME.colour)(&p, name);
                println!("colour\t{}\t{kind}\t{name}\t{}", hex(word), answer.map(hex).unwrap_or("-".into()));
            }
        }
    }
}
