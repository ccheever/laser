// Reuse the real word and boundary functions with just the plan fields
// they access. These synthetic plans exceed Forma's publication limits.
use super::hex;
use std::collections::{BTreeMap, BTreeSet};

type Tuples = BTreeSet<u32>;
#[derive(Default)]
struct Census {
    ink_order: &'static str,
    mode_css: BTreeMap<(String, usize), String>,
}
struct Axis {
    name: usize,
    values: usize,
}
struct Plan {
    axes: Vec<Axis>,
    strings: Vec<String>,
    theme: Vec<()>,
}
impl Plan {
    fn str(&self, index: usize) -> &str {
        &self.strings[index]
    }
}
fn quote(word: &str) -> String {
    // The generated words are ASCII with no JSON or script escapes.
    assert!(word
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b" =".contains(&c)));
    format!("\"{word}\"")
}
include!("axis_reference.rs");

pub fn edges() {
    for (n, values) in [
        (31, "x|y"),
        (32, "x|y"),
        (33, "x|y"),
        (21, "x|y|z"),
        (70, "x|y"),
    ] {
        let mut strings: Vec<_> = (0..n).map(|i| format!("n{i}")).collect();
        strings.push(values.to_owned());
        let plan = Plan {
            axes: (0..n).map(|name| Axis { name, values: n }).collect(),
            strings,
            theme: vec![],
        };
        let data = hex(&axes(&plan));
        for t in [0, 5, 999999, u32::MAX] {
            let answer = words(&plan, t).join(" ");
            println!(
                "web_modes_words\tx{data}\tn{t}\tx{}",
                hex(answer.as_bytes())
            );
        }
        let tuples = Tuples::from([0, 1]);
        let mut census = Census::default();
        let mut result = boundary_ink(&plan, &tuples, "--ink", "inherit", &mut census);
        for ((selector, _), rule) in census.mode_css {
            result.push('\0');
            result.push_str(&selector);
            result.push('\0');
            result.push_str(&rule);
        }
        println!(
            "web_modes_boundary\tx{data}\tx2d2d696e6b\tx696e6865726974\tx0000000001000000\tx{}",
            hex(result.as_bytes())
        );
    }
    // Empty identifiers are outside Forma. Exercise both decode boundaries
    // anyway, using the same literal and dynamic JS forms as the setter.
    for (axis, values, a, v, expected) in [
        ("a", "x|y|", "a", "", r#"mode.word=["a="];"#),
        ("a", "x|y", "a", "", r#"setMode(mode,"a","");"#),
        ("", "x|y", "", "x", r#"mode.word=["=x"];"#),
        ("a", "x|y", "", "x", r#"setMode(mode,"","x");"#),
    ] {
        let plan = Plan {
            axes: vec![Axis { name: 0, values: 1 }],
            strings: vec![axis.into(), values.into()],
            theme: vec![],
        };
        println!(
            "web_modes_setter\tx{}\tn0\tx{}\tx{}\tx{}",
            hex(&axes(&plan)),
            hex(quote(a).as_bytes()),
            hex(quote(v).as_bytes()),
            hex(expected.as_bytes())
        );
    }
}
