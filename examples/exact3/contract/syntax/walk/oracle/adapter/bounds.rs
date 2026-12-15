// The ABI uses u32 slice lengths. Check both endpoints before growing
// a scratch table, including growth by an entire list in one operation.
fn wire_bounds(start: usize, count: usize) -> Option<(u32, u32)> {
    let end = start.checked_add(count)?;
    Some((start.try_into().ok()?, end.try_into().ok()?))
}
fn wire_append(start: usize, count: usize) -> (u32, u32) {
    wire_bounds(start, count).expect("syntax loan exceeds u32 capacity")
}
