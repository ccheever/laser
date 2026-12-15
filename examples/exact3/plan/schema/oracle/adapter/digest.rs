use schema_rows::schema;
use serde_json::Value;

fn compute(v: &Value, mode: u32) -> u64 {
    let input = serde_json::to_vec(v).unwrap();
    let n = input.len() + 64;
    let mut answer = [0];
    let status = schema::plan_schema_digest(
        &input,
        mode,
        0,
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n * 2],
        &mut answer,
    )
    .unwrap();
    assert_eq!(status, 0);
    answer[0]
}
#[allow(dead_code)]
pub fn digest(v: Value) -> u64 {
    compute(&v, 0)
}
#[allow(dead_code)]
pub fn core_abi_digest(v: Value) -> u64 {
    compute(&v, 1)
}
pub fn table_digest(t: &Value, ops: &Value) -> u64 {
    compute(&serde_json::json!({"tables":[t],"opcodes":ops}), 2)
}
