use super::*;
use std::io::Write;
#[test]
fn method_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_METHODS").unwrap()).unwrap();
    let mut tokens = vec![
        "".to_owned(),
        "PO".into(),
        "OPTIONSS".into(),
        "XET".into(),
        "GEt ".into(),
        "Poſt".into(),
    ];
    for m in HttpMethod::ALL {
        tokens.extend([m.as_str().into(), m.as_str().to_ascii_lowercase()]);
    }
    for (i, token) in tokens.iter().enumerate() {
        let id = HttpMethod::parse(token).map_or(0, |m| m as u32 + 1);
        let bytes = token
            .bytes()
            .map(|v| format!("\\x{v:02x}"))
            .collect::<String>();
        writeln!(f,"@export_abi\npub fn test_ibx_http_method_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_method(b\"{bytes}\")=={id}").unwrap();
    }
}
