use contract_syntax::{self as cs, state};
use std::collections::BTreeSet;

fn lit(bytes: impl AsRef<[u8]>) -> String {
    let mut s = String::from("b\"");
    for &x in bytes.as_ref() {
        match x {
            32..=126 if x != 34 && x != 92 => s.push(x as char),
            _ => s.push_str(&format!("\\x{x:02x}")),
        }
    }
    s + "\""
}
fn decode(s: &str) -> String {
    let bytes = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}
fn state_calls(cases: &mut BTreeSet<String>) {
    let mut call = |op: &str, a: &str, b: &str| {
        let test = match op {
            "state_of" => {
                let split = state::state_of(a).map_or(u32::MAX, |(s, p)| {
                    assert_eq!(a, format!(":{s} {p}"));
                    u32::try_from(s.len() + 1).unwrap()
                });
                format!("cs_state_of({})=={split}", lit(a))
            }
            "state_attr" | "part_attr" => {
                let state = op == "state_attr";
                let expected = if state {
                    state::state_attr(a, b)
                } else {
                    cs::part_attr(a, b)
                };
                format!(
                    "cs_tree_test_attr(mode: {}, a: {}, b: {}, expected: {})",
                    state as u8,
                    lit(a),
                    lit(b),
                    lit(expected)
                )
            }
            _ => panic!(),
        };
        cases.insert(test);
    };
    for (op, a, b) in captured() {
        if matches!(op.as_str(), "state_of" | "state_attr" | "part_attr") {
            call(&op, &a, &b)
        }
    }
    for s in state::STATES {
        call("state_of", &format!(":{s} "), "");
        call("state_of", &format!(":{s} a b"), "");
        call("state_attr", &format!(":{s}"), "é");
    }
    for a in [
        "",
        ":",
        ":hover",
        ": hover",
        "::active x",
        ":active! x",
        ":focus x",
        ":hover\tx",
        ":Active x",
        "xhover x",
        ":active\0 x",
        cs::PLACEHOLDER_COLOR,
    ] {
        call("state_of", a, "");
    }
    for op in ["state_attr", "part_attr"] {
        for (a, b) in [
            ("", ""),
            ("é", " a"),
            ("x\0", "y"),
            ("::placeholder", "color"),
        ] {
            call(op, a, b);
        }
    }
    cases.insert(format!(
        "base_compare(a: CS_PLACEHOLDER_COLOR, b: {})==0",
        lit(cs::PLACEHOLDER_COLOR)
    ));
    cases.insert(format!(
        "base_compare(a: CS_STATES, b: {})==0",
        lit(state::STATES.join("\0") + "\0")
    ));
}
include!("controls.rs");
include!("meta.rs");
include!("ast.rs");
#[allow(dead_code)]
mod ffi_tree {
    include!(env!("TREE_ABI"));
}
include!("records.rs");
fn captured() -> Vec<(String, String, String)> {
    std::fs::read_to_string("unique")
        .unwrap()
        .lines()
        .map(|line| {
            let args: Vec<_> = line.split(' ').collect();
            (args[0].to_string(), decode(args[1]), decode(args[2]))
        })
        .collect()
}
fn inputs(cases: &mut BTreeSet<String>) {
    let mut extents = Vec::new();
    for (op, a, b) in captured() {
        let expr = match op.as_str() {
            "state_of" | "state_attr" | "part_attr" => continue,
            "forms" => {
                // metadata() supplies the full 16-way census.
                assert_eq!(a.len(), 4);
                assert!(a.bytes().all(|x| matches!(x, b'0' | b'1')));
                continue;
            }
            "extent" => {
                let args = a
                    .split(',')
                    .map(|n| n.parse::<u32>().unwrap())
                    .collect::<Vec<_>>();
                extents.extend([
                    args[0],
                    args[1],
                    args[2],
                    if b == "1" { args[2] - 1 } else { u32::MAX },
                ]);
                continue;
            }
            "outcome" => format!(
                "cs_outcome_variant_from_name({})=={}",
                lit(&a),
                cs::OutcomeVariant::from_name(&a).map_or(u32::MAX, |v| v as u32)
            ),
            "edits_text" => format!("cs_edits_text({})=={}", lit(&a), cs::edits_text(Some(&a))),
            name => {
                let id = if name.ends_with("_other") { 4 } else { 7 };
                let p = Span::point(1, 1);
                let value = if id == 4 {
                    Expr::None(p)
                } else {
                    Expr::Ident(b.clone(), p)
                };
                let method = name.trim_end_matches("_other");
                let expected = match method {
                    "is_scroll_document" => cs::is_scroll_document(&a, &value),
                    "is_input_multiple" => cs::is_input_multiple(&a, &value),
                    "is_input_switch" => cs::is_input_switch(&a, &value),
                    _ => panic!("unknown operation {name}"),
                };
                format!(
                    "cs_{method}(tag: {}, variant: {id}, word: {})=={expected}",
                    lit(a),
                    lit(b)
                )
            }
        };
        cases.insert(expr);
    }
    for row in extents.chunks(128) {
        cases.insert(format!("cs_tree_test_ranges({})", words(row)));
    }
}
fn main() {
    let mut cases = BTreeSet::new();
    state_calls(&mut cases);
    inputs(&mut cases);
    spelling(&mut cases);
    control_vectors(&mut cases);
    metadata(&mut cases);
    ast_vectors(&mut cases);
    records::vectors(&mut cases);
    for (i, batch) in cases.into_iter().collect::<Vec<_>>().chunks(24).enumerate() {
        println!("pub fn test_cs_tree_vector_{i}() -> bool:");
        for expr in batch {
            println!("  if not ({expr}): return false");
        }
        println!("  return true");
    }
}
fn spelling(cases: &mut BTreeSet<String>) {
    let mut add = |a: &[u8], b: &[u8]| {
        cases.insert(format!(
            "cs_one_spelling_edit(a: {}, b: {})=={}",
            lit(a),
            lit(b),
            cs::one_spelling_edit(a, b)
        ));
    };
    for (a, b) in [
        ("", ""),
        ("", "a"),
        ("ab", ""),
        ("ab", "abc"),
        ("ab", "ab"),
        ("ab", "aXb"),
        ("ab", "ba"),
        ("abc", "bax"),
        ("abc", "acd"),
        ("abc", "acb"),
        ("abc", "cab"),
        ("abc", "adc"),
        ("abc", "aecb"),
        ("abc", "AbC"),
        ("@", "`"),
        ("a\0", "a"),
        ("é", "e"),
        ("a\u{7f}", "ax"),
    ] {
        add(a.as_bytes(), b.as_bytes());
        add(b.as_bytes(), a.as_bytes());
    }
    for n in 63..=65 {
        for m in 63..=65 {
            let mut a = vec![b'a'; n];
            if n == m {
                a[0] = b'b';
            }
            add(&a, &vec![b'a'; m]);
        }
    }
    add(&[128], &[0]);
    add(&[0], &[128]);
    let mut seed = 0x5eed_u32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut a = seed.to_le_bytes().map(|x| b'a' + x % 4);
        let b = a;
        a.swap((seed % 4) as usize, (seed >> 30) as usize);
        add(&a, &b);
    }
    for (name, items) in [
        ("", vec![]),
        ("x", vec![""]),
        ("cat", vec!["cat"]),
        ("cat", vec!["cut", "cut"]),
        ("cat", vec!["Cat", "CaT", "bat"]),
        ("cat", vec!["cut", "Cat", "Cat"]),
        ("cat", vec!["cat", "cut", "bat"]),
        ("ab", vec!["ba"]),
        ("ab", vec!["bb", "a"]),
        ("éA", vec!["éa"]),
        ("ABC", vec!["abc", "abc"]),
        ("@", vec!["`", "x"]),
        ("a", vec!["a", "ab"]),
        ("z", vec!["Z"]),
        ("az", vec!["AZ", "az"]),
    ] {
        let expected = cs::suggestion(name, items.iter().copied()).map_or(u32::MAX, |word| {
            items
                .iter()
                .rposition(|&s| s == word)
                .unwrap()
                .try_into()
                .unwrap()
        });
        let sizes = items
            .iter()
            .map(|s| u8::try_from(s.len()).unwrap())
            .collect::<Vec<_>>();
        cases.insert(format!(
            "cs_tree_test_suggestion(name: {}, text: {}, lengths: {}, expected: {expected})",
            lit(name),
            lit(items.concat()),
            lit(sizes)
        ));
    }
}
