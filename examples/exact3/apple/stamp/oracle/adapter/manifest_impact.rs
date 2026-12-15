fn lookup(scope: u32, key: &str) -> Option<ManifestImpact> {
    use ManifestImpact::*;
    match crate::ast::ast_impact(scope, key.as_bytes()).unwrap() {
        0 => None,
        1 => Some(StampPlist),
        2 => Some(StampEntitlements),
        3 => Some(StampPayload),
        4 => Some(NativeBinary),
        5 => Some(MetadataOnly),
        6 => Some(Scoped),
        _ => unreachable!(),
    }
}

pub fn top_level(key: &str) -> Option<ManifestImpact> {
    lookup(0, key)
}
pub fn app_key(key: &str) -> Option<ManifestImpact> {
    lookup(1, key)
}
pub fn host_platform(key: &str) -> Option<ManifestImpact> {
    lookup(2, key)
}
pub fn host_ios_key(key: &str) -> Option<ManifestImpact> {
    lookup(3, key)
}
