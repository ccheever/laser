use exact_game_core::PagedMap;
use std::io::Write;

struct Observed {
    id: u32,
    map: PagedMap<u32, u32>,
}

impl Observed {
    fn log(&self, op: u32, key: u32, value: u32, result: Option<u32>, digest: u64) {
        let mut file = std::fs::OpenOptions::new().create(true).append(true)
            .open("maps.txt").unwrap();
        writeln!(file, "{} {op} {key} {value} {} {} {} {digest}", self.id,
                 result.is_some() as u8, result.unwrap_or_default(), self.map.len()).unwrap();
    }

    fn new() -> Self {
        let a = Self { id: 0, map: PagedMap::new() };
        a.log(0, 0, 0, None, 0);
        a
    }

    fn insert(&mut self, key: u32, value: u32) -> Option<u32> {
        let old = self.map.insert(key, value);
        self.log(1, key, value, old, 0);
        old
    }

    fn remove(&mut self, key: &u32) -> Option<u32> {
        let old = self.map.remove(key);
        self.log(2, *key, 0, old, 0);
        old
    }

    fn get(&self, key: &u32) -> Option<&u32> {
        let result = self.map.get(key);
        self.log(3, *key, 0, result.copied(), 0);
        result
    }

    fn is_empty(&self) -> bool {
        let empty = self.map.is_empty();
        self.log(4, 0, 0, Some(empty as u32), 0);
        empty
    }

    fn iter(&self) -> impl Iterator<Item = (&u32, &u32)> {
        self.log(5, 0, 0, None, 0);
        self.map.iter().inspect(|(key, value)| self.log(6, **key, **value, None, 0))
    }
}

impl Clone for Observed {
    fn clone(&self) -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let other = Self { id, map: self.map.clone() };
        self.log(7, id, 0, None, self.map.digest(false));
        other
    }
}

impl Drop for Observed {
    fn drop(&mut self) {
        self.log(8, 0, 0, None, self.map.digest(false));
    }
}

#[test]
fn seeded_fork_edits_and_removals() {
    let mut map = Observed::new();
    let mut seed = 0x7e61_8991_u32;
    for key in [0, u32::MAX, 1, u32::MAX-1] {
        map.insert(key, !key);
    }
    for _ in 0..47 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        map.insert((seed >> 16) % 64, seed);
    }
    let mut saved = map.clone();
    assert!(saved.remove(&u32::MAX).is_some());
    assert_eq!(map.get(&u32::MAX), Some(&0));
    for key in [0, 3, 7, 19, 29, 41, 53, u32::MAX-1, 131] {
        map.remove(&key);
        saved.insert(key, key);
        saved.get(&key);
    }
    drop(map);
    assert_eq!(saved.iter().count(), saved.map.len());
    assert!(!saved.is_empty());
    assert_eq!(saved.get(&u32::MAX), None);
}
