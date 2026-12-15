fn declared_origins(policy: &serde_json::Value) -> Result<Vec<String>, &'static str> {
    let (kind, entries): (u8, &[serde_json::Value]) =
        match (policy.get("origin"), policy.get("origins")) {
            (Some(value), None) => (1, std::slice::from_ref(value)),
            (None, Some(serde_json::Value::Array(list))) => (2, list),
            _ => (3, &[]),
        };
    let (data, ends) = crate::kw::table(entries.iter().map(|v| v.as_str().unwrap_or("")));
    let mut scratch = vec![0; data.len() * 8 + 32];
    crate::kw::observed("origin_policy");
    match crate::kw::k::web_preview_policy(kind,&data,&ends,&mut scratch).unwrap() {
        0=>Ok(entries.iter().map(|v|v.as_str().unwrap().to_owned()).collect()),
        -5=>Err("Set exactly one of web_previews.origin or a nonempty web_previews.origins list."),
        -6=>Err("Each web_previews origin must be a canonical HTTPS or loopback HTTP origin without a path."),
        n=>panic!("bad policy {n}")
    }
}
