// Test-only wrapper in the generated binding crate. A skipped operation
// returns the exact captured Rust answer without entering the native ABI.
extern crate std;
use core::sync::atomic::{AtomicU32, Ordering};
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::vec::Vec;

static ANSWERS: LazyLock<BTreeMap<Vec<u32>, Vec<u32>>> = LazyLock::new(|| {
    let bytes = std::fs::read(std::env::var("GD_VECTORS").unwrap()).unwrap();
    let mut words = bytes
        .chunks_exact(4)
        .map(|p| u32::from_le_bytes(p.try_into().unwrap()));
    let mut answers = BTreeMap::new();
    while let Some(n) = words.next() {
        let m = words.next().unwrap();
        let key = words.by_ref().take(n as usize).collect();
        let value = words.by_ref().take(m as usize).collect();
        assert!(answers.insert(key, value).is_none());
    }
    answers
});
static SKIP: LazyLock<u32> = LazyLock::new(|| std::env::var("GD_SKIP").unwrap().parse().unwrap());
pub static ENTERED: AtomicU32 = AtomicU32::new(0);

pub fn gd_geometry_call(src: &[u32], dst: &mut [u32]) -> Result<u32, LaserError> {
    let answer = &ANSWERS[src];
    if src[0] == *SKIP {
        dst[..answer.len()].copy_from_slice(answer);
        return Ok(answer.len().try_into().unwrap());
    }
    let count = ffi::gd_geometry_call(src, dst)?;
    assert_eq!(&dst[..count as usize], answer, "input {src:?}");
    ENTERED.fetch_or(1 << src[0], Ordering::Relaxed);
    Ok(count)
}
