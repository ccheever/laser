#![allow(dead_code, unused_imports)]
use exact_cli::table;
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
mod verify;
use exact_op::Next;
use serde_json::{json, Value};

fn sample(inputs: Value) -> Value {
    json!({"verdict":"false","fact":"page safe α","counterexample":{"inputs":inputs}})
}
fn answer(result: &Value) -> Vec<Next> {
    #[cfg(typed)]
    {
        let rows = verify::probe(result, false);
        assert_eq!(rows, verify::probe(result, true));
        rows
    }
    #[cfg(not(typed))]
    verify::probe(result, false)
}
fn main() {
    let mut inputs = vec![
        "",
        "back",
        "back ",
        "Back",
        "open",
        "open ",
        "open home",
        "open -",
        "open --help",
        "open -1",
        "open first last",
        "press ",
        "press -",
        "press --help",
        "press node",
        "press node ",
        "press node 1",
        "press node 1 x",
        "press  node 1",
        "press α",
        "press \0",
        "press title\0",
        "type",
        "type title",
        "type title \"x\"",
        "type title \"\\u0000\"",
        "type first last \"hello there\"",
        "type - \"--help\"",
        "type -- \"x\"",
        "type  \"\"",
        "type x null",
        "type x \"a\" \"b\"",
        "type \"x\" \"a\\\"b\"",
        "type x \"a\"   \n",
        "type x \"a\" junk",
        "type x \"\\uD800\"",
        "type x \"\\uD83D\\uDE80\"",
        "type x \"\n\"",
        "type x \"\\/\"",
        "type node 1 \"☃\"",
        "type x \"\\n\\t\"",
        "type x \"abc",
        "type x \"\" \"\"",
        "type \0 \"A\"",
        "type a \"\\u00e9\"",
        "clock +0",
        "clock +1",
        "clock 1",
        "clock -1",
        "clock ++1",
        "clock +-1",
        "clock +-0",
        "clock +.1",
        "clock +1.",
        "clock +1e+3",
        "clock +1e-999",
        "clock +-1e-999",
        "clock +inf",
        "clock +NaN",
        "clock +1e999",
        "clock +1e308",
        "clock +1e309",
        "clock +",
        "clock +1_000",
        "clock + 1",
        "clock +1 ",
        "other x",
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    for name in table::HOSTS {
        inputs.extend([
            format!("press {name}"),
            format!("open {name}"),
            format!("type {name} \"x\""),
        ]);
    }
    let valid = sample(json!([
        "open /",
        "back",
        "clock +1e3",
        "press -",
        "type id \"abc\""
    ]));
    let bad = sample(json!(["back", "press node 5", "open /"]));
    let mut documents = vec![
        Value::Null,
        json!({}),
        json!([]),
        json!({"claims":"false"}),
        json!({"claims":[null,3,"error",[],{}]}),
        json!({"claims":[valid]}),
        json!({"properties":[valid]}),
        json!({"claims":[valid,bad,valid],"properties":[bad,valid]}),
        json!({"claims":[sample(json!(["back",0])),sample(json!([])),sample(json!(true))]}),
        json!({"claims":[{"verdict":"false","counterexample":{"inputs":["back"]}},{"verdict":false,"fact":1,"counterexample":{"inputs":["open -"]}}]}),
        json!({"claims":[{"verdict":"false","fact":123,"counterexample":{"inputs":["back"]}}]}),
        json!({"claims":[{"verdict":"false","fact":"\"\n🎉","counterexample":{"inputs":["open x","press hello"]}}]}),
        json!({"properties":[sample(json!(["back","back","back","back","back","back","back","back"]))]}),
        json!({"claims":[{"verdict":"true","counterexample":{"inputs":["back"]}},valid,{"verdict":"unknown","fact":"z"}]}),
    ];
    for s in &inputs {
        documents.push(json!({"properties":[sample(json!(["back",s,"press x"]))]}))
    }
    if let Some(task) = std::env::args().nth(1) {
        let loops = if task == "argv" { 128 } else { 16 };
        let mut count = 0;
        let start = std::time::Instant::now();
        for _ in 0..loops {
            if task == "argv" {
                for s in &inputs {
                    count += std::hint::black_box(verify::one(std::hint::black_box(s))).is_some()
                        as usize
                }
            } else {
                for s in &documents {
                    count +=
                        std::hint::black_box(verify::probe(std::hint::black_box(s), false)).len()
                }
            }
        }
        assert!(count > 0);
        println!(
            "{} {}",
            start.elapsed().as_nanos(),
            loops
                * (if task == "argv" {
                    inputs.len()
                } else {
                    documents.len()
                })
        );
        return;
    }
    for s in &inputs {
        println!("{}", json!(["argv", s, verify::one(s)]))
    }
    for doc in &documents {
        println!("{}", json!(["replays", doc, answer(doc)]))
    }
}
