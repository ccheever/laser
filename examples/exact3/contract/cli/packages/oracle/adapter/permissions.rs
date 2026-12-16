pub(super) fn acyclic(p: &[serde_json::Value]) -> Result<(), String> {
    crate::pkg_types::acyclic(p)
}
