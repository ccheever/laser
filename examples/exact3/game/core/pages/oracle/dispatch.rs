// Run this client twice, once linked to stock and once to the overlay.
// Stderr delimits each operation for the scratch ABI return probes.
use exact_game_core::{data, prune_dead_entities, Data, Entity, PagedMap};
macro_rules! step {
    ($id:ident, $expr:expr) => {{
        eprintln!("BEGIN {}", stringify!($id));
        let target = stringify!($id);
        let challenge = std::env::var("PAGES_CHALLENGE").as_deref() == Ok(target);
        if challenge {
            // This client is single-threaded and changes only its own environment.
            std::env::set_var("PAGES_ACTIVE", target);
        }
        #[cfg(stock_control)]
        if target == env!("IGNORE_ENTRY") {
            // Reach the real K operation with its original input in a separate
            // process, discard its answer and execute the unmodified Rust body.
            let ignored = std::process::Command::new("./linked-dispatch")
                .env("PAGES_TRACE", "challenge")
                .env("PAGES_CHALLENGE", target)
                .stdout(std::process::Stdio::null())
                .status()
                .unwrap();
            eprintln!("IGNORED {target} {ignored}");
        }
        let result = $expr;
        if challenge {
            std::env::remove_var("PAGES_ACTIVE");
        }
        eprintln!("END {}", stringify!($id));
        result
    }};
}
fn main() {
    let mut map = step!(new, PagedMap::<u32, u32>::new());
    println!("{:?}", step!(empty, map.is_empty()));
    println!("{:?}", step!(insert, map.insert(3, 10)));
    println!("{:?}", step!(upsert, map.upsert(5, || 20, |v| *v += 1)));
    println!("{:?}", step!(len, map.len()));
    println!("{:?}", step!(first, map.first_key()));
    println!("{:?}", step!(contains, map.contains_key(&5)));
    println!("{:?}", step!(get, map.get(&3)));
    println!("{:?}", step!(depth, map.depth()));
    println!("{:?}", step!(sorted, map.sorted_reader()(&3)));
    let snapshot = step!(fork, map.clone());
    step!(hint, map.insert_hinted([(3, 42, 0)].into_iter()));
    step!(
        hint_tail,
        map.insert_hinted([(3, 43, 0), (5, 44, 2)].into_iter())
    );
    println!("{:?}", data::encode(&map));
    println!("{:?}", step!(update, map.update(&5, |v| *v += 2)));
    println!("{:?}", step!(iter, map.iter().collect::<Vec<_>>()));
    println!("{:?}", step!(range, map.range(&4).collect::<Vec<_>>()));
    println!("{:?}", step!(equal, map == snapshot));
    let mut changed = vec![];
    step!(changes, map.changes(&snapshot, |k| changed.push(k)));
    println!("{changed:?}");
    println!(
        "{:?}",
        step!(
            difference,
            map.first_difference(&snapshot, vec![1]).is_some()
        )
    );
    println!("{:?}", step!(hash, map.digest(true)));
    let bytes = step!(encode, data::encode(&map));
    println!("{bytes:?}");
    let copy = step!(decode, data::decode::<PagedMap<u32, u32>>(&bytes).unwrap());
    println!("{:?}", copy == map);
    println!("{:?}", step!(shape, PagedMap::<u32, u32>::shape()));
    println!("{:?}", step!(remove, map.remove(&3)));
    println!("{:?}", step!(pop, map.pop_first_if(|_| true)));
    let mut copy = copy;
    step!(retain, copy.retain(|k, _| *k == 5));
    println!("{:?}", data::encode(&copy));
    let mut set = PagedMap::<u32, ()>::new();
    set.insert(7, ());
    println!("{:?}", step!(set_hash, set.digest(false)));
    let prior = set.clone();
    set.insert(2, ());
    let mut keys = Vec::new();
    step!(set_changes, set.changes(&prior, |k| keys.push(k)));
    println!("{keys:?}");
    let mut entities = PagedMap::new();
    entities.insert(
        Entity {
            index: 2,
            generation: 1,
        },
        8u32,
    );
    println!(
        "{:?}",
        step!(prune, prune_dead_entities(&mut entities, |_| false))
    );
    step!(release, drop(snapshot));
    step!(scalar, scalar_rows());
}

// Exercise signed ticket ordering, retained free links and borrowed
// float fields independently of canonical NaN encoding.
fn scalar_rows() {
    let patterns = [
        0,
        0x8000_0000,
        0x7f80_0000,
        0xff80_0000,
        0x7fc1_2345,
        1,
        0x8000_0001,
    ];
    let mut map = PagedMap::<i32, f32>::new();
    let mut seed = 0x6b5f_0431u32;
    let mut keys = vec![];
    for i in 0..130 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = match i {
            0 => i32::MIN,
            1 => i32::MAX,
            _ => seed as i32,
        };
        let bits = patterns.get(i).copied().unwrap_or(seed.rotate_left(11));
        assert!(map.insert(key, f32::from_bits(bits)).is_none());
        assert_eq!(map.get(&key).unwrap().to_bits(), bits);
        keys.push(key);
    }
    let before = map.clone();
    for &k in &keys[62..67] {
        println!("{:?}", map.remove(&k).unwrap().to_bits());
    }
    let mut fork = map.clone();
    for (i, &k) in keys[62..67].iter().enumerate() {
        assert!(map.insert(k, f32::from_bits(patterns[i])).is_none());
        assert!(fork.insert(!k, f32::from_bits(patterns[i + 2])).is_none());
    }
    map.insert_hinted(
        keys.iter()
            .take(7)
            .enumerate()
            .map(|(i, &k)| (k, f32::from_bits(patterns[6 - i]), i as u32)),
    );
    for view in [&before, &map, &fork] {
        let rows: Vec<_> = view.iter().map(|(k, v)| (*k, v.to_bits())).collect();
        println!("{rows:?} {} {}", view.digest(true), view.digest(false));
        println!("{:?}", data::encode(view));
    }
}
