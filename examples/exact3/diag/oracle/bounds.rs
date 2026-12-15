// Both the native and Wasm ABIs use u32 slice lengths.
fn wire_capacity(a: usize, b: usize) -> Option<usize> {
    let size = a.checked_add(b)?.checked_add(65536)?;
    u32::try_from(size).ok()?;
    Some(size)
}

fn larger_capacity(n: usize) -> Option<usize> {
    let size = n.checked_mul(2)?;
    u32::try_from(size).ok()?;
    Some(size)
}
