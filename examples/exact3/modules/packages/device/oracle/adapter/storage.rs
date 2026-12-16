// K assigns dense one-based handles. Only the host can move an opaque T.
fn publish<T>(slots: &mut Vec<u64>, replies: &mut Vec<T>, id: u64, result: T) {
    loop {
        let slot = dev_publish(slots, id, false).unwrap();
        if slot == u64::MAX {
            slots.resize(slots.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        if slot == replies.len() as u64 + 1 {
            replies.push(result);
        } else {
            replies[slot as usize - 1] = result;
        }
        return;
    }
}

fn take<T>(slots: &mut [u64], replies: &mut Vec<T>, id: u64) -> Option<T> {
    let slot = dev_publish(slots, id, true).unwrap();
    (slot != 0).then(|| replies.swap_remove(slot as usize - 1))
}
