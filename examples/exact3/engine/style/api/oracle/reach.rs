// style_unpack style_pack
use exact_style_api::*;
#[test]
fn check_bindings() {
    let data = r#"{"node":1,"property":"width","value":"1","origin":{"kind":"token","name":"x","binding":{"kind":"default","owner":"css"},"links":[]}}"#;
    let s: StyleValue = serde_json::from_str(data).unwrap();
    assert_eq!(s.selection, None);
    assert_eq!(serde_json::to_string(&s).unwrap(), data);
}
