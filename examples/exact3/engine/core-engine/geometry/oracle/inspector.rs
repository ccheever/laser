use exact_plan::{Plan, PlanError, RoutePresentation, table_id};
use std::io::Write;

fn record(value: serde_json::Value) {
    let mut file = std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("CE_INSPECTOR").unwrap()).unwrap();
    writeln!(file, "{}", value).unwrap();
}

fn decode(data: &[u8]) -> Result<Plan, PlanError> {
    let result = Plan::decode(data);
    let error = match &result {
        Ok(_) => None,
        Err(PlanError::BadReference { table: "route_inspectors", row, field: "route" }) => Some(*row),
        Err(e) => panic!("unexpected plan refusal {e:?}"),
    };
    let encoded = data.iter().map(|b| format!("{b:02x}")).collect::<String>();
    record(serde_json::json!(["plan", encoded, table_id::ALL_MASK as u64,
                               (table_id::ALL_MASK >> 64) as u64, error]));
    result
}

fn observe(src: &str) -> Result<Plan, contract::CompileError> {
    let result = contract::compile(src);
    match &result {
        Ok(p) => {
            let modes: Vec<_> = p.routes.iter().map(|r| match r.presentation {
                RoutePresentation::Push => 0, RoutePresentation::Sheet => 1,
                RoutePresentation::FullScreen => 2, _ => panic!("unexpected mode")
            }).collect();
            let requests: Vec<_> = p.route_inspectors.iter().map(|r| r.route.0).collect();
            record(serde_json::json!(["source",src,modes,requests,""]));
        }
        Err(e) => record(serde_json::json!(["source",src,[],[],e.id])),
    }
    result
}

fn compile(src: &str) -> Plan {
    decode(&observe(src).expect("compiles").encode()).expect("decodes")
}
