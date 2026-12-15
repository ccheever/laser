// Transport already-materialized serde_json::Value arguments in source
// order. No parsing, serde derives, key lookups or conditional selection
// happen here. K selects the borrowed string by node index.
fn choose<'a>(mode: u32, value: &'a serde_json::Value, query: &str) -> Option<(&'a str, String)> {
    use serde_json::Value;
    let mut rows = Vec::<u32>::new();
    let mut text = Vec::<u8>::new();
    let mut refs = Vec::new();
    let mut stack = vec![(Some(value), "", u32::MAX)];
    while let Some((item, key, parent)) = stack.pop() {
        let Some(item) = item else {
            rows[parent as usize + 6] = u32::try_from(rows.len()).unwrap();
            continue;
        };
        let node = u32::try_from(rows.len()).unwrap();
        let k0 = u32::try_from(text.len()).unwrap();
        text.extend_from_slice(key.as_bytes());
        let k1 = u32::try_from(text.len()).unwrap();
        let (tag, s) = match item {
            Value::String(s) => (6, s.as_str()),
            Value::Array(values) => {
                stack.push((None, "", node));
                stack.extend(values.iter().rev().map(|v| (Some(v), "", node)));
                (1, "")
            }
            Value::Object(map) => {
                stack.push((None, "", node));
                stack.extend(map.iter().rev().map(|(k, v)| (Some(v), k.as_str(), node)));
                (3, "")
            }
            Value::Null => (7, ""),
            Value::Bool(v) => (if *v { 8 } else { 12 }, ""),
            Value::Number(_) => (9, ""),
        };
        refs.push(s);
        text.extend_from_slice(s.as_bytes());
        rows.extend([
            tag,
            parent,
            k0,
            k1,
            k1,
            u32::try_from(text.len()).unwrap(),
            node + 7,
        ]);
    }
    let mut selected = [0];
    let mut dst = vec![0; text.len().max(14)];
    let n = cli_k::cli_package_target(
        mode,
        &rows,
        &text,
        query.as_bytes(),
        &mut selected,
        &mut dst,
    )
    .unwrap();
    if n == -3 {
        return None;
    }
    dst.truncate(usize::try_from(n).expect("invalid export request"));
    let borrowed = refs
        .get(selected[0] as usize / 7)
        .copied()
        .unwrap_or_default();
    Some((borrowed, String::from_utf8(dst).unwrap()))
}

pub(crate) fn package_entry(manifest: &serde_json::Value) -> String {
    choose(2, manifest, "").unwrap().1
}
pub(crate) fn package_subpath(manifest: &serde_json::Value, sub: &str) -> Option<String> {
    choose(3, manifest, sub).map(|p| p.1)
}
pub(crate) fn namespace(name: &str) -> &str {
    &name[cli_k::cli_namespace(name.as_bytes()).unwrap() as usize..]
}
fn entry(exports: &serde_json::Value, sub: &str) -> Option<String> {
    choose(1, exports, sub).map(|p| p.1)
}
pub(crate) fn export<'a>(exports: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    choose(0, exports, key).map(|p| p.0)
}
