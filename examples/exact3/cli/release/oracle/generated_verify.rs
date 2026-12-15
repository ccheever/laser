#![allow(dead_code, unused_imports)]
use exact_cli::table;
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
mod verify;
mod original {
    use exact_diag::Applicability;
    use serde_json::Value;
    include!("original.rs");
    pub fn one(s: &str) -> Option<Vec<String>> {
        replay_argv(s)
    }
    pub fn all(value: &Value) -> Vec<exact_op::Next> {
        replays(value)
    }
}
use serde_json::json;

fn main() {
    let mut x = 0xd74eb1779364157bu64;
    let mut draw = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let names = [
        "web",
        "ios",
        "macos",
        "android",
        "linux",
        "windows",
        "watchos",
        "tvos",
        "-",
        "--help",
        "",
        "node ",
        "node",
        "first last",
        "q\0",
        "😀",
        "α",
    ];
    let atoms = [
        " ", "\t", "\n", "\r", "x", "α", "🦀", "\0", "\u{1}", "/", "\\", "\"", " \"", "\\u263a",
        "\\u0000", "\\n", "-", "+", "0", "e",
    ];
    let mut accepted = 0;
    let mut documents = 0;
    for i in 0..1_000_000 {
        let name = names[draw() % names.len()];
        let mut value = String::new();
        for _ in 0..draw() % 13 {
            value.push_str(atoms[draw() % atoms.len()]);
        }
        let input = match draw() % 16 {
            0 => format!("open {name}"),
            1 => format!("press {name}"),
            2 => format!("open {value}"),
            3 => format!("press {value}"),
            4 => format!("type {name} {}", json!(&value)),
            5 => format!("type {value} {}", json!(name)),
            6 => format!("type {name} \"{value}\""),
            7 => format!("type {value} \"{}\" {value}", name),
            8 => format!("clock +{value}"),
            9..=11 => format!(
                "clock +{}{}.{}e{}",
                ["", "-", "+"][draw() % 3],
                draw(),
                draw(),
                (draw() % 960) as i32 - 480
            ),
            12 => format!("clock +{}", f64::from_bits(draw() as u64)),
            13 => format!("press node {value}"),
            14 => format!("back{value}"),
            _ => value,
        };
        let expected = original::one(&input);
        assert_eq!(verify::one(&input), expected, "case {i} {input:?}");
        accepted += usize::from(expected.is_some());
        if i % 31 == 0 {
            let good = json!({"verdict":"false","fact":name,"counterexample":{"inputs":["open -","back"]}});
            let candidate = json!({"verdict":"false","fact":input,"counterexample":{"inputs":["back",input,"press -"]}});
            let doc = json!({"claims":[good,candidate,1,null],"properties":[candidate,good]});
            assert_eq!(
                verify::probe(&doc, draw() % 2 == 1),
                original::all(&doc),
                "case {i} {doc}"
            );
            documents += 1;
        }
    }
    println!("1000000 {accepted} {documents}");
}
