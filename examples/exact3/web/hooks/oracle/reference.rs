#![allow(dead_code)]
mod events {
    pub mod reach {
        pub struct EdgeMargin;
    }
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
mod emission {
    include!(concat!(env!("RUST_TREE"), "/web/src/control/emission.rs"));
}

fn bytes(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn case(template: &str, pairs: &[(&str, &str)]) {
    let mut packed = vec![];
    for (name, value) in pairs {
        packed.extend((name.len() as u32).to_le_bytes());
        packed.extend((value.len() as u32).to_le_bytes());
        packed.extend(name.as_bytes());
        packed.extend(value.as_bytes());
    }
    let (n, result) = match emission::parts(template, pairs) {
        Ok(text) => (text.len() as i64, text),
        Err(error) => {
            let count = (1..=pairs.len()).find(|&i| emission::parts(template, &pairs[..i]).is_err()).unwrap();
            (-3 - count as i64, error)
        }
    };
    println!("parts\t{}\t{}\t{n}\t{}", bytes(template.as_bytes()), bytes(&packed), bytes(result.as_bytes()));
}
fn main() {
    let tests = include_str!(concat!(env!("RUST_TREE"), "/web/src/control_hooks_tests.rs"));
    let inputs = tests.split_once("for template in [").unwrap().1.split_once(']').unwrap().0;
    for input in inputs.split(", ") {
        case(input.trim_matches('"'), &[("visit", "")]);
    }
    case("", &[]);
    case("/*control.wrong*/", &[("visit", "")]);
    case("x/*control.a*/", &[("a", "/*control.b*/"), ("b", "✓")]);
    case("/*control.a*/", &[("a", ""), ("b", "")]);
    case("/*control.*/", &[("", "123456789012")]);
    let mut seed = 0xabc1u32;
    for len in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        case(&format!("{}/*control.visit*/end", seed), &[("visit", &"Z".repeat(len))]);
    }
}
