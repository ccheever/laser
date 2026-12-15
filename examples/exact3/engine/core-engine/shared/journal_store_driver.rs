// Use the same u64 saturation and bounds as TurnLog::since and
// CoreEngine::turns_from_mut in the pinned Rust source.
mod k { include!("abi/combined.rs"); }

fn main() {
    let mut cases = 0;
    for forgotten in [0u64, 1, 1<<32, u64::MAX - 65] {
        for len in 0..=65u32 {
            let turns: Vec<_> = (0..len).collect();
            for index in [0u64, 1, 2, 17, 64, 65, 66, 1 << 32, u64::MAX] {
                for from in [index, forgotten.saturating_add(index)] {
                    let at = usize::try_from(from.saturating_sub(forgotten)).unwrap_or(usize::MAX);
                    let wanted = turns.get(at..).unwrap_or_default();
                    let span = k::ce_turn_suffix(forgotten, len, from).unwrap();
                    assert_eq!(span.first + span.count, len);
                    assert_eq!(wanted, &turns[span.first as usize..]);
                    cases += 1;
                }
            }
        }
    }
    println!("{cases}");
}
