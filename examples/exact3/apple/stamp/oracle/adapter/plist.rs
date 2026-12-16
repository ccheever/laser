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
            crate::refusal(4, version.unwrap_or(floor).as_bytes(), b"MinimumOSVersion"),
        )),
        6 => Err(StampError::new(
            "stamp.minimum-os-too-low",
            crate::refusal(6, requested.as_bytes(), floor.as_bytes()),
        )),
        _ => unreachable!(),
    }
}

pub fn render_privacy_manifest(grants: &[&str], host: &[RequiredPrivacyApi]) -> String {
    let data = crate::wire::privacy(grants, host);
    let mut scratch = vec![0; data.len() + 128];
    written(|b| crate::ast::ast_privacy(&data, &mut scratch, b).unwrap())
}
pub fn derive_plan_grants(plan: &Plan) -> BTreeSet<String> {
    let (data, slots, clipboard) = crate::wire::grants(plan);
    let call = |dst: &mut [u8]| crate::ast::ast_grants(&data, &slots, clipboard, dst).unwrap();
    let mut bytes = vec![0; usize::try_from(call(&mut [])).unwrap()];
    assert_eq!(call(&mut bytes), bytes.len() as i64);
    let mut rest = bytes.as_slice();
    std::iter::from_fn(|| {
        let n = u32::from_le_bytes(rest.get(..4)?.try_into().unwrap()) as usize;
        let value = std::str::from_utf8(&rest[4..4 + n]).unwrap().to_owned();
        rest = &rest[4 + n..];
        Some(value)
    })
    .collect()
}

fn apple_category(raw: &str) -> Option<String> {
    let category = written(|d| crate::ast::ast_category(raw.as_bytes(), d).unwrap());
    (!category.is_empty()).then_some(category)
}

pub fn serialize_custom_font_stacks(plan: &Plan) -> Option<Vec<u8>> {
    let q = crate::wire::font_rows(plan);
    let mut buf = vec![0; 128];
    loop {
        let n = crate::ast::ast_stacks(&q.a, &q.text, &mut buf).unwrap();
        match n {
            0 => return None,
            u32::MAX => buf.resize(crate::wire::next_capacity(buf.len()), 0),
            _ => {
                buf.truncate(n as usize);
                return Some(buf);
            }
        }
    }
}
