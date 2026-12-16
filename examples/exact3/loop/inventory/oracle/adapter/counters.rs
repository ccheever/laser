// Accessors for the existing closure syntax. All retained fields and
// arithmetic are in the K word projection, in LoCounts declaration order.
pub(crate) struct Addend<'a> {
    slot: u32,
    words: &'a std::cell::RefCell<[u64; 12]>,
}
impl std::ops::AddAssign<u64> for Addend<'_> {
    fn add_assign(&mut self, amount: u64) {
        let mut words = self.words.borrow_mut();
        if !crate::inventory::lo_inventory_tally(&mut *words, self.slot, amount, true, true).unwrap() {
            // A checked Rust build panics here, before any store. The
            // wrapping build continues with the unchecked K operation.
            let _ = std::hint::black_box(u64::MAX) + 1;
            assert!(crate::inventory::lo_inventory_tally(&mut *words, self.slot, amount, true, false).unwrap());
        }
    }
}

macro_rules! lenses {
    ($($name:ident = $index:literal),+) => {
        pub(crate) struct Updates<'a> { $(pub(crate) $name: Addend<'a>,)+ }
        impl Work {
            pub(crate) fn add(&self, update: impl FnOnce(&mut Updates<'_>)) {
                #[cfg(debug_assertions)]
                update(&mut Updates {
                    $($name: Addend { slot:$index, words:&self.counts },)+
                });
                #[cfg(not(debug_assertions))]
                let _ = update;
            }
            #[cfg(debug_assertions)]
            pub(crate) fn counts(&self) -> Counts {
                let w = self.counts.borrow();
                Counts { $($name: w[$index],)+ }
            }
        }
    }
}
lenses!(@FIELDS@);
