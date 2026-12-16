#[path = "abi/hybrid.rs"]
mod k;
use std::panic::{catch_unwind, AssertUnwindSafe};

// ADAPTER
struct Reference {
    next_id: u64,
}
impl Reference {
    fn issue(&mut self) -> u64 {
        // INCREMENT
        id
    }
}

fn main() {
    let checked = std::env::args().nth(1).unwrap() == "yes";
    std::panic::set_hook(Box::new(|_| {}));
    for first in [1, u64::MAX - 1, u64::MAX, 0] {
        let mut reference = Reference { next_id: first };
        let mut state = vec![first.wrapping_sub(1), 0];
        for ticket in 1..=4 {
            let before = state.clone();
            let start = reference.next_id;
            let expected = catch_unwind(AssertUnwindSafe(|| reference.issue()));
            let actual = catch_unwind(AssertUnwindSafe(|| assign(&mut state, ticket)));
            assert_eq!(expected.is_err(), checked && start == u64::MAX);
            assert_eq!(expected.is_err(), actual.is_err());
            if let Ok(id) = expected {
                assert_eq!(actual.unwrap(), (id, false));
                assert_eq!(state[1], ticket);
                assert_eq!(state[2 + 3 * (ticket - 1) as usize], id);
            } else {
                assert_eq!(state, before);
                assert_eq!(reference.next_id, start);
            }
            assert_eq!(state[0].wrapping_add(1), reference.next_id);
        }
    }
    println!("16");
}
