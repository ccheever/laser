use super::*;

#[test]
fn harvest_web_bindings() {
    let mut rows = Vec::new();
    let mut record = |op: u32, flags: u32, source: &str, result: Result<String, String>| {
        rows.push(serde_json::json!([op,flags,source,result]));
    };
    let mut seed = 0x1749u32;
    for cold in [false,true] {
        let hook = if cold { "restore(saved);turn.error=error;" } else { "function putBack(saved){" };
        for input in ["".into(), hook.into(), hook.repeat(2), format!("🐾{hook}β")] {
            record(0, cold.into(), &input, rollback(&input,cold));
        }
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let input = format!("{seed}{}{}", hook.repeat((seed%3) as usize), &hook[..seed as usize%hook.len()]);
            record(0,cold.into(),&input,rollback(&input,cold));
        }
    }
    std::fs::write(std::env::var_os("WEB_VECTORS").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
}
