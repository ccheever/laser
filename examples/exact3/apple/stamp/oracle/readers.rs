// The runner includes the pinned, unmodified private functions in a test
// module. Only the harness gets these additional entry points.
pub fn app_source(app: &[u8], apple: &[u8], admission: &[u8]) -> Result<Vec<u8>, i64> {
    use serde_json::Value;
    let app: Value = serde_json::from_slice(app).map_err(|_| -2)?;
    let apple: Value = serde_json::from_slice(apple).map_err(|_| -3)?;
    let top = app["properties"].as_object().ok_or(-4)?;
    if let Some(subset) = apple["properties"].as_object() {
        if !subset.keys().all(|k| top.contains_key(k)) {
            return Err(-7);
        }
    }
    let mut out = format!(
        "pub const CORE_ADMISSION_DIGEST: &str = {:?};\n\n",
        rust::host_manifest::sha256_hex(admission)
    );
    for (scope, path, name) in [
        ("root", "/properties", "TOP_LEVEL_IMPACT"),
        ("app", "/properties/app/properties", "APP_KEY_IMPACT"),
        ("host", "/properties/host/properties", "HOST_PLATFORM_IMPACT"),
        (
            "host.ios",
            "/properties/host/properties/ios/properties",
            "HOST_IOS_KEY_IMPACT",
        ),
    ] {
        let props = app.pointer(path).and_then(Value::as_object).ok_or(-4)?;
        for node in props.values() {
            let raw = node.get("x-ios-impact").and_then(Value::as_str).ok_or(-5)?;
            if !matches!(
                raw,
                "stamp-plist"
                    | "stamp-entitlements"
                    | "stamp-payload"
                    | "native-binary"
                    | "metadata-only"
                    | "scoped"
            ) {
                return Err(-6);
            }
        }
        emit_table(&mut out, name, &read_impacts(props, scope));
    }
    Ok(out.into_bytes())
}
pub fn category(s: &str) -> Option<String> {
    apple_category(s)
}
pub fn reasons(m: &contract::Manifest, h: &HostTemplate) -> String {
    let mut out = vec![];
    classify_manifest(m, h, &mut out);
    format!("{out:?}")
}
