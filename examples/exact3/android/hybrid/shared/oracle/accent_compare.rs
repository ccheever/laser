mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let mut seed = 0x5c31f234u32;
    let (mut dir, mut data, mut rev) = (vec![0], vec![], vec![0]);
    let (mut clear, mut erase, mut growth, mut replace) = (0, 0, 0, 0);
    let mut forward = BTreeMap::<u32, Vec<u32>>::new();
    let mut reverse = BTreeMap::<u32, BTreeSet<u32>>::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let id = (seed % 19).wrapping_sub(1);
        let drop = seed % 7 == 0;
        if seed % 113 == 0 {
            assert!(k::ah_accent_reset(&mut dir, &mut rev).unwrap());
            forward.clear();
            reverse.clear();
            clear += 1;
        }
        let chain: Vec<u32> = (0..(seed >> 29))
            .map(|i| (seed.rotate_left(i * 4) % 23).wrapping_sub(1))
            .collect();
        let mut sizes = [0; 3];
        let mut result =
            k::ah_accent_change(&mut dir, &mut data, &mut rev, &mut sizes, id, &chain, drop)
                .unwrap();
        if result == 2 {
            check(&dir, &data, &rev, &forward, &reverse);
            dir.resize(dir.len().max(sizes[0] as usize), 0);
            data.resize(data.len().max(sizes[1] as usize), 0);
            rev.resize(rev.len().max(sizes[2] as usize), 0);
            result =
                k::ah_accent_change(&mut dir, &mut data, &mut rev, &mut sizes, id, &chain, drop)
                    .unwrap();
            growth += 1;
        }
        assert_eq!(result, 1);
        if let Some(chain) = forward.remove(&id) {
            for ancestor in chain {
                if let Some(entries) = reverse.get_mut(&ancestor) {
                    entries.remove(&id);
                    if entries.is_empty() {
                        reverse.remove(&ancestor);
                    }
                }
            }
            if drop {
                erase += 1
            } else {
                replace += 1
            }
        }
        if !drop {
            for &ancestor in &chain {
                reverse.entry(ancestor).or_default().insert(id);
            }
            forward.insert(id, chain);
        }
        check(&dir, &data, &rev, &forward, &reverse);
    }
    println!("1000000 {clear} {erase} {growth} {replace}");
}
fn check(
    dir: &[u32],
    data: &[u32],
    rev: &[u32],
    forward: &BTreeMap<u32, Vec<u32>>,
    reverse: &BTreeMap<u32, BTreeSet<u32>>,
) {
    assert_eq!(dir[0] as usize, forward.len());
    let mut used = 0;
    for (i, (key, chain)) in forward.iter().enumerate() {
        assert_eq!(dir[1 + 2 * i], *key);
        assert_eq!(&data[used..used + chain.len()], chain);
        used += chain.len();
        assert_eq!(dir[2 + 2 * i] as usize, used);
    }
    let mut edges = 0;
    for (key, nodes) in reverse {
        let span = k::ah_accent_members(rev, *key).unwrap();
        assert_eq!(span, ((edges as u64) << 32) | nodes.len() as u64);
        for id in nodes {
            assert_eq!(rev[1 + 2 * edges], *key);
            assert_eq!(rev[2 + 2 * edges], *id);
            edges += 1;
        }
    }
    assert_eq!(rev[0] as usize, edges);
}
