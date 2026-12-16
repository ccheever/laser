use std::collections::BTreeSet;
include!("original_zero.rs");

fn main() {
    let mut set = Zeroes::default();
    let ops = [
        (2, ""),
        (1, ""),
        (3, ""),
        (3, "β"),
        (3, "a"),
        (3, "a\0"),
        (3, "a"),
        (0, ""),
        (4, "a"),
        (0, ""),
        (4, "b"),
        (3, "c"),
        (2, ""),
        (0, ""),
        (8, ""),
        (3, "x"),
        (2, ""),
        (0, ""),
        (4, "β"),
        (1, ""),
        (2, ""),
        (0, ""),
        (8, ""),
        (1, ""),
        (8, ""),
        (3, "abc"),
        (3, "ab"),
        (4, "ab"),
    ];
    for (op, key) in ops {
        let mut ordered = Vec::new();
        match op {
            0 => set.arm(),
            1 => set.disarm(),
            2 => set.rollback(),
            3 => set.insert(key),
            4 => set.remove(key),
            8 => ordered = set.take(),
            _ => unreachable!(),
        }
        if op != 8 {
            ordered.extend(set.keys.iter().cloned());
        }
        let mut bytes = vec![op, key.len() as u8];
        bytes.extend(key.as_bytes());
        bytes.push(ordered.len() as u8);
        for s in ordered {
            bytes.push(s.len() as u8);
            bytes.extend(s.as_bytes());
        }
        bytes.push(set.contains(key) as u8);
        println!("{bytes:?}");
    }
}
