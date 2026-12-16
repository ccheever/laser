// Compare real KeyMap lookups, the K ordered prefix and the same prefix
// with Rust's slice search. Construction is outside the measured interval.
#![allow(dead_code)]
use exact_game_core::data::KeyMap;
use std::{hint::black_box, mem::size_of, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
fn run<const ARM: usize>() -> (u128, u64) {
    let mut stock = KeyMap::<u64, u32>::new();
    let mut table = k::rc_slots_new(42).unwrap();
    let mut rows = vec![k::RcSlotRoute::default(); 64];
    for i in 0..64 {
        let header = k::rc_registration_new(42, i).unwrap();
        let key = u64::from((i * 53) % 64) * 0x100000003;
        stock.set(key, i);
        assert_eq!(
            k::rc_slot_bind(&mut table, &mut rows, header, key).unwrap(),
            1 << 32
        );
        assert!(k::rc_slot_commit(&mut table, header).unwrap());
    }
    let mut digest = 0u64;
    let start = Instant::now();
    for i in 0u64..131072 {
        let key = black_box(((i * 37) % 128) * 0x100000003);
        let slot = if ARM == 0 {
            stock.get(key).copied()
        } else if ARM == 1 {
            k::rc_slot_find(&table, &rows, key).unwrap().try_into().ok()
        } else {
            rows.binary_search_by_key(&key, |row| row.look)
                .ok()
                .map(|at| rows[at].owner)
        };
        digest = digest.wrapping_mul(1099511628211) ^ u64::from(slot.unwrap_or(u32::MAX));
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    eprintln!(
        "K table {} route {} Vec {} Rust KeyMap header {}",
        size_of::<k::RcSlotTable>(),
        size_of::<k::RcSlotRoute>(),
        size_of::<Vec<k::RcSlotRoute>>(),
        size_of::<KeyMap<u64, u32>>()
    );
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
