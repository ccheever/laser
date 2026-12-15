// Stock-only reference. The joined K program never links this binary.
use exact_toolchain::{Refusal, Result};
use serde_json::{json, Value};
use std::io::{self, BufRead};
include!("reference.rs");
type Digest = [u8; 32];
type Floor = Option<(u64, Option<Digest>)>;
fn main() {
    for line in io::stdin().lock().lines() {
        let (test, mut args): (String, Vec<Value>) = serde_json::from_str(&line.unwrap()).unwrap();
        match args[0].as_str().unwrap() {
            "marker" => {
                let version = args[2].as_u64().unwrap();
                let name = match args[1].as_u64().unwrap() {
                    0 => active_marker_name(version),
                    1 => prev_targets_name(version),
                    2 => ts_targets_name(version),
                    _ => unreachable!(),
                };
                args.truncate(3);
                args.push(json!(name));
            }
            "merge" => {
                let ts = args[1].as_bool().unwrap();
                let mut expected: Floor = serde_json::from_value(args[2].clone()).unwrap();
                let seq = args[3].as_u64().unwrap();
                let hash: Option<Digest> = serde_json::from_value(args[4].clone()).unwrap();
                let r = if ts {
                    merge_timestamp_floor(&mut expected, seq, hash)
                } else {
                    let mut old = expected.map(|(s, h)| (s, h.unwrap()));
                    let r = merge_targets_floor(&mut old, seq, hash.unwrap());
                    expected = old.map(|(s, h)| (s, Some(h)));
                    r
                };
                args.truncate(5);
                args.push(json!(expected));
                args.push(json!(r.err().map(|e| (e.code, e.reason, e.remedy))));
            }
            _ => unreachable!(),
        }
        println!("{}", json!([test, args]));
    }
}
