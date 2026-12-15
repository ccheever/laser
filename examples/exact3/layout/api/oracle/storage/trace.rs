// Inputs only. Stable owner numbers survive moves and prevent address reuse.
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug)]
pub struct StoreId(u32);
impl Default for StoreId {
    fn default() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}
fn record(tag: u32, owner: u32, data: u128, extra: &[u8]) {
    use std::sync::{Mutex, OnceLock};
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let Some(file) = FILE.get_or_init(|| {
        let path = std::env::var("LA_STORE").ok()?;
        Some(Mutex::new(
            OpenOptions::new().append(true).open(path).unwrap(),
        ))
    }) else {
        return;
    };
    let mut line = Vec::with_capacity(32 + extra.len());
    for x in [tag, std::process::id(), owner, extra.len() as u32] {
        line.extend(x.to_le_bytes());
    }
    line.extend(data.to_le_bytes());
    line.extend(extra);
    let mut guard = file.lock().unwrap();
    // One append syscall also separates independent Cargo test binaries.
    assert_eq!(guard.write(&line).unwrap(), line.len());
}
pub fn store(id: &StoreId, tag: u32, key: u128) {
    record(tag, id.0, key, &[]);
}
pub fn key(tag: u32, index: u32, generation: u32, scene: u32) {
    thread_local! {
        static KEYS: RefCell<HashSet<[u32;4]>>=RefCell::new(HashSet::new());
    }
    if KEYS.with(|set| set.borrow_mut().insert([tag, index, generation, scene])) {
        record(
            tag,
            0,
            u128::from(index) | (u128::from(generation) << 32) | (u128::from(scene) << 64),
            &[],
        );
    }
}
pub fn hash_write(before: u64, after: u64, bytes: &[u8]) {
    record(5, 0, u128::from(before) | (u128::from(after) << 64), bytes);
}
