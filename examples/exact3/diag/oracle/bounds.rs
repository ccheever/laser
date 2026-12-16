// Both the native and Wasm ABIs use u32 slice lengths.
fn wire_capacity(a: usize, b: usize) -> Option<usize> {
    u32::try_from(a).ok()?;
    u32::try_from(b).ok()?;
    Some(a.saturating_add(b).saturating_add(65536).min(u32::MAX as usize))
}

fn larger_capacity(n: usize) -> Option<usize> {
    let limit = u32::MAX as usize;
    (n < limit).then(|| n.saturating_mul(2).min(limit))
}
