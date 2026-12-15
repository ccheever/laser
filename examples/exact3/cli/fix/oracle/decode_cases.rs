#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("parse.rs");
mod decode;
use exact_diag::{Action, Applicability, Diagnostic, Fix, Range};
use serde_json::{json, Value};

fn case(i: u64) -> Value {
    let mut v = json!({"id":format!("test.{i}"),"severity":if i&1==1 {"warning"} else {"error"},
        "class":(["finding","usage","environment","internal"][(i as usize>>1)%4]),
        "doc":"\\t","fixes":[],"message":"é\n🚀\0","related":[],"consequences":[]});
    let mut n = i.wrapping_mul(0x2545_f491_4f6c_dd1d);
    n ^= n >> 31;
    let loc = json!({"start":n,"end":!n,"file":"a/🎲","column":u64::MAX,"line":0});
    if n & 8 != 0 {
        v["range"] = loc.clone();
    }
    if n & 16 != 0 {
        v["host_fact"] = json!({"host":"h","fact":"f"});
    }
    if n & 32 != 0 {
        v["related"] = json!([{"note":"⚡️","range":loc}]);
    }
    for (j, name) in ["lost", "expected", "actual"].iter().enumerate() {
        if n & (64 << j) != 0 {
            v[name] = json!(name);
        }
    }
    if n % 13 == 1 {
        v["consequences"] = json!([v]);
    }
    if n & 1 != 0 {
        let which = ["possibly-wrong", "none", "machine-applicable"][n as usize % 3];
        let action = if n & 2 == 0 {
            json!({"kind":"command","argv":["exact","help","☀"]})
        } else {
            json!({"kind":"edit","files":[{"file":"a","revision":"h","replacements":[
                {"start":n,"end":n,"text":"a"},{"start":0,"end":u64::MAX,"text":""}]}]})
        };
        v["fixes"] = json!([{"title":"A","action":action,"applicability":which}]);
    }
    let mut roots = if n % 11 == 0 {
        json!([v, v])
    } else {
        json!([v])
    };
    let item = &mut roots[0];
    match i % 24 {
        0 => item["other"] = json!(false),
        1 => item["class"] = json!("BUG"),
        2 => item["range"] = json!({"start":0}),
        3 => {
            item["fixes"] = json!([{"title":"B","applicability":"none","action":{"kind":"edit","files":[],"argv":[]}}])
        }
        4 => item["related"] = json!([null]),
        5 => item["consequences"] = json!([{"id":"bad"}]),
        6 => item["range"] = json!({"file":"p","start":-1,"end":1,"column":2,"line":3}),
        7 => item["actual"] = json!(true),
        8 => {
            item.as_object_mut().unwrap().remove("doc");
        }
        9 => item["severity"] = json!(0),
        10 => {
            item["fixes"] = json!([{"title":"B","applicability":"sometimes","action":{"kind":"edit","files":[]}}])
        }
        11 => item["host_fact"] = json!({"host":"h","fact":21}),
        _ => (),
    }
    roots
}

fn main() {
    let mut accepted = 0;
    let mut refused = 0;
    for i in 0..1_000_000u64 {
        let value = case(i);
        let mut bytes = serde_json::to_vec(&value).unwrap();
        if i % 19 == 0 {
            bytes = String::from_utf8(bytes)
                .unwrap()
                .replace("\"id\"", r#""i\u0064""#)
                .into_bytes();
        }
        let expected = serde_json::from_value::<Vec<Diagnostic>>(value).ok();
        let actual = decode::records(&bytes);
        assert_eq!(expected, actual, "input {i}");
        if expected.is_some() {
            accepted += 1;
        } else {
            refused += 1;
        }
        if i < 96 {
            println!(
                "{}",
                json!([20, String::from_utf8(bytes).unwrap(), expected])
            );
        }
    }
    for args in [
        vec![],
        vec![""],
        vec!["a", "a"],
        vec!["exact", "\n", "\0", "\t", "é", "🎲"],
    ] {
        let bytes = serde_json::to_vec(&args).unwrap();
        assert_eq!(decode::arguments(&bytes), args);
        println!("{}", json!([29, String::from_utf8(bytes).unwrap(), args]));
    }
    println!("{}", json!({"accepted":accepted,"refused":refused}));
}
