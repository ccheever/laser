// Compile the stock schema types and generator in the oracle only.
// The production side receives the original bytes.
#![allow(dead_code)]
use serde::Deserialize;
use std::fmt::Write as _;
include!("../../schema/build/schema_types.rs");
include!("../build/codec.rs");
include!("../build/rare.rs");
include!("../build/validate.rs");
include!("../build/cold.rs");
include!("driver.inc");
include!("candidate.inc");

fn main() {
    let blank = serde_json::json!({
        "schemaVersion": 0, "nodeTypes": [], "ariaRoles": [], "props": [], "enums": {},
        "styles": [], "opcodes": [], "symbols": [], "symbolAliases": [], "symbolGlyphs": [],
        "materials": [], "buttonStyles": [], "colors": [], "textStyleBodies": [],
        "textStyles": [], "lengths": [], "lengthRamps": [], "metrics": [], "scale": [],
        "controls": [], "roles": []
    })
    .to_string();
    let mut seed = 0x261215u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut passed = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        let j = next();
        let mut raw = if i % 8 == 0 {
            let depth = if i == 0 {
                8192
            } else {
                (next() % 160) as usize
            };
            let (op, close) = if j & 1 == 0 {
                ("[", "]")
            } else {
                ("{\"q\":", "}")
            };
            let value = format!("{}{}{}", op.repeat(depth), next(), close.repeat(depth));
            let json=match j%10{
                8=>blank.replace("\"scale\":[]",&format!("\"scale\":[[{value}]]")),
                0=>blank.replace("\"props\":[]",&format!(r#""props":[{{"id":1,"kind":"x","name":"y","extra":{value}}}]"#)),
                1=>blank.replace("\"nodeTypes\":[]",&format!(r#""nodeTypes":[{{"id":1,"name":"a","extra":{value}}}]"#)),
                2=>blank.replace("\"enums\":{}",&format!(r#""enums":{{"x":{{"values":[],"default":"","extra":{value}}}}}"#)),
                3=>blank.replace("\"styles\":[]",&format!(r#""styles":[{{"field":"a","codec":"dimension","default":"auto","bit":0,"extra":{value}}}]"#)),
                4=>blank.replace("\"styles\":[]",&format!(r#""styles":[{{"field":"a","codec":"f32","default":0,"bit":0,"hosts":[{{"host":"x","fidelity":"y","why":"z","unknown":{value}}}]}}]"#)),
                5=>blank.replace("\"opcodes\":[]",&format!(r#""opcodes":[{{"id":1,"name":"a","extra":{value}}}]"#)),
                _=>format!("{{\"extra\":{value},{}", &blank[1..])
            };
            json.into_bytes()
        } else {
            let mut data = blank.as_bytes().to_vec();
            let at = next() as usize % data.len();
            match i % 8 {
                1 => data.truncate(at),
                2 => data[at] = j as u8,
                3 => data.insert(at, (j % 32) as u8),
                4 => data
                    .splice(at..at, b"\r\n\t".iter().copied())
                    .for_each(drop),
                5 => data
                    .splice(at..at, format!("[{}]", next()).bytes())
                    .for_each(drop),
                6 => {
                    data = blank
                        .replace(
                            "\"schemaVersion\":0",
                            &format!("\"schemaVersion\":{},\"schemaVersion\":0", next()),
                        )
                        .into_bytes()
                }
                _ => {
                    data = format!(
                        "{{\"ignored\":{}{}",
                        "[".repeat((next() % 97) as usize),
                        next()
                    )
                    .into_bytes()
                }
            }
            data
        };
        if i % 23 == 1 {
            raw = vec![i as u8]
        }
        let original = std::str::from_utf8(&raw)
            .ok()
            .and_then(|s| serde_json::from_str::<Schema>(s).ok())
            .map(|v| generate(&v).into_bytes());
        let answer = std::panic::catch_unwind(|| raw_generate(&raw))
            .unwrap_or_else(|_| panic!("trap on {i} {raw:?}"));
        if original != answer {
            panic!(
                "schema difference at {i} for {raw:?}, Rust {:?} K {:?}",
                original.as_ref().map(Vec::len),
                answer.as_ref().map(Vec::len)
            )
        }
        if original.is_some() {
            passed += 1
        } else {
            refused += 1
        }
    }
    println!("{passed} {refused}");
}
