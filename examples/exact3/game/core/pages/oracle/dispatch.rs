// Run this client twice, once linked to stock and once to the overlay.
// Stderr delimits each operation for the scratch ABI return probes.
use exact_game_core::{data, prune_dead_entities, Data, Entity, PagedMap};
macro_rules! step {
    ($id:ident, $expr:expr) => {{
        eprintln!("BEGIN {}", stringify!($id));
        let result = $expr;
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
}
