use serde_json::Value;

pub(super) fn is_json(ty: &Value) -> bool {
    cli_k::json_types::cli_is_json(ty.as_str().unwrap_or_default().as_bytes()).unwrap()
}

pub(super) fn json_holds(held: &str) -> bool {
    cli_k::json_types::cli_json_holds(held.as_bytes()).unwrap()
}
