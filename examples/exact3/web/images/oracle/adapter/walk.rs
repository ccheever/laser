fn walk(plan: &Plan, seeds: &[(Code, Option<ArmsId>)], direct: bool) -> Vec<String> {
    let (rows, text) = ImagePlan::new(plan).encode(seeds);
    let mut dst = vec![0; text.len() + 256];
    let n = loop {
        let n = k::web_assets_walk(&rows, &text, direct, &mut dst).unwrap();
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        dst.resize(dst.len().checked_mul(2).unwrap(), 0);
    };
    crate::image_call("walk");
    let mut bytes = &dst[..n];
    let mut result = Vec::new();
    while !bytes.is_empty() {
        let len = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        result.push(std::str::from_utf8(&bytes[4..4 + len]).unwrap().into());
        bytes = &bytes[4 + len..];
    }
    result
}
fn dynamic_asset_sources(plan: &Plan, seeds: &[(Code, Option<ArmsId>)]) -> Vec<String> {
    walk(plan, seeds, false)
}
#[cfg(test)]
struct BodyFlow {
    returned: AssetFlow,
}
#[cfg(test)]
struct AssetFlow {
    strings: BTreeSet<String>,
}
#[cfg(test)]
fn analyze_flow(plan: &Plan, code: Code) -> Option<BodyFlow> {
    Some(BodyFlow {
        returned: AssetFlow {
            strings: walk(plan, &[(code, None)], true).into_iter().collect(),
        },
    })
}
