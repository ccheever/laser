// Compare the typed row loans with the unmodified store independently
// of the map driver. Both leaf widths cross two directory boundaries.
use exact_game_core::data::{Data, Writer};
use exact_game_store::PagedVec;
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("PAGES_ABI"));
    include!(env!("BOUND_ABI"));
}
use k as pages_abi;
use k::*;
#[path = "adapter/cells.rs"]
mod page_cells;
impl<const N: usize> blocks::Payload for [u32; N]
where
    [u32; N]: Data,
{
    type Key = ();
    type Value = Self;
    fn split(self) -> ((), Self) {
        ((), self)
    }
    fn pair(_: (), v: Self) -> Self {
        v
    }
}
#[allow(dead_code)]
#[path = "adapter/blocks.rs"]
mod blocks;
#[path = "adapter/loans.rs"]
mod page_loans;
use blocks::Blocks;

fn same<T: blocks::Payload + Copy + Eq + std::fmt::Debug + 'static>(
    a: &Blocks<T>,
    b: &PagedVec<T>,
) {
    assert_eq!(a.len(), b.len());
    for cached in [true, true, false] {
        assert_eq!(a.digest(cached), b.digest(cached));
    }
    for i in 0..=a.len() {
        assert_eq!(a.get(i).as_ref(), b.get(i));
    }
}
fn trace<const N: usize>(width: u32) -> u32 {
    let (mut a, mut b) = (Blocks::keyed(), PagedVec::keyed());
    let mut held = vec![];
    let last = 32 * width;
    for i in 0..=last {
        if [width - 1, width, last].contains(&i) {
            held.push((a.clone(), b.clone()));
        }
        a.push([i; N]);
        b.push([i; N]);
    }
    same(&a, &b);
    let (pin, reference) = (a.clone(), b.clone());
    a.work().reset();
    b.work().reset();
    for i in [0, width - 1, width, last] {
        assert_eq!(a.replace(i, [u32::MAX; N]), [i; N]);
        *b.get_mut(i).unwrap() = [u32::MAX; N];
    }
    assert_eq!(
        a.work().counters().pages_copied(),
        b.work().counters().pages_copied()
    );
    assert_eq!(
        a.write_page(width - 1).unwrap().len(),
        b.write_page(width - 1).unwrap().len()
    );
    same(&a, &b);
    same(&pin, &reference);
    held.push((pin, reference));
    for (x, y) in &held {
        let (mut left, mut right) = (vec![], vec![]);
        a.changes(x, |i| left.push(i));
        b.changes(y, |i| right.push(i));
        assert_eq!(left, right);
        same(x, y);
    }
    a.work().reset();
    b.work().reset();
    for tail in (0..=last).rev() {
        let slot = tail / 2;
        assert_eq!(a.swap_remove_pair(slot), b.swap_remove_pair(slot));
        assert_eq!(
            a.work().counters().rows_written(),
            b.work().counters().rows_written()
        );
        assert_eq!(
            a.work().counters().pages_copied(),
            b.work().counters().pages_copied()
        );
        if [last, width, 0].contains(&tail) {
            same(&a, &b);
        }
    }
    for (x, y) in &held {
        same(x, y);
    }
    2 * (last + 1) + 4
}
fn main() {
    // Separate cells at each nibble boundary and preserve older loans.
    let mut loans = page_loans::Loans::default();
    let mut held = vec![];
    for id in (0..8).map(|i| 1u32 << (4 * i)).chain([0, u32::MAX]) {
        held.push((id, loans.clone()));
        assert!(loans.at(id).replace(id).is_none());
    }
    for (id, older) in held {
        assert_eq!(older.get(id), None);
        assert_eq!(loans.get(id), Some(&id));
    }
    let count = trace::<1>(512) + trace::<33>(64);
    println!("{count} typed row edits matched across both page widths");
}
