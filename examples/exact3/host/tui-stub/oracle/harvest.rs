use exact_tui_stub::reload::GenerationRing;
use std::sync::Arc;

fn rings() {
    let source = include_str!("../tests/reload_integration.rs");
    let stages: Vec<u64> = source
        .split(".stage_ts_reload(")
        .skip(1)
        .map(|s| s.split(',').next().unwrap().trim().parse().unwrap())
        .collect();
    assert!(!stages.is_empty());
    let mut seed = 0x7d3199a1u32;
    for cap in [0, 1, 2, 3, 8] {
        let mut ring = GenerationRing::new(cap);
        let mut actions = vec![(0, 0), (3, 0), (2, 0), (3, 0)];
        actions.extend(stages.iter().map(|g| (2, *g)));
        actions.extend([(3, 0), (3, 0), (2, u64::MAX)]);
        for _ in 0..28 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            actions.push((if seed >> 30 == 0 { 3 } else { 2 }, seed as u64));
        }
        actions.extend([(3, 0); 9]);
        println!("pub fn test_tui_ring_{cap}() -> bool:");
        println!("\tvar state: FixedArray[u32, 3]=fixed_new()");
        println!("\tvar ids: FixedArray[u64, 8]=fixed_new()");
        for (i, (action, generation)) in actions.into_iter().enumerate() {
            let mut popped = false;
            if action == 2 {
                ring.push(
                    generation,
                    Arc::from(generation.to_le_bytes()),
                    Arc::from([i as u8]),
                );
            } else if action == 3 {
                popped = ring.pop_to_previous().is_some();
            }
            let current = ring.current();
            // The input ordinal identifies the artifact pair even for duplicate generations.
            let token = if action == 2 { i + 1 } else { 0 };
            let top = current.map_or(0, |e| e.ibc_bytes[0] as usize + 1);
            println!(
                "\tif not tui_ring_case(edit state: state.as_mut_slice(), edit ids: ids.as_mut_slice(), action: {action}, capacity: {cap}, generation: {token}, present: {}, top: {top}, rollback: {}, popped: {popped}): return false",
                current.is_some(),
                ring.can_rollback()
            );
        }
        println!("\treturn true");
    }
}
fn main() {
    rings();
}
