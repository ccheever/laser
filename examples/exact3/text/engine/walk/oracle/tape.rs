// Only the replies from the other subsystems travel with the test input.
// Recompute every public result in this process from the reference.
#[cfg(test)]
fn te_walk_tape(n: usize) -> Vec<u32> {
    let bytes = include_bytes!("replies.bin");
    let mut data = bytes
        .chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    for _ in 0..n {
        let size = data.next().unwrap();
        for _ in 0..size {
            data.next().unwrap();
        }
    }
    let size = data.next().unwrap();
    data.take(size as usize).collect()
}
