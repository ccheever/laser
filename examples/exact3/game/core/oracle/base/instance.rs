use exact_game_core::Owner;
use std::cmp::Ordering;
use std::rc::Rc;
fn main() {
    let keys: &[&[u8]] = &[b"", b"a", b"a\0", b"b", b"\xff", b"a"];
    let owners = [(0, 0), (0, u32::MAX), (1, 0), (u32::MAX, 1)]
        .into_iter().flat_map(|scope| {
            keys.iter().map(move |k| Owner::Instance { scope, key: Rc::from(*k) })
        }).collect::<Vec<_>>();
    for left in &owners {
        for right in &owners {
            let code = match left.cmp(right) {
                Ordering::Less => 1,
                Ordering::Equal => 2,
                Ordering::Greater => 3,
            };
            println!("{code}");
        }
    }
}
