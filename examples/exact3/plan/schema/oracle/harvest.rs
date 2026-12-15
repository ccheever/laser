#[path = "digest.rs"]
mod digest;
use exact_plan as plan;
use serde_json::Value;
use std::fmt::Write;

fn literal(b: &[u8]) -> String {
    let mut s = String::from("b\"");
    for x in b {
        write!(s, "\\x{x:02x}").unwrap();
    }
    s.push('"');
    s
}

fn main() {
    let value: Value = serde_json::from_slice(include_bytes!("format.json")).unwrap();
    let i = plan::table_id::LIST_MAXIMA as usize;
    let mut row = value["tables"][i].clone();
    for edit in 0..2 {
        if edit != 0 {
            row["fields"][0]["codec"] = "u16".into();
        }
        let expected = digest::table_digest(&row, &value["opcodes"]);
        assert_eq!(edit == 0, expected == plan::table_id::table_digest(i as u8));
        let mut msg = b"EXACT.PLAN.TABLE.SHA256.V1\0".to_vec();
        row.as_object_mut().unwrap().retain(|k,_| !k.starts_with('_'));
        msg.extend(serde_json::to_vec(&row).unwrap());
        println!("pub fn test_plan_hash_{edit}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_schema_hash({})=={expected}", literal(&msg));
    }
}
