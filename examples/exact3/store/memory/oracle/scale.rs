// Same public calls against the stock crate and the integrated K owner.
use exact_store_api::{Batch, Bound, Durability, Operation, Range, Store, StoreDirectory};
use exact_store_memory::Directories;
use std::{hint::black_box, path::Path, time::Instant};

fn main() {
    const N: u32 = 4096;
    let dirs = Directories::default();
    let mut store = dirs.open(Path::new("scale"), 1).unwrap();
    let batch =
        Batch::new((0..N).map(|i| Operation::Put(i.to_be_bytes().to_vec(), vec![i as u8; 512])))
            .unwrap();
    let start = Instant::now();
    store.commit(&batch, Durability::Strict).unwrap();
    let commit = start.elapsed();
    let start = Instant::now();
    for j in 0..256 {
        let i = (j * 251) % N;
        let bytes = black_box(store.get(&i.to_be_bytes()).unwrap().unwrap());
        assert_eq!(bytes.as_slice(), &[i as u8; 512]);
    }
    let gets = start.elapsed();
    let scan = |reverse| {
        let start = Instant::now();
        let mut count = 0;
        let range = Range {
            lo: Bound::Unbounded,
            hi: Bound::Unbounded,
            limit: usize::MAX,
            reverse,
        };
        store
            .range(range, &mut |k, v| {
                let i = if reverse { N - 1 - count } else { count };
                assert_eq!(k, i.to_be_bytes());
                assert_eq!(v, &[i as u8; 512]);
                count += 1;
                true
            })
            .unwrap();
        assert_eq!(count, N);
        start.elapsed()
    };
    let forward = scan(false);
    let reverse = scan(true);
    println!(
        "{} {} {} {}",
        commit.as_micros(),
        gets.as_micros(),
        forward.as_micros(),
        reverse.as_micros()
    );
}
