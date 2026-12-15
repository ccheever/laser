// The surrounding walk emits dependency strings in discovery order.
// K owns the set, including the independently inserted navigation entry.
fn finish_versions(mut values: Vec<String>, navigation: bool) -> VersionInputs {
    let mut text = Vec::new();
    let mut ends = Vec::with_capacity(values.len());
    for value in &values {
        text.extend_from_slice(value.as_bytes());
        ends.push(u32::try_from(text.len()).unwrap());
    }
    let mut order = vec![0; values.len() + usize::from(navigation)];
    let count = crate::web_k::web_bindings_versions(&text, &ends, navigation, &mut order).unwrap();
    order.truncate(usize::try_from(count).unwrap());
    let mut router = None;
    let mut result = Vec::with_capacity(order.len());
    for id in order {
        if id == 0 {
            router = Some(result.len());
            result.push("nav".into());
        } else {
            result.push(std::mem::take(&mut values[id as usize - 1]));
        }
    }
    VersionInputs {
        values: result,
        router,
    }
}
