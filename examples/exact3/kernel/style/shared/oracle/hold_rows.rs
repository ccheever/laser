use std::sync::Arc;
type Block = [Option<Arc<u8>>; 4];
fn main() {
    for seed in 0..12u32 {
        let payloads: [Arc<u8>; 4] = std::array::from_fn(|i| Arc::new(i as u8));
        let defaults: Block = [
            Some(payloads[0].clone()),
            None,
            Some(payloads[1].clone()),
            Some(payloads[0].clone()),
        ];
        let mut blocks: [Option<Arc<Block>>; 6] = std::array::from_fn(|_| None);
        let mut state = seed + 4242;
        print!("{seed:02x}");
        for step in 0..48 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let (op, i, j, k) = match step {
                0 => (0, 0, 0, 0),
                1 => (1, 1, 0, 0),
                2 => (1, 2, 0, 0),
                3 => (0, 0, 1, 3),
                4 => (0, 0, 2, 4),
                5 => (1, 1, 0, 0),
                6 => (0, 1, 3, 1),
                7 => (1, 1, 1, 0),
                42..=47 => (2, step - 42, 0, 0),
                _ => (
                    (state >> 27) % 4,
                    (state as usize >> 13) % 6,
                    (state as usize >> 5) % 6,
                    (state as usize >> 17) % 5,
                ),
            };
            match op {
                0 | 3 => {
                    let slot = blocks[i].get_or_insert_with(|| Arc::new(defaults.clone()));
                    Arc::make_mut(slot)[j % 4] = payloads.get(k).cloned();
                }
                1 => blocks[i] = blocks[j].clone(),
                _ => blocks[i] = None,
            }
            print!("{op:02x}{i:02x}{j:02x}{k:02x}");
            for p in &payloads {
                print!("{:02x}", Arc::strong_count(p));
            }
            for block in &blocks {
                print!("{:02x}", block.as_ref().map_or(0, Arc::strong_count));
                let view = block.as_deref().unwrap_or(&defaults);
                print!("{:02x}", view[step % 4].as_deref().copied().unwrap_or(255));
            }
        }
        println!();
    }
}
