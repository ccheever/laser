use exact_game_core::{Entity, Owner};
use std::cmp::Ordering;

fn main() {
    let mut owners = Vec::new();
    for (index, generation) in [(0, 0), (0, u32::MAX), (1, 0), (u32::MAX, u32::MAX)] {
        owners.push(Owner::Entity(Entity { index, generation }));
        let scope = (index, generation);
        for bytes in [b"ab".as_slice(), b"a", b"ab"] {
            owners.push(Owner::Instance { scope, key: bytes.into() });
        }
    }
    let copy = owners.clone();
    drop(owners);
    for a in &copy {
        for b in &copy {
            println!("{}", match a.cmp(b) {
                Ordering::Less => 1,
                Ordering::Equal => 2,
                Ordering::Greater => 3,
            });
        }
    }
}
