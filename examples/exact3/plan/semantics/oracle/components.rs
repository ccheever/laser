use exact_plan::{builder::PlanBuilder, *};
include!("projection.rs");
fn answer(p: &Plan) -> u64 {
    match p.validate_semantics() {
        Ok(()) => 0,
        Err(PlanError::BadReference { table, row, field }) => {
            let (id, f): (u64, u64) = include!("fields.rs");
            (14u64 << 48) | (id << 40) | (f << 32) | row as u64
        }
        e => panic!("{e:?}"),
    }
}
fn emit(p: &Plan, op: u32, id: u32, expected: u64) {
    let data = sem_rows(p);
    if p.component_defs.len() == 20_000 {
        assert!(!std::path::Path::new("chain.bin").exists());
        std::fs::write("chain.bin", &data).unwrap();
        std::fs::write("chain.count", p.component_defs.len().to_string()).unwrap();
        std::fs::write("chain.txt", expected.to_string()).unwrap();
        return;
    }
    let bytes = data
        .iter()
        .map(|b| format!("\\x{b:02x}"))
        .collect::<String>();
    println!("plan_semantics_component_call(data: b\"{bytes}\", op: {op}, id: {id})=={expected}");
}
fn validate(p: &Plan) {
    emit(p, 0, 0, answer(p))
}
fn pair(v: Option<(ComponentDefsId, u32)>) -> u64 {
    v.map_or(u64::MAX, |(d, k)| d.0 as u64 | ((k as u64) << 32))
}
fn main() {
    include!("query.rs");
}
