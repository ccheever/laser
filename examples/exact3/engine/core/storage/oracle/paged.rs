// Inspect the generated provider directly. Only K manages the free list.
#[allow(dead_code, unused_imports)]
mod word {
    include!("native/word.rs");
}
use word::host::{PageStats, Session};

fn run(row: &[u8]) {
    let mut values = row
        .chunks_exact(8)
        .map(|w| u64::from_le_bytes(w.try_into().unwrap()));
    let n = values.next().unwrap();
    let live = values.next().unwrap();
    let keep = values.next().unwrap();
    let reclaims = values.next().unwrap();
    let mut pool = Session::new(1).unwrap();
    pool.create(0).unwrap();
    assert_eq!(pool.put(0, 1).unwrap(), 0);
    assert!(pool.open(0, 7).unwrap());
    assert!(!pool.open(0, 8).unwrap());
    let base = 7u64 << 32;
    for i in 0..n {
        assert_eq!(pool.put(0, i).unwrap(), base + i);
    }
    assert_eq!(u64::from(pool.give_back(0).unwrap()), live);
    let full = pool.page_stats(0, "cells").unwrap();
    assert!(u64::from(full.len) >= n && full.blocks > 1);
    let mut dst = [u64::MAX];
    assert!(pool.retain(0, base).unwrap());
    assert!(!pool.sole(0, base).unwrap());
    assert!(!pool.take_sole(0, base, &mut dst).unwrap());
    assert_eq!(dst[0], u64::MAX);
    assert!(pool.sole(0, base).unwrap());
    assert!(!pool.take_sole(0, base, &mut []).unwrap());
    assert!(!pool.read(0, base, &mut []).unwrap());
    assert!(!pool.write(0, 8u64 << 32, 1).unwrap());
    for i in 0..n {
        assert!(pool.read(0, base + i, &mut dst).unwrap());
        assert_eq!(dst[0], i);
        assert!(pool.take_sole(0, base + i, &mut dst).unwrap());
        assert_eq!(dst[0], i);
    }
    assert_eq!(pool.reclaims(0).unwrap(), reclaims);
    assert_eq!(pool.page_stats(0, "cells").unwrap(), full);
    assert_eq!(u64::from(pool.give_back(0).unwrap()), keep);
    let after = pool.page_stats(0, "cells").unwrap();
    if keep == 0 {
        assert_eq!(after, PageStats::default());
    } else {
        assert_eq!(after, full);
    }
    println!("{n} slots {full:?} -> {after:?}");
    let mut retire = pool.retire();
    let blocks = after.blocks as usize;
    assert_eq!(retire.size_hint(), (blocks, Some(blocks)));
    for remaining in (0..blocks).rev() {
        assert_eq!(retire.next(), Some(()));
        assert_eq!(retire.size_hint(), (remaining, Some(remaining)));
    }
    assert_eq!(retire.next(), None);
}
fn main() {
    let bytes = std::fs::read("retention.bin").unwrap();
    assert_eq!(bytes.len(), 64);
    for row in bytes.chunks_exact(32) {
        run(row);
    }
}
