use super::{parse, Parser};
use crate::{clock::field, emit};
use exact_game_playtest::{FactValue, PlaytestError::InvalidJson, StopOn};

fn refusal(code: u8, message: &str) {
    let mut row = vec![code];
    field(
        &mut row,
        match code {
            40 => b"bad",
            130 => b"item",
            _ => b"",
        },
    );
    row.extend(message.as_bytes());
    emit("reason", &row);
}

pub fn run() {
    for s in [
        "true",
        "1",
        "-1",
        "null",
        "[]",
        "{}",
        "0",
        "2.125",
        "1e64",
        "16777219",
        "9223372036854775807",
        "-9223372036854775808",
        "4611686293305294849",
        r#""a""#,
    ] {
        let v = Parser::parse(s).unwrap();
        let mut row = vec![];
        field(&mut row, s.as_bytes());
        for r in [
            v.as_bool("v").map(|b| b as u64),
            v.as_i64("v").map(|n| n as u64),
            v.as_f32("v").map(|f| f.to_bits() as u64),
            v.as_u64("v"),
        ] {
            row.push(r.is_ok() as u8);
            row.extend(r.unwrap_or_default().to_le_bytes());
        }
        emit("read", &row);
    }
    for s in [
        "", "AA", "ab01ff", "+A", "A", "Z1", "é", "AéA", "++", "10+f",
    ] {
        let mut row = vec![];
        field(&mut row, s.as_bytes());
        match parse::hex_decode(s) {
            Ok(bytes) => {
                row.push(0);
                row.extend(bytes);
            }
            Err(InvalidJson(msg)) => row.push(if msg.starts_with("odd") {
                2
            } else if msg.ends_with("UTF-8") {
                3
            } else {
                4
            }),
            _ => panic!(),
        }
        emit("unhex", &row);
    }
    for s in [
        r#"{}"#,
        r#"{"observe":[],"view":-1}"#,
        r#"{"observe":["facts","audio","facts"],"view":4294967297}"#,
        r#"{"observe":["events","looks","state","screenshot","facts_delta"]}"#,
        r#"{"observe":3}"#,
        r#"{"observe":[0]}"#,
        r#"{"observe":["item"]}"#,
        r#"{"observe":[],"observe":["audio"]}"#,
        r#"{"filter":{}}"#,
        r#"{"filter":{"entity":[1,9],"max_entries":0,"overlay_only":true}}"#,
        r#"{"filter":{"entity":1}}"#,
        r#"{"filter":{"entity":[]}}"#,
        r#"{"filter":{"entity":[0,-1]}}"#,
        r#"{"filter":{"entity":[null,0]}}"#,
        r#"{"filter":[]}"#,
        r#"{"filter":{"overlay_only":1}}"#,
        r#"{"filter":{"max_entries":-1}}"#,
        r#"{"filter":{"max_entries":3}}"#,
    ] {
        let v = Parser::parse(s).unwrap();
        let o = v.as_obj().unwrap();
        let mut row = vec![];
        field(&mut row, s.as_bytes());
        let mut d = [0u64; 7];
        match parse::parse_inline_observe_spec(o) {
            Ok(None) => {}
            Ok(Some((mask, view))) => {
                d[0] = 1;
                d[1] = mask.0 as u64;
                d[2] = view.0 as u64;
            }
            Err(InvalidJson(m)) => {
                d[0] = if m.starts_with("view") {
                    3
                } else if m.starts_with("mask[]") {
                    129
                } else if m.starts_with("mask") {
                    128
                } else {
                    130
                };
                refusal(if d[0] == 3 { 66 } else { d[0] as u8 }, &m);
            }
            _ => panic!(),
        }
        match parse::parse_filter(o.get(&"filter".into())) {
            Ok(filter) => {
                if let Some(exact_game_core::Owner::Entity(e)) = filter.owner {
                    d[3] = 1;
                    d[4] = e.index as u64;
                    d[5] = e.generation as u64;
                }
                if filter.overlay_only {
                    d[3] |= 2;
                }
                if let Some(n) = filter.max_entries {
                    d[3] |= 4;
                    d[6] = n as u64;
                }
            }
            Err(InvalidJson(m)) => {
                d[3] = 8 + [
                    "entity must be an",
                    "entity must be [",
                    "entity[0]",
                    "entity[1]",
                    "expected",
                    "overlay",
                    "max",
                ]
                .iter()
                .position(|k| m.starts_with(k))
                .unwrap() as u64;
                refusal(43 + d[3] as u8, &m);
            }
            _ => panic!(),
        }
        for x in d {
            row.extend(x.to_le_bytes());
        }
        emit("args", &row);
    }
    for s in [
        "0",
        "{}",
        r#"{"ticks":-1}"#,
        r#"{"ticks":4,"event":"a"}"#,
        r#"{"event":0}"#,
        r#"{"event":"ok"}"#,
        r#"{"paused_is":1}"#,
        r#"{"paused_is":true}"#,
        r#"{"fact_changed":0}"#,
        r#"{"fact_changed":"k"}"#,
        r#"{"any":[{"ticks":3}]}"#,
        r#"{"any":false}"#,
        r#"{"fact_threshold":null}"#,
        r#"{"fact_threshold":{}}"#,
        r#"{"fact_threshold":{"key":1}}"#,
        r#"{"fact_threshold":{"key":"x"}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":0}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":"bad"}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":"ge"}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":"le","int":true}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":"ne","milli":1.0}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":"lt","int":-42}}"#,
        r#"{"fact_threshold":{"key":"x","cmp":"gt","int":1,"milli":2}}"#,
    ] {
        let v = Parser::parse(s).unwrap();
        let mut row = vec![];
        field(&mut row, s.as_bytes());
        let mut d = [0u64; 5];
        let mut name = String::new();
        match parse::parse_stop(&v) {
            Ok(stop) => match stop {
                StopOn::Ticks(n) => d[1] = n,
                StopOn::Event(s) => {
                    d[0] = 1;
                    name = s;
                }
                StopOn::PausedIs(b) => {
                    d[0] = 2;
                    d[1] = b as u64;
                }
                StopOn::FactChanged(s) => {
                    d[0] = 3;
                    name = s;
                }
                StopOn::FactThreshold { key, cmp, value } => {
                    name = key;
                    d[0] = 4;
                    d[2] = cmp as u64;
                    (d[3], d[4]) = match value {
                        FactValue::Int(n) => (1, n as u64),
                        FactValue::Milli(n) => (2, n as u64),
                        _ => panic!(),
                    };
                }
                StopOn::Any(a) => {
                    d[0] = 5;
                    d[1] = a.len() as u64;
                }
            },
            Err(InvalidJson(m)) => {
                let codes = [
                    "expected JSON",
                    "ticks",
                    "event",
                    "paused",
                    "fact_changed",
                    "missing 'key'",
                    "key",
                    "missing 'cmp'",
                    "cmp",
                    "unknown cmp",
                    "missing 'int'",
                    "int",
                    "milli",
                    "unrecognized",
                    "any",
                ];
                d[0] = 7 + codes.iter().position(|s| m.starts_with(s)).unwrap() as u64;
                refusal(24 + d[0] as u8, &m);
            }
            _ => panic!(),
        }
        for x in d {
            row.extend(x.to_le_bytes());
        }
        row.extend(name.as_bytes());
        emit("predicate", &row);
    }
}
