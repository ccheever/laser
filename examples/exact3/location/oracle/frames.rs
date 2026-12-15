// Shared adapter framing. Stock StaticPages has no iterator, so keep the
// original domain beside each generated row for the request only.
use super::*;
include!("adapter/frames.rs");
pub type Domain = Option<&'static [&'static str]>;
pub fn esc(s: &str) -> String {
    encode_uri_component(s).replace('!', "%21").replace('*', "%2A")
        .replace('(', "%28").replace(')', "%29").replace('\'', "%27")
}
pub fn page(values: Domain) -> Option<StaticPages> {
    values.map(|items| StaticPages::new(items.iter().map(|x| x.to_string()).collect()))
}
pub fn config(rows: &[Declared], domains: &[Domain], params: &[&str], queries: &[&str], typed: &[DeclaredParam], rules: &[Redirect], policies: &[WindowPolicy]) -> String {
    assert_eq!(rows.len(), domains.len());
    declared_frame(|i| domains[i].map(|xs| format!("+{}", strings(xs.iter().map(|s| field(s))))).unwrap_or_default(),
        rows, params, queries, typed, rules, policies)
}
pub fn names(set: std::collections::BTreeSet<String>) -> Vec<u8> {
    let mut bytes=vec![];
    for name in set {
        bytes.extend((name.len() as u64).to_le_bytes());
        bytes.extend(name.as_bytes());
    }
    bytes
}
