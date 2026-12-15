fn written(mut call: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut buf = vec![0; usize::try_from(call(&mut [])).unwrap()];
    assert_eq!(call(&mut buf), buf.len() as i64);
    String::from_utf8(buf).unwrap()
}
pub fn xml_escape(input: &str) -> String {
    written(|b| crate::ast::ast_xml(input.as_bytes(), b).unwrap())
}
pub fn sanitize_bundle_stem(name: &str) -> String {
    written(|b| crate::ast::ast_stem(name.as_bytes(), b).unwrap())
}
pub fn render_info_plist(opts: &PlistOptions) -> String {
    let (data, flags) = crate::wire::info(opts);
    written(|b| crate::ast::ast_info(&data, &opts.device_family, flags, b).unwrap())
}
pub fn render_entitlements_plist(opts: &EntitlementsOptions) -> String {
    let data = crate::wire::ent(opts);
    written(|b| crate::ast::ast_entitlements(&data, opts.get_task_allow, b).unwrap())
}
pub fn minimum_os(
    manifest: &contract::Manifest,
    host_minimum: Option<&str>,
) -> Result<String, StampError> {
    let v = manifest.json.pointer("/host/ios/minimumOS");
    let version = v.and_then(|v| v.as_str());
    let kind = match (v, version) {
        (None, _) => 0,
        (_, Some(_)) => 1,
        _ => 2,
    };
    let requested = version.unwrap_or_default();
    let floor = host_minimum.unwrap_or_default();
    match crate::ast::ast_minimum(
        kind,
        requested.as_bytes(),
        host_minimum.is_some(),
        floor.as_bytes(),
    )
    .unwrap()
    {
        1 => Ok(requested.into()),
        2 => Ok(floor.into()),
        3 => Ok("17.0".into()),
        4 => Err(StampError::new(
            "stamp.invalid-version",
            "host.ios.minimumOS must be a string",
        )),
        5 => Err(StampError::new(
            "stamp.invalid-version",
            format!(
                "invalid MinimumOSVersion {:?}; expected 1 to 3 dot-separated numeric components",
                version.unwrap_or(floor)
            ),
        )),
        6 => Err(StampError::new(
            "stamp.minimum-os-too-low",
            format!("host.ios.minimumOS {requested:?} < host minimum {floor}"),
        )),
        _ => unreachable!(),
    }
}
