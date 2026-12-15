//! Use the exact private implementation, including its original examples.
#[path = "../src/selectors.rs"]
mod selectors;

fn main() {
    let tests = include_str!("../src/selectors.rs").split("#[cfg(test)]").nth(1).unwrap();
    let mut cases = vec![];
    for part in tests.split("subsets(").skip(1) {
        let (args, tail) = part.split_once(')').unwrap();
        let (n, k) = args.split_once(", ").unwrap();
        cases.push((n.parse().unwrap(), k.parse().unwrap(), if tail.starts_with(".next") {1} else {4096}));
    }
    assert_eq!(cases.len(), 5);
    for n in 0..=7 {
        for k in 0..=n + 1 {
            cases.push((n, k, 4096));
        }
    }
    let mut seed = 0x1121u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(((seed % 31) as usize, ((seed >> 12) % 32) as usize, 8));
    }
    for (n, size, limit) in cases {
        let mut iter = selectors::subsets(n, size);
        let picks: Vec<_> = iter.by_ref().take(limit).collect();
        let mut row = vec![n as u8, size as u8, picks.len() as u8, (picks.len() < limit) as u8];
        row.extend_from_slice(&(selectors::SELECTORS as u32).to_le_bytes());
        for pick in picks {
            row.extend(pick.into_iter().map(|x| x as u8))
        }
        for b in row {
            print!("{b:02x}");
        }
        println!();
    }
}
