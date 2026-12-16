
#[cfg(all(test, debug_assertions))]
mod conditional {
    use super::Mut;
    use crate::{column::{Column, Shared}, holds::Shape, Kind};
    use std::{panic::Location, rc::Rc};

    fn acquire(c: &Column, index: u32) -> u32 {
        c.holds.acquire(index, true, Location::caller(), &Shape::ALL, true, None)
            .unwrap_or_else(|_| panic!("uncontested row"))
    }

    // Compare every result and resulting word from the two actual Mut bodies.
    fn generated(path: std::ffi::OsString) {
        let mut bytes = Vec::with_capacity(9_000_000);
        let mut state = 0x1183_0043_u64;
        for rows in [64, 512] {
            let mut c = Column::new(Rc::new(Kind::saved::<u64>(1, "word", rows)),
                                    Rc::new(Shared::default()));
            // SAFETY: this new column stores u64 and is exclusively owned.
            unsafe { c.insert(0, 0_u64); }
            for _ in 0..50_000 {
                let mut g = Mut::<u64>::new(&c, 0, acquire(&c, 0));
                for step in 0..10 {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let value = match step {
                        0 | 3 | 8 => *g,
                        2 => *g ^ (1 << 63),
                        5 => 0,
                        7 => u64::MAX,
                        _ => state,
                    };
                    bytes.push(u8::from(g.set_if_neq(value)));
                    bytes.extend_from_slice(&g.to_le_bytes());
                }
            }
        }
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn held_scalar() {
        if let Some(path) = std::env::var_os("HOLDS_SCALAR_OUTPUT") {
            return generated(path);
        }
        for rows in [64, 512] {
            let shared = Rc::new(Shared::default());
            let mut c = Column::new(Rc::new(Kind::saved::<u64>(1, "word", rows)), shared.clone());
            let index = rows as u32 - 1;
            // SAFETY: this new column stores u64 and has no outstanding holds.
            unsafe { c.insert(index, 7_u64); }
            let _snapshot = c.capture();
            c.watch(index);
            shared.work.reset();
            let mut g = Mut::<u64>::new(&c, index, acquire(&c, index));
            assert!(!g.set_if_neq(7));
            assert_eq!(shared.work.counters().rows_written(), 0);
            assert_eq!(shared.pages_copied.get(), 0);
            assert!(g.set_if_neq(u64::MAX));
            assert_eq!(*g, u64::MAX);
            assert!(!g.set_if_neq(u64::MAX));
            assert!(g.set_if_neq(u32::MAX as u64));
            assert_eq!(*g, u32::MAX as u64);
            drop(g);
            let writes = shared.work.counters().rows_written();
            let copies = shared.pages_copied.get();
            assert_eq!((writes, copies), (1, 1));
            let events = shared.wrote.borrow();
            assert_eq!(events.len(), 1);
            let event = &events[0];
            assert_eq!(event.index, index);
            assert_ne!(event.before, event.after);
            eprintln!("SCALAR {rows} {writes} {copies} {:?} {:?}", event.before, event.after);
        }
        // Same width with its own equality. Never compare the representation.
        #[derive(Clone, Copy)]
        struct Parity(u64);
        impl PartialEq for Parity {
            fn eq(&self, rhs: &Self) -> bool { self.0 % 2 == rhs.0 % 2 }
            fn ne(&self, rhs: &Self) -> bool {
                assert_ne!(rhs.0, 13, "comparison panicked");
                !self.eq(rhs)
            }
        }
        let mut c = Column::new(Rc::new(Kind::derived::<Parity>(2, "parity", 64)),
                                Rc::new(Shared::default()));
        // SAFETY: this new column stores Parity and is exclusively owned.
        unsafe { c.insert(0, Parity(3)); }
        c.shared.work.reset();
        let mut g = Mut::<Parity>::new(&c, 0, acquire(&c, 0));
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            g.set_if_neq(Parity(13))
        }));
        assert!(failure.is_err());
        assert!(!g.set_if_neq(Parity(5)));
        assert_eq!(g.column.shared.work.counters().rows_written(), 0);
        assert_eq!(g.0, 3);
        assert!(g.set_if_neq(Parity(2)));
        assert_eq!(g.0, 2);
    }
}
