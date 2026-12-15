fn audit_float(min: &str, max: &str) -> String {
    format!("package_id = \"acme/demo\"\nkind = \"first-party\"\nslices = []\nproviders = []\n\n[[published_values]]\nname = \"v\"\nslice = \"s\"\n[published_values.type]\nkind = \"float\"\nmin = {min}\nmax = {max}\n")
}
fn audit_depth() -> Vec<String> {
    let mut cases = (120..=129)
        .map(|n| format!("module:\n  value x: int{}", "[]".repeat(n)))
        .collect::<Vec<_>>();
    cases.push(format!(
        "module:\n  value x: {}int{}",
        "option<".repeat(64),
        "[]>".repeat(64)
    ));
    cases
}
