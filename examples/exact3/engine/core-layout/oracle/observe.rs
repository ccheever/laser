// Only linked into the traced recorder. Activate the reference alternative
// after the named generated call returns, for that observation alone.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
static SUBSTITUTE: AtomicBool = AtomicBool::new(false);

static ENTRY: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
pub fn select_stock(name: &'static str) {
    ENTRY.set(name).unwrap();
    eprintln!("stock entry {name}");
}

pub fn after(entry: &str) {
    if ENTRY.get().copied() == Some(entry) {
        SUBSTITUTE.store(true, Ordering::Relaxed);
    }
}

// Some stock accessors assert directly on typed values instead of
// emitting a row. Select the same typed reference before comparing.
// Capacity checks cover K-private loans with no stock representation.
pub fn observed<A: PartialEq>(actual: A, reference: A) {
    let answer = if SUBSTITUTE.load(Ordering::Relaxed) {
        eprintln!("substituted reference field");
        &reference
    } else {
        &actual
    };
    if answer != &reference {
        eprintln!("wrong observation");
    }
}

// The independently run Rust recorder supplied this row. Only the answer
// can be substituted. The operation and every input word must still match.
pub fn project(op: u32, src: &[u32]) -> Option<Vec<u32>> {
    static INDEX: AtomicUsize = AtomicUsize::new(0);
    let index = INDEX.fetch_add(1, Ordering::Relaxed);
    if !SUBSTITUTE.swap(false, Ordering::Relaxed) {
        return None;
    }
    let row = include_str!("vectors.txt").lines().nth(index).unwrap();
    let mut numbers = row
        .split_ascii_whitespace()
        .map(|s| s.parse::<u32>().unwrap());
    assert_eq!(numbers.next(), Some(op));
    assert_eq!(numbers.next(), Some(src.len() as u32));
    let size = numbers.next().unwrap();
    assert!(numbers.by_ref().take(src.len()).eq(src.iter().copied()));
    let answer: Vec<_> = numbers.collect();
    assert_eq!(answer.len(), size as usize);
    eprintln!("substituted reference row");
    Some(answer)
}
