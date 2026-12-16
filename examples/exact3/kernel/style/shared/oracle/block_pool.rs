use exact_kernel_style::style::intern::{Table, Value};
use std::sync::{Arc, Mutex};
type Key = Arc<Value<Arc<[u8]>, u32>>;
fn main() {
    for seed in 0..8u32 {
        let table = Box::leak(Box::new(Mutex::new(Table::<Arc<[u8]>, u32>::new())));
        let roots: Vec<Key> = (0..3u8)
            .map(|i| Table::intern(table, Arc::from([i]), u32::from(i)))
            .collect();
        let mut snapshots: [Option<Arc<Vec<Key>>>; 5] = std::array::from_fn(|_| None);
        let mut state = seed + 1;
        print!("{seed:02x}");
        for step in 0..40 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let (op, i, j, n) = match step {
                0 => (0, 0, 0, 3),
                1 => (1, 1, 0, 0),
                2 => (0, 0, 1, 2),
                3 => (2, 1, 0, 0),
                35..=39 => (2, step - 35, 0, 0),
                _ => (
                    (state >> 16) % 3,
                    (state as usize >> 10) % 5,
                    (state as usize >> 7) % 5,
                    1 + (state as usize >> 25) % 3,
                ),
            };
            snapshots[i] = match op {
                0 => Some(Arc::new(vec![roots[j % 3].clone(); n])),
                1 => snapshots[j].clone(),
                _ => None,
            };
            print!("{op:02x}{i:02x}{j:02x}{n:02x}");
            for key in &roots {
                print!("{:02x}", Arc::strong_count(key))
            }
            for view in &snapshots {
                print!("{:02x}", view.as_ref().map_or(0, Arc::strong_count))
            }
        }
        println!();
    }
}
