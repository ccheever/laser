use super::swift_hooks::SwiftHooks;
use serde_json::json;

#[test]
fn windows_reference() {
    let mut rows = Vec::new();
    for mask in 0..8 {
        let hooks = SwiftHooks {
            scroll_edge: mask & 1 != 0,
            refresh: mask & 2 != 0,
            motion: mask & 4 != 0,
            ..Default::default()
        };
        let mut bytes = String::new();
        super::motion::emit_effect_hooks(&mut bytes, &hooks);
        rows.push(json!(["effects",mask,bytes]));
    }
    std::fs::write(std::env::var("WINDOWS_ROWS").unwrap(), serde_json::to_vec(&rows).unwrap()).unwrap();
}
