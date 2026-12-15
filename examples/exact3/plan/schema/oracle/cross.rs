// Compare all three modes across scalar, object and array names, including
// equal numeric zeros with different signs and distinct prose-only objects.
mod digest;
include!(env!("SCHEMA_BINDINGS"));
use serde_json::{json, Value};
fn main() {
    let vs = json!([null,{},true,false,"x","",0,0.0,-0.0,[],[0.0],[-0.0],{"x":0.0},{"x":-0.0},{"_a":0},{"_a":1},"z","b","\\","\""]);
    let mut count = 0;

    for name in vs.as_array().unwrap() {
        for ext in vs.as_array().unwrap() {
            for t in [
                json!({"name":name}),
                json!({"name":name,"opcodes":[2],"Z":true,"_gone":1,"zz":0}),
                json!({"name":name,"A":1,"_gone":2,"z":3}),
                json!({"Z":0,"_gone":1}),
                json!({"_gone":1,"zz":2}),
                json!({"_a":1,"_b":2}),
                json!({"opcodes":false}),
                json!({"_":1,"opcodes":null}),
                Value::Null,
            ] {
                let v = json!({"tables":[t],"opcodes":[{"format_extension":ext,"A":"keep","_remove":1},null,{"format_extension":name},{}]});
                let raw = serde_json::to_vec(&v).unwrap();
                for mode in 0..3 {
                    let want = match mode {
                        0 => digest::digest(v.clone()),
                        1 => digest::core_abi_digest(v.clone()),
                        _ => digest::table_digest(&t, &v["opcodes"]),
                    };
                    let mut result = [0];
                    let status = ffi::plan_schema_digest(
                        &raw,
                        mode,
                        0,
                        &mut [0; 2048],
                        &mut [0; 2048],
                        &mut [0; 2048],
                        &mut result,
                    )
                    .unwrap();
                    count += 1;
                    assert_eq!((status, result[0]), (0, want), "mode {mode} input {v}");
                }
            }
        }
    }
    println!("{count}");
}
