use exact_kernel_style::style::intern::{Table, Value};
use std::sync::{Arc, Mutex};

type Owner = Arc<Value<Arc<[u8]>, u32>>;
fn main() {
    let pool = b"a\x00a\xffb\x00a\x00a\xffb\x00";
    for seed in 0..12_usize {
        let table = Box::leak(Box::new(Mutex::new(Table::<Arc<[u8]>, u32>::new())));
        let mut held: Vec<Option<Owner>> = Vec::new();
        print!("{seed:02x}");
        let mut state = seed as u32 + 1;
        for i in 0..48_usize {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let a = (state >> 8) as usize;
            let (op, arg) = match i {
                0 => (0, 0),
                1 => (0, 3),
                2 => (1, 1),
                3 => (2, 1),
                4 => (2, 0),
                5 => (2, 2),
                6 => (1, 1),
                7 => (0, 3),
                _ if state >> 30 < 2 => (0, a % 6),
                _ if state >> 30 == 2 => (1, a % 12),
                _ => (2, a % i),
            };
            let owner = match op {
                0 => Some(Table::intern(
                    table,
                    Arc::from(&pool[arg * 2..arg * 2 + 2]),
                    i as u32 + 1,
                )),
                1 => table.lock().unwrap().get(arg),
                _ => {
                    drop(held[arg].take());
                    None
                }
            };
            let (id, value, refs) = owner
                .as_ref()
                .map(|o| (o.id, o.value, Arc::strong_count(o)))
                .unwrap_or_default();
            print!("{op:02x}{arg:02x}{id:02x}{value:02x}{refs:02x}");
            held.push(owner);
        }
        drop(held);
        assert!((0..=48).all(|id| table.lock().unwrap().get(id).is_none()));
        println!();
    }
}
