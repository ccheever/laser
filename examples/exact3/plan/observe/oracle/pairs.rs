#[allow(dead_code, unused_imports, unused_attributes)]
#[path = "adapter/lib.rs"]
mod candidate;
use std::cell::Cell;
use std::collections::BTreeMap;
thread_local! {static HITS: Cell<usize> = const { Cell::new(0) };}
fn hit() {
    HITS.set(HITS.get() + 1);
}
fn checked<T>(call: impl FnOnce() -> T) -> Result<T, &'static str> {
    let before = HITS.get();
    let answer = call();
    if before == HITS.get() {
        Err("skipped K")
    } else {
        Ok(answer)
    }
}
#[derive(Default)]
struct Pairs(BTreeMap<&'static str, (usize, usize)>);
impl Pairs {
    fn pair<T: std::fmt::Debug + PartialEq>(
        &mut self,
        name: &'static str,
        input: impl std::fmt::Debug,
        stock: T,
        adapter: impl FnOnce() -> T,
    ) {
        let (count, killed) = self.0.entry(name).or_default();
        // Substitute a bypass adapter returning the exact reference answer
        // on the first call of every entry. Equality alone cannot catch this.
        if *count == 0 {
            let bypass = || &stock;
            assert!(matches!(checked(bypass), Err("skipped K")));
            *killed += 1;
        }
        let actual = checked(adapter).unwrap_or_else(|e| panic!("{name} #{count} {input:?}: {e}"));
        assert_eq!(stock, actual, "{name} #{count} {input:?}");
        *count += 1;
    }
    fn report(self) {
        for (name, (count, refused)) in self.0 {
            println!("{name} {count} {refused}");
        }
    }
}
struct Seed(u64);
impl Seed {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 32) as usize) % n
    }
    fn one<'a, T: Copy>(&mut self, v: &'a [T]) -> T {
        v[self.pick(v.len())]
    }
}
