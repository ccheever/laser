#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));
use std::panic::{catch_unwind, AssertUnwindSafe, Location};

fn spans(rows: usize) {
    let n = rows as u32;
    for op in 0..8 {
        let mut s = store(rows, n * 2);
        for i in 0..n {
            let keep = match op {
                0 => false,
                1 => true,
                2 => i % 2 == 0,
                3 => i % 2 != 0,
                4 => (60..69).contains(&i),
                5 => i % 64 < 2 || i % 64 > 61,
                6 => i == 0 || i + 1 == n,
                _ => (i * 23 + 13) % 37 < 14,
            };
            if !keep {
                s.remove::<Place>(s.at(n + i).unwrap());
            }
        }
        let c = &s.columns()[s.slot::<Place>()];
        let mut w = Writer::new();
        let ok = c.encode_span(1, &mut w, Location::caller());
        let mut words = [0; 8];
        for j in 0..rows / 64 {
            words[j] = c.page_word(1, j);
        }
        let mut header = [0u8; 2052];
        let length = if ok {
            let bytes = w.as_bytes();
            let len = 4 + 8 * u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            header[..len].copy_from_slice(&bytes[..len]);
            len
        } else {
            assert!(w.as_bytes().is_empty());
            0
        };
        print!("spanruns,{n},{length}");
        for word in words {
            print!(",{},{}", word as u32, word >> 32);
        }
        for part in header.chunks_exact(4) {
            print!(",{}", u32::from_le_bytes(part.try_into().unwrap()));
        }
        println!();
    }
}

pub fn observe() {
    for rows in [64, 512] {
        let n = rows as u32;
        for bits in 0..16 {
            let mut s = store(rows, n + 1);
            let cap = s.capture();
            if bits & 1 != 0 {
                s.require_mut::<Place>(s.at(0).unwrap()).0 += 7;
            }
            if bits & 2 != 0 {
                s.require_mut::<Place>(s.at(n).unwrap()).0 += 7;
            }
            if bits & 4 != 0 {
                s.require_mut::<Speed>(s.at(0).unwrap()).0 += 1.0;
            }
            if bits & 8 != 0 {
                s.spawn(());
            }
            let charge = s.restore(&cap);
            let again = s.restore(&cap);
            println!("restore,{bits},{charge},{again}");
        }
        spans(rows);
    }
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for empty in [false, true] {
        let mut target = store(64, 1);
        let mut other = if empty {
            Store::new(64, vec![])
        } else {
            store(64, 1)
        };
        let cap = other.capture();
        let before = target.revision();
        let err = catch_unwind(AssertUnwindSafe(|| target.restore(&cap))).unwrap_err();
        let msg = err
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| err.downcast_ref::<String>().map(String::as_str))
            .unwrap();
        assert_eq!(target.revision(), before);
        println!("foreigncap,{},{}",empty as u32,u32::from(msg=="the capture is of another store; restore a capture of this store, or `open` it"));
    }
    std::panic::set_hook(hook);
}
