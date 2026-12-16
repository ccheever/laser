use exact_game_core::{data::Writer, Owner};
use std::cmp::Ordering;

fn main() {
    let mut keys = Vec::new();
    for (scope, name) in [
        ((0, 0), "same"), ((0, 1), "same"), ((1, 0), "same"),
        ((u32::MAX, u32::MAX), "same"), ((0, 0), ""),
        ((0, 0), "same\0"), ((0, 0), "other"), ((0, 0), "é日"),
    ] {
        let mut writer = Writer::new();
        writer.str(name);
        keys.push(Owner::Instance { scope, key: writer.as_bytes().into() });
    }
    for a in &keys {
        for b in &keys {
            let Owner::Instance { scope: (i, j), key: x } = a else { unreachable!() };
            let Owner::Instance { scope: (k, l), key: y } = b else { unreachable!() };
            let result = match a.cmp(b) {
                Ordering::Less => 1,
                Ordering::Equal => 2,
                Ordering::Greater => 3,
            };
            println!("{i} {j} {k} {l} {result}|{x:?}|{y:?}");
        }
    }
}
