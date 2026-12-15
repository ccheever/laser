use exact_plan::{builder::PlanBuilder, PlanError};

fn main() {
    for (index, (surface, entry)) in [
        ("", ""),
        ("gui", ""),
        ("terminal", ""),
        ("terminaL", ""),
        ("terminal", "named"),
        ("", "named"),
    ]
    .iter()
    .enumerate()
    {
        let mut p = PlanBuilder::new(1, 2).finish().unwrap();
        p.surface = (*surface).into();
        p.snapshot_entry = (*entry).into();
        p.strings.push("β");
        let expected = match p.redecode() {
            Ok(owned) => {
                assert_eq!(owned, p);
                "PLAN_OK"
            }
            Err(PlanError::WrongEntry) => "PLAN_WRONG_ENTRY",
            other => panic!("{other:?}"),
        };
        let data = p
            .encode()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("pub fn test_plan_redecode_{index}() -> bool:\n\treturn plan_redecode_case(data: b\"{data}\", surface: b\"{surface}\", tag: {expected}, count: {})",p.strings.len());
    }
}
