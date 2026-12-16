use exact_game_core::{data::Writer, Owner};
use std::cmp::Ordering;

#[allow(dead_code)]
mod pair { include!("pair_abi/pair.rs"); }
#[allow(dead_code)]
mod bank { include!("staging_abi/staging_game.rs"); }

fn draw(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn main() {
    let mut seed = 0x90457da1;
    let (mut count, mut refused, mut equal) = (0, 0, 0);
    for i in 0..1_000_000 {
        let n = match i % 16 {
            0 => 0,
            1 => 256,
            _ => (draw(&mut seed) % 65) as usize,
        };
        let mut left = vec![0; n];
        for byte in &mut left {
            *byte = (draw(&mut seed) >> 24) as u8;
        }
        if n != 0 { left[0] = (i / 16) as u8; }
        if i % 5 == 0 {
            let mut writer = Writer::new();
            writer.str(&String::from_utf8_lossy(&left));
            writer.u32(if i % 10 == 0 { u32::MAX } else { draw(&mut seed) });
            left = writer.as_bytes().to_vec();
        }
        let a = match i % 4 {
            0 => (0, 0),
            1 => (u32::MAX, u32::MAX),
            _ => (draw(&mut seed), draw(&mut seed)),
        };
        let mut b = a;
        let mut right = left.clone();
        match i % 9 {
            0 => b.0 = !b.0,
            1 => b.1 = !b.1,
            2 => right.push(0),
            3 => { right.pop(); }
            4 => right.reverse(),
            5 => right.fill(255),
            6 => right.clear(),
            _ => {}
        }
        let x = Owner::Instance { scope: a, key: left.as_slice().into() };
        let y = Owner::Instance { scope: b, key: right.as_slice().into() };
        let order = match x.cmp(&y) {
            Ordering::Less => 1,
            Ordering::Equal => { equal += 1; 2 }
            Ordering::Greater => 3,
        };
        let need = (left.len() + if x == y { 0 } else { right.len() }) as u32;
        let compare = |limit| pair::gc_frames_pair(limit, a.0, a.1, &left, b.0, b.1, &right);
        assert_eq!(compare(need), Ok(order), "pair {i} {x:?} {y:?}");
        if need != 0 {
            assert_eq!(compare(need - 1), Ok(0), "capacity {i} {x:?} {y:?}");
            refused += 1;
        }
        assert_eq!(bank::gc_frames_key_roundtrip(&left), Ok(true), "claim {i} {x:?}");
        count += 1;
    }
    println!("{count} {equal} {refused}");
}
